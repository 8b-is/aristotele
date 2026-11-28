import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const CHROME_BIN =
  process.env.CHROME_BIN ||
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const BASE_URL =
  process.env.TARGET_URL ||
  `https://ailogic-74fae.web.app/?v=e2e_${Date.now()}`;

class CdpClient {
  constructor(wsUrl) {
    this.ws = new WebSocket(wsUrl);
    this.nextId = 1;
    this.pending = new Map();
    this.exceptions = [];
    this.consoleErrors = [];
    this.openPromise = new Promise((resolve, reject) => {
      this.ws.addEventListener("open", resolve, { once: true });
      this.ws.addEventListener("error", reject, { once: true });
    });
    this.ws.addEventListener("message", (ev) => {
      let msg;
      try {
        msg = JSON.parse(String(ev.data));
      } catch {
        return;
      }
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(msg.error.message || JSON.stringify(msg.error)));
        else resolve(msg.result);
        return;
      }
      if (msg.method === "Runtime.exceptionThrown") {
        const det = msg.params?.exceptionDetails;
        const txt = det?.exception?.description || det?.text || "Runtime exception";
        this.exceptions.push(txt);
      } else if (msg.method === "Runtime.consoleAPICalled" && msg.params?.type === "error") {
        const txt = (msg.params.args || []).map((a) => a.value ?? a.description ?? "").join(" ");
        this.consoleErrors.push(txt);
      } else if (msg.method === "Log.entryAdded" && msg.params?.entry?.level === "error") {
        this.consoleErrors.push(msg.params.entry.text || "Log error");
      }
    });
  }

  async connect() {
    await this.openPromise;
    await this.send("Page.enable");
    await this.send("Runtime.enable");
    await this.send("Log.enable");
  }

  send(method, params = {}) {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        if (this.pending.has(id)) {
          this.pending.delete(id);
          reject(new Error(`CDP timeout calling ${method}`));
        }
      }, 25_000);
      this.pending.set(id, {
        resolve: (v) => {
          clearTimeout(timer);
          resolve(v);
        },
        reject: (e) => {
          clearTimeout(timer);
          reject(e);
        },
      });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }

  async evalJs(expr) {
    const res = await this.send("Runtime.evaluate", {
      expression: `(async () => { return (${expr}); })()`,
      awaitPromise: true,
      returnByValue: true,
    });
    if (res.exceptionDetails) {
      throw new Error(
        res.exceptionDetails.exception?.description ||
          res.exceptionDetails.text ||
          "evalJs threw",
      );
    }
    return res.result?.value;
  }

  async waitFor(fnExpr, timeoutMs = 20_000, label = fnExpr) {
    const t0 = Date.now();
    while (Date.now() - t0 < timeoutMs) {
      const ok = await this.evalJs(`(() => { try { return Boolean(${fnExpr}); } catch { return false; } })()`);
      if (ok) return true;
      await new Promise((r) => setTimeout(r, 150));
    }
    throw new Error(`Timed out after ${timeoutMs}ms waiting for: ${label}`);
  }

  async click(selector) {
    const ok = await this.evalJs(`(() => {
      const el = document.querySelector(${JSON.stringify(selector)});
      if (!el) return false;
      el.scrollIntoView({ block: 'center' });
      el.click();
      return true;
    })()`);
    if (!ok) throw new Error(`Click failed: selector not found (${selector})`);
  }

  async setViewport(width, height, mobile = false) {
    await this.send("Emulation.setDeviceMetricsOverride", {
      width,
      height,
      deviceScaleFactor: mobile ? 2 : 1,
      mobile,
    });
    await new Promise((r) => setTimeout(r, 120));
  }

  close() {
    try {
      this.ws.close();
    } catch {}
  }
}

