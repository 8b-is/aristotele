import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const OUT_DIR = path.resolve(__dirname, "../../docs/screenshots");
const CHROME_BIN =
  process.env.CHROME_BIN ||
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const BASE_URL =
  process.env.TARGET_URL ||
  `https://ailogic-74fae.web.app/?v=shots_${Date.now()}`;

class CdpClient {
  constructor(wsUrl) {
    this.ws = new WebSocket(wsUrl);
    this.nextId = 1;
    this.pending = new Map();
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
      }
    });
  }

  async connect() {
    await this.openPromise;
    await this.send("Page.enable");
    await this.send("Runtime.enable");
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
      const ok = await this.evalJs(
        `(() => { try { return Boolean(${fnExpr}); } catch { return false; } })()`,
      );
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
    await new Promise((r) => setTimeout(r, 200));
  }

  async snap(filename) {
    await new Promise((r) => setTimeout(r, 300));
    const res = await this.send("Page.captureScreenshot", { format: "png" });
    const outPath = path.join(OUT_DIR, filename);
    fs.writeFileSync(outPath, Buffer.from(res.data, "base64"));
    const bytes = fs.statSync(outPath).size;
    return { filename, outPath, bytes };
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
  const userDataDir = fs.mkdtempSync(path.join(os.tmpdir(), "aristotele-shots-"));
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

async function main() {
  fs.mkdirSync(OUT_DIR, { recursive: true });
  const shots = [];
  let chrome = null;
  let cdp = null;

  try {
    chrome = await launchChrome();
    cdp = new CdpClient(chrome.wsUrl);
    await cdp.connect();
    await cdp.setViewport(1440, 900, false);

    // 1. Cold-start Judge Default welcome + Tour banner
    await cdp.send("Page.navigate", { url: BASE_URL });
    await cdp.waitFor(
      "document.readyState === 'complete' && !!document.getElementById('judge-tour-card')",
      20_000,
      "initial load",
    );
    await cdp.evalJs("localStorage.clear()");
    await cdp.send("Page.reload", { ignoreCache: true });
    await cdp.waitFor(
      "document.readyState === 'complete' && !!document.querySelector('#chat-scroll .hero-banner')",
      20_000,
      "cold start hero banner",
    );
    await new Promise((r) => setTimeout(r, 900));
    shots.push(await cdp.snap("01-studio-welcome-tour.png"));

    // 2. Hybrid Chat + Offline Continuity + Kokoro Voice + HITL Guard
    await cdp.click('[data-tour-step="1"]');
    await cdp.waitFor(
      "document.getElementById('tour-b1')?.textContent?.trim() === 'Done' && document.querySelectorAll('.msg-wrap.assistant').length >= 1",
      30_000,
      "tour step 1",
    );
    await cdp.click('[data-tour-step="2"]');
    await cdp.waitFor(
      "document.getElementById('tour-b2')?.textContent?.trim() === 'Done'",
      15_000,
      "tour step 2",
    );
    await cdp.click('[data-tour-step="3"]');
    await cdp.waitFor(
      "document.getElementById('tour-b3')?.textContent?.trim() === 'Done'",
      15_000,
      "tour step 3",
    );
    await cdp.evalJs("document.getElementById('chat-scroll').scrollTop = document.getElementById('chat-scroll').scrollHeight");
    shots.push(await cdp.snap("02-hybrid-chat-offline-continuity.png"));

    // 3. Hybrid Cost Savings & BigQuery Telemetry Ticker
    await cdp.click("#top-savings-pill");
    await cdp.waitFor(
      "document.getElementById('mod-telemetry')?.classList.contains('active') && document.querySelectorAll('#tel-events-body tr').length >= 2",
      8_000,
      "telemetry dashboard",
    );
    await cdp.evalJs("document.getElementById('telemetry-dashboard-card')?.scrollIntoView({ block: 'start' })");
    shots.push(await cdp.snap("03-savings-bigquery-telemetry.png"));

    // 4. Harness & Loop Diff-Gate Demo Escalated
    await cdp.click('[data-view="apps"]');
    await cdp.click('[data-apptab="harness"]');
    await cdp.waitFor(
      "document.getElementById('app-harness')?.classList.contains('active')",
      5_000,
      "harness tab",
    );
    await cdp.evalJs(`(() => {
      const g = document.getElementById('hc-goal');
      const d = document.getElementById('hc-done');
      if (g) g.value = 'Normalize uppercase emails cleanly without touching existing tests or .env';
      if (d) d.value = 'cargo test passes\\nZero existing tests modified';
    })()`);
    await cdp.click("#btn-hc-save");
    await cdp.waitFor(
      "(document.getElementById('hc-loop-pill')?.textContent || '').includes('implement')",
      5_000,
      "harness contract saved",
    );
    for (let i = 1; i <= 3; i++) {
      await cdp.click("#btn-hc-demo-hack");
      await cdp.waitFor(
        `(document.getElementById('hc-loop-pill')?.textContent || '').includes('Attempt ${i}/')`,
        5_000,
        `diff-gate round ${i}`,
      );
    }
    await cdp.evalJs("document.getElementById('harness-plane-card')?.scrollIntoView({ block: 'start' })");
    shots.push(await cdp.snap("04-harness-diff-gate-escalated.png"));

    // 5. Remote Config + Sovereign Artifact Vault SHA-256 + Firebase AI Logic
    await cdp.click('[data-view="models"]');
    await cdp.click('[data-modtab="quick"]');
    await cdp.waitFor("document.getElementById('mod-quick')?.classList.contains('active')", 5_000, "models quick tab");
    await cdp.click("#btn-vault-snap");
    await cdp.waitFor(
      "(document.getElementById('vault-list')?.textContent || '').includes('sha256:')",
      10_000,
      "vault snapshot created",
    );
    await cdp.evalJs("document.getElementById('fb-rc-fcm-card')?.scrollIntoView({ block: 'start' })");
    shots.push(await cdp.snap("05-remote-config-vault-ondevice.png"));

    // 6. Responsive Mobile 390x844
    await cdp.setViewport(390, 844, true);
    await cdp.click('[data-view="chat"]');
    await new Promise((r) => setTimeout(r, 300));
    shots.push(await cdp.snap("06-mobile-390x844-studio.png"));

    console.log(JSON.stringify({ target: BASE_URL, count: shots.length, shots }, null, 2));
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

main().catch((err) => {
  console.error("capture-screenshots fatal:", err);
  process.exit(1);
});