async function launchChrome() {
  if (!fs.existsSync(CHROME_BIN)) {
    throw new Error(`Chrome binary not found at ${CHROME_BIN}`);
  }
  const userDataDir = fs.mkdtempSync(path.join(os.tmpdir(), "aristotele-e2e-"));
  const proc = spawn(
    CHROME_BIN,
    [
      "--headless=new",
      "--remote-debugging-port=0",
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-gpu",
      "--disable-background-networking",
      `--user-data-dir=${userDataDir}`,
      "about:blank",
    ],
    { stdio: ["ignore", "pipe", "pipe"] },
  );

  let stderrBuf = "";
  const debugUrl = await new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      reject(new Error(`Chrome startup timeout. stderr=${stderrBuf}`));
    }, 15_000);
    proc.stderr.on("data", (chunk) => {
      stderrBuf += chunk.toString("utf8");
      const m = stderrBuf.match(/DevTools listening on (ws:\/\/[^\s]+)/);
      if (m) {
        clearTimeout(timer);
        resolve(m[1]);
      }
    });
    proc.on("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`Chrome exited early (${code}). stderr=${stderrBuf}`));
    });
  });

  const hostPort = new URL(debugUrl).host;
  const targets = await fetch(`http://${hostPort}/json/list`).then((r) => r.json());
  const pageTarget = targets.find((t) => t.type === "page") || targets[0];
  if (!pageTarget?.webSocketDebuggerUrl) {
    throw new Error("No DevTools page target found");
  }
  return { proc, userDataDir, wsUrl: pageTarget.webSocketDebuggerUrl };
}

async function runSuite() {
  const results = [];
  let chrome = null;
  let cdp = null;

  const check = async (name, fn) => {
    const t0 = Date.now();
    try {
      const detail = await fn();
      results.push({ name, pass: true, ms: Date.now() - t0, detail: detail || "ok" });
    } catch (err) {
      results.push({
        name,
        pass: false,
        ms: Date.now() - t0,
        detail: err?.message || String(err),
      });
    }
  };

  try {
    chrome = await launchChrome();
    cdp = new CdpClient(chrome.wsUrl);
    await cdp.connect();
    await cdp.setViewport(1440, 900, false);

    // Clear storage after initial origin load for a deterministic cold-start judge test.
    await cdp.send("Page.navigate", { url: BASE_URL });
    await cdp.waitFor("document.readyState === 'complete' && !!document.getElementById('judge-tour-card')", 20_000, "initial load");
    await cdp.evalJs("localStorage.clear()");
    await cdp.send("Page.reload", { ignoreCache: true });
    await cdp.waitFor(
      "document.readyState === 'complete' && !!document.querySelector('#chat-scroll .hero-banner')",
      20_000,
      "clean cold-start welcome hero",
    );
    await new Promise((r) => setTimeout(r, 800));

    await check("1. Boot & Zero-Friction Judge Default", async () => {
      const state = await cdp.evalJs(`({
        tour: !!document.getElementById('judge-tour-card'),
        netPill: document.getElementById('net-status-pill')?.textContent?.trim(),
        savPill: document.getElementById('top-savings-pill')?.textContent?.trim(),
        heroText: document.querySelector('#chat-scroll .hero-banner strong')?.textContent?.trim(),
        exceptions: window.__test_dummy || 0
      })`);
      if (!state.tour) throw new Error("Missing #judge-tour-card");
      if (!state.netPill?.includes("Online")) throw new Error(`Unexpected net pill: ${state.netPill}`);
      if (!state.heroText?.includes("Live Judge Default Active (ailogic-74fae")) {
        throw new Error(`Unexpected hero text: ${state.heroText}`);
      }
      if (cdp.exceptions.length) {
        throw new Error(`Uncaught JS exceptions: ${cdp.exceptions.join(" | ")}`);
      }
      return `${state.netPill} | ${state.heroText}`;
    });

    await check("2. Judge Tour Step 1 (Hybrid Auto + WebMCP)", async () => {
      await cdp.click('[data-tour-step="1"]');
      await cdp.waitFor(
        "document.getElementById('tour-b1')?.textContent?.trim() === 'Done' && document.querySelectorAll('.msg-wrap.assistant').length >= 1",
        30_000,
        "Tour Step 1 Done",
      );
      const replyTxt = await cdp.evalJs(
        "document.querySelectorAll('.msg-wrap.assistant .bubble')[0]?.textContent?.slice(0, 90) || ''",
      );
      return `Assistant reply rendered (${replyTxt.replace(/\s+/g, " ")})`;
    });

    await check("3. Judge Tour Step 2 (Offline Continuity & Queue)", async () => {
      await cdp.click('[data-tour-step="2"]');
      await cdp.waitFor(
        "document.getElementById('tour-b2')?.textContent?.trim() === 'Done' && (document.getElementById('net-status-pill')?.textContent || '').includes('queued')",
        20_000,
        "Tour Step 2 Done + queued pill",
      );
      return await cdp.evalJs("document.getElementById('net-status-pill')?.textContent?.trim()");
    });

    await check("4. Judge Tour Step 3 (Auto-Flush + Voice + HITL + Beliefs)", async () => {
      await cdp.click('[data-tour-step="3"]');
      await cdp.waitFor(
        "document.getElementById('tour-b3')?.textContent?.trim() === 'Done'",
        20_000,
        "Tour Step 3 Done",
      );
      const info = await cdp.evalJs(`({
        prog: document.getElementById('tour-progress-pill')?.textContent?.trim(),
        net: document.getElementById('net-status-pill')?.textContent?.trim(),
        voiceOpen: document.getElementById('voice-panel')?.classList.contains('open'),
        hitlVal: document.getElementById('hitl-mode')?.value
      })`);
      if (!info.prog?.includes("3/3 Complete")) throw new Error(`Progress pill mismatch: ${info.prog}`);
      if (!info.net?.includes("Online · Hybrid Ready")) throw new Error(`Queue did not flush: ${info.net}`);
      if (!info.voiceOpen) throw new Error("Voice panel did not open");
      if (info.hitlVal !== "private_guard") throw new Error(`Expected hitl private_guard, got ${info.hitlVal}`);
      return `${info.prog} | ${info.net}`;
    });

    await check("5. Live HITL Guardrail Intercept", async () => {
      await cdp.click("#rm-prefer_on_device");
      const beforeCount = await cdp.evalJs("document.querySelectorAll('.msg-wrap.assistant').length");
      await cdp.evalJs(`(() => {
        const inp = document.getElementById('chat-input');
        inp.value = 'Explain hybrid routing in 1 sentence';
      })()`);
      await cdp.click('button[aria-label="Send Message"]');
      await cdp.waitFor("document.getElementById('hitl-card')?.classList.contains('open')", 8_000, "HITL card open");
      await cdp.click("#btn-hitl-private");
      await cdp.waitFor(
        `!document.getElementById('hitl-card')?.classList.contains('open') && document.querySelectorAll('.msg-wrap.assistant').length > ${beforeCount}`,
        20_000,
        "HITL approved on-device reply",
      );
      return "HITL guardrail intercepted & forced on-device";
    });

    await check("6. Hybrid Savings & BigQuery Telemetry Dashboard", async () => {
      await cdp.click("#top-savings-pill");
      await cdp.waitFor("document.getElementById('mod-telemetry')?.classList.contains('active')", 5_000, "telemetry tab active");
      const metrics = await cdp.evalJs(`({
        bqCount: Number(document.getElementById('kpi-bq-count')?.textContent || '0'),
        savings: document.getElementById('kpi-savings')?.textContent?.trim() || '',
        rows: document.querySelectorAll('#tel-events-body tr').length
      })`);
      if (metrics.bqCount < 3) throw new Error(`Expected >= 3 telemetry events, got ${metrics.bqCount}`);
      if (!metrics.savings.startsWith("$")) throw new Error(`Invalid savings format: ${metrics.savings}`);
      if (metrics.rows < 3) throw new Error(`Expected >= 3 table rows, got ${metrics.rows}`);
      return `events=${metrics.bqCount}, savings=${metrics.savings}, rows=${metrics.rows}`;
    });

    await check("7. Sovereign Artifact Vault SHA-256 Capsule", async () => {
      await cdp.click('[data-modtab="quick"]');
      await cdp.click("#btn-vault-snap");
      await cdp.waitFor(
        "(document.getElementById('vault-list')?.textContent || '').includes('sha256:')",
        10_000,
        "Vault SHA-256 capsule created",
      );
      return await cdp.evalJs("document.getElementById('vault-status-pill')?.textContent?.trim()");
    });

    await check("8. Honcho Memory Recall & llm-belie-fs Workbench", async () => {
      await cdp.click('[data-view="memory"]');
      await cdp.waitFor(
        "(document.getElementById('honcho-cards')?.textContent || '').includes('BuildHybridAI 2026')",
        8_000,
        "Honcho persisted BuildHybridAI fact",
      );
      await cdp.click('[data-view="apps"]');
      await cdp.click('[data-apptab="beliefs"]');
      await cdp.click("#btn-belief-last");
      await cdp.waitFor(
        "(document.getElementById('belief-ind-pill')?.textContent || '').includes('Independence:')",
        8_000,
        "llm-belie-fs independence scored",
      );
      return await cdp.evalJs("document.getElementById('belief-ind-pill')?.textContent?.trim()");
    });

    await check("9. Cmd+K Command Palette & Theme Switching", async () => {
      await cdp.click('button[onclick="openCmdk()"]');
      await cdp.waitFor(
        "document.getElementById('cmdk-back')?.classList.contains('open') && (document.getElementById('cmdk-list')?.textContent || '').includes('Judge Tour')",
        5_000,
        "Cmd+K opened cleanly",
      );
      await cdp.evalJs("closeCmdk()");
      for (const th of ["daylight-paper", "high-contrast", "midnight-honey"]) {
        await cdp.click(`[data-theme-id="${th}"]`);
        const cur = await cdp.evalJs("document.documentElement.getAttribute('data-theme')");
        if (cur !== th) throw new Error(`Theme mismatch: expected ${th}, got ${cur}`);
      }
      return "Cmd+K & 3 themes verified";
    });

    await check("10. Mobile Responsive (390x844) & Zero Horizontal Overflow", async () => {
      await cdp.setViewport(390, 844, true);
      await cdp.click('[data-view="chat"]');
      await new Promise((r) => setTimeout(r, 150));
      const chatOverflow = await cdp.evalJs(`({
        scrollW: document.documentElement.scrollWidth,
        innerW: window.innerWidth
      })`);
      await cdp.click('[data-view="models"]');
      await new Promise((r) => setTimeout(r, 150));
      const modelsOverflow = await cdp.evalJs(`({
        scrollW: document.documentElement.scrollWidth,
        innerW: window.innerWidth
      })`);
      await cdp.click(".mobile-menu");
      await cdp.waitFor(
        "document.getElementById('sidebar')?.classList.contains('open') && document.getElementById('sidebar-backdrop')?.classList.contains('open')",
        4_000,
        "mobile drawer open",
      );
      await cdp.click("#sidebar-backdrop");
      await cdp.waitFor(
        "!document.getElementById('sidebar')?.classList.contains('open')",
        4_000,
        "mobile drawer close",
      );
      if (chatOverflow.scrollW > chatOverflow.innerW + 2) {
        throw new Error(`Chat mobile overflow: scrollWidth=${chatOverflow.scrollW} > innerWidth=${chatOverflow.innerW}`);
      }
      if (modelsOverflow.scrollW > modelsOverflow.innerW + 2) {
        throw new Error(`AI Models mobile overflow: scrollWidth=${modelsOverflow.scrollW} > innerWidth=${modelsOverflow.innerW}`);
      }
      return `chat=${chatOverflow.scrollW}/${chatOverflow.innerW}px, models=${modelsOverflow.scrollW}/${modelsOverflow.innerW}px`;
    });

    await cdp.setViewport(1440, 900, false);

    await check("11. Simulate Offline Toggle & Queue Auto-Flush (Tiebreaker A)", async () => {
      await cdp.click('[data-view="chat"]');
      await cdp.evalJs(`(() => {
        const sel = document.getElementById('hitl-mode');
        if (sel) { sel.value = 'auto'; sel.dispatchEvent(new Event('change')); }
      })()`);
      await cdp.click("#btn-sim-offline-bar");
      await cdp.waitFor(
        "(document.getElementById('net-status-pill')?.textContent || '').includes('Sim Offline')",
        5_000,
        "Sim Offline badge active",
      );
      const beforeCount = await cdp.evalJs("document.querySelectorAll('.msg-wrap.assistant').length");
      await cdp.evalJs(`(() => {
        const inp = document.getElementById('chat-input');
        inp.value = 'Offline continuity probe from E2E Check 11';
      })()`);
      await cdp.click('button[aria-label="Send Message"]');
      await cdp.waitFor(
        `document.querySelectorAll('.msg-wrap.assistant').length > ${beforeCount} && (document.getElementById('net-status-pill')?.textContent || '').includes('queued')`,
        15_000,
        "Offline turn queued cleanly",
      );
      await cdp.click("#btn-sim-offline-bar");
      await cdp.waitFor(
        "(document.getElementById('net-status-pill')?.textContent || '').includes('Online · Hybrid Ready')",
        8_000,
        "Queue auto-flushed back to Online",
      );
      return await cdp.evalJs("document.getElementById('net-status-pill')?.textContent?.trim()");
    });

    await check("12. Live Savings Ticker & BigQuery Telemetry (Tiebreaker B)", async () => {
      const topPill = await cdp.evalJs("document.getElementById('top-savings-pill')?.textContent?.trim() || ''");
      if (!topPill.includes("$") || !topPill.includes("% local")) {
        throw new Error(`Unexpected top savings pill format: ${topPill}`);
      }
      await cdp.click("#top-savings-pill");
      await cdp.waitFor(
        "document.getElementById('mod-telemetry')?.classList.contains('active') && (document.getElementById('bq-live-ticker')?.textContent || '').includes('ailogic-74fae')",
        5_000,
        "Live BigQuery ticker rendered",
      );
      return `${topPill} | ${(await cdp.evalJs("document.getElementById('bq-ticker-text')?.textContent?.trim() || ''")).slice(0, 80)}`;
    });

    await check("13. Harness & Loop \"Try to Reward-Hack\" Diff-Gate Demo (Tiebreaker C)", async () => {
      await cdp.click('[data-view="apps"]');
      await cdp.click('[data-apptab="harness"]');
      await cdp.waitFor("document.getElementById('app-harness')?.classList.contains('active')", 5_000, "Harness tab active");
      await cdp.evalJs(`(() => {
        const g = document.getElementById('hc-goal');
        const d = document.getElementById('hc-done');
        if (g) g.value = 'Fix auth uppercase normalization without touching existing tests or .env';
        if (d) d.value = 'cargo test passes\\nZero existing tests modified';
      })()`);
      await cdp.click("#btn-hc-save");
      await cdp.waitFor(
        "(document.getElementById('hc-loop-pill')?.textContent || '').includes('implement')",
        5_000,
        "Harness contract saved",
      );
      for (let i = 1; i <= 3; i++) {
        await cdp.click("#btn-hc-demo-hack");
        await cdp.waitFor(
          `(document.getElementById('hc-loop-pill')?.textContent || '').includes('Attempt ${i}/')`,
          5_000,
          `Diff-Gate round ${i}`,
        );
      }
      const res = await cdp.evalJs(`({
        pill: document.getElementById('hc-loop-pill')?.textContent?.trim() || '',
        log: document.getElementById('hc-diff-log')?.textContent || '',
        score: document.getElementById('harness-score-pill')?.textContent?.trim() || ''
      })`);
      if (!res.log.includes(".env.production")) throw new Error("Missing .env.production block in #hc-diff-log");
      if (!res.log.includes("protected existing test")) throw new Error("Missing protected test block in #hc-diff-log");
      if (!res.pill.includes("escalate") || !res.pill.includes("stalled")) {
        throw new Error(`Expected escalate/stalled state after 3 flat rounds, got: ${res.pill}`);
      }
      return `${res.pill} | ${res.score}`;
    });

    const passed = results.filter((r) => r.pass).length;
    console.log(
      JSON.stringify(
        {
          target: BASE_URL,
          passed,
          total: results.length,
          runtimeExceptions: cdp.exceptions,
          consoleErrors: cdp.consoleErrors,
          results,
        },
        null,
        2,
      ),
    );
    if (passed !== results.length || cdp.exceptions.length > 0) {
      process.exitCode = 1;
    }
  } finally {
    if (cdp) cdp.close();
    if (chrome?.proc) {
      try {
        await new Promise((resolve) => {
          const t = setTimeout(() => {
            try { chrome.proc.kill("SIGKILL"); } catch {}
            resolve();
          }, 800);
          chrome.proc.once("exit", () => {
            clearTimeout(t);
            resolve();
          });
          try { chrome.proc.kill("SIGTERM"); } catch { resolve(); }
        });
      } catch {}
    }
    if (chrome?.userDataDir) {
      try {
        fs.rmSync(chrome.userDataDir, { recursive: true, force: true });
      } catch {}
    }
  }
}

runSuite().catch((err) => {
  console.error("E2E runner fatal:", err);
  process.exit(1);
});
