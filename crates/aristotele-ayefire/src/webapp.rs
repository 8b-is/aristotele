//! Self-contained, offline-capable Sovereign BeeHive WebApp UI (`GET /` and `GET /app`).

/// Clean, responsive single-file WebApp for Chat, Providers, Integrations, Connectors, Memory/Tools, and Settings.
pub const WEBAPP_HTML: &str = r##"<!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Aristotele Studio — Sovereign BeeHive</title>
<style>
:root{
  --bg:#090b10;--bg2:#0f131b;--panel:#141925;--panel2:#192030;--line:#232c3d;
  --fg:#edf1f7;--muted:#8f9bb0;--gold:#f5c542;--gold-soft:rgba(245,197,66,.12);
  --teal:#3bd6c6;--teal-soft:rgba(59,214,198,.12);--rose:#ff6b7a;--rose-soft:rgba(255,107,122,.12);
  --mono:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;
  --sans:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Inter,sans-serif;
}
html[data-theme="light"]{
  --bg:#f6f7fa;--bg2:#ffffff;--panel:#ffffff;--panel2:#eef1f6;--line:#d8dfeb;
  --fg:#131823;--muted:#5a657a;--gold:#c98a00;--gold-soft:rgba(201,138,0,.11);
  --teal:#0c8578;--teal-soft:rgba(12,133,120,.1);--rose:#c92a3e;--rose-soft:rgba(201,42,62,.1);
}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--fg);font:14px/1.5 var(--sans);min-height:100vh;display:flex;flex-direction:column}
header{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:12px 20px;background:var(--bg2);border-bottom:1px solid var(--line);position:sticky;top:0;z-index:10}
.brand{display:flex;align-items:center;gap:10px;font-weight:800;letter-spacing:.01em}
.badge{display:inline-flex;align-items:center;padding:3px 9px;border-radius:999px;font:600 11px var(--mono);border:1px solid var(--line);background:var(--panel2);color:var(--muted)}
.badge.gold{color:var(--gold);border-color:rgba(245,197,66,.35);background:var(--gold-soft)}
.badge.teal{color:var(--teal);border-color:rgba(59,214,198,.35);background:var(--teal-soft)}
.badge.rose{color:var(--rose);border-color:rgba(255,107,122,.35);background:var(--rose-soft)}
.header-pills{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
.shell{display:grid;grid-template-columns:220px 1fr;flex:1;min-height:0}
@media(max-width:780px){.shell{grid-template-columns:1fr}aside{display:flex;overflow-x:auto;border-right:none!important;border-bottom:1px solid var(--line)}}
aside{background:var(--bg2);border-right:1px solid var(--line);padding:14px 10px}
.nav-btn{width:100%;display:flex;align-items:center;justify-content:space-between;gap:8px;padding:10px 12px;border-radius:10px;border:1px solid transparent;background:none;color:var(--muted);font:600 13.5px var(--sans);cursor:pointer;text-align:left;margin-bottom:4px;white-space:nowrap}
.nav-btn:hover{background:var(--panel2);color:var(--fg)}
.nav-btn.active{background:var(--gold-soft);color:var(--gold);border-color:rgba(245,197,66,.3)}
main{padding:22px;max-width:1160px;width:100%;margin:0 auto}
.view{display:none}
.view.active{display:block}
.page-head{display:flex;align-items:flex-end;justify-content:space-between;gap:12px;flex-wrap:wrap;margin-bottom:18px}
.page-head h1{margin:0;font-size:1.45rem;letter-spacing:-.01em}
.page-head p{margin:3px 0 0;color:var(--muted);font-size:.9rem}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(270px,1fr));gap:14px}
.grid-2{display:grid;grid-template-columns:repeat(auto-fit,minmax(360px,1fr));gap:16px}
.card{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:16px}
.card h3{margin:0 0 8px;font-size:1rem;display:flex;align-items:center;justify-content:space-between;gap:8px}
.muted{color:var(--muted);font-size:.86rem}
label{display:block;font:600 12px var(--mono);color:var(--muted);margin:10px 0 4px}
input,select,textarea{width:100%;padding:9px 11px;border-radius:8px;border:1px solid var(--line);background:var(--bg);color:var(--fg);font:inherit}
textarea{font-family:var(--mono);font-size:12.5px;line-height:1.45}
button.btn{padding:8px 14px;border-radius:8px;border:1px solid var(--line);background:var(--panel2);color:var(--fg);font:600 13px var(--sans);cursor:pointer}
button.btn:hover{filter:brightness(1.08)}
button.btn.primary{background:var(--gold);color:#090b10;border-color:var(--gold);font-weight:700}
button.btn.danger{color:var(--rose);border-color:rgba(255,107,122,.3)}
.row{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
.chat-log{background:var(--bg2);border:1px solid var(--line);border-radius:12px;padding:14px;height:420px;overflow-y:auto;display:flex;flex-direction:column;gap:12px;margin-bottom:12px}
.msg{max-width:86%;padding:11px 14px;border-radius:12px;border:1px solid var(--line);white-space:pre-wrap}
.msg.user{align-self:flex-end;background:var(--gold-soft);border-color:rgba(245,197,66,.35)}
.msg.bot{align-self:flex-start;background:var(--panel)}
.msg-meta{font:11px var(--mono);color:var(--muted);margin-top:6px;display:flex;gap:10px;align-items:center;flex-wrap:wrap}
.chips{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:10px}
.chip{padding:5px 10px;border-radius:999px;border:1px solid var(--line);background:var(--panel2);color:var(--fg);font:12px var(--mono);cursor:pointer}
.chip:hover{border-color:var(--gold);color:var(--gold)}
.switch{position:relative;display:inline-block;width:40px;height:22px;flex-shrink:0}
.switch input{opacity:0;width:0;height:0}
.slider{position:absolute;inset:0;background:var(--line);border-radius:999px;cursor:pointer;transition:.2s}
.slider:before{content:"";position:absolute;height:16px;width:16px;left:3px;bottom:3px;background:#fff;border-radius:50%;transition:.2s}
.switch input:checked + .slider{background:var(--teal)}
.switch input:checked + .slider:before{transform:translateX(18px)}
.rungs{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;margin-top:6px}
.rung-btn{padding:10px 8px;border-radius:9px;border:1px solid var(--line);background:var(--bg);color:var(--muted);cursor:pointer;text-align:center;font:600 12px var(--mono)}
.rung-btn.active{border-color:var(--gold);background:var(--gold-soft);color:var(--gold)}
pre.code{background:var(--bg);border:1px solid var(--line);border-radius:8px;padding:11px;font:12px/1.45 var(--mono);overflow-x:auto;white-space:pre-wrap;margin:6px 0}
.toast{position:fixed;bottom:18px;right:18px;background:var(--panel);border:1px solid var(--gold);color:var(--fg);padding:10px 14px;border-radius:10px;font:600 13px var(--mono);display:none;z-index:50;box-shadow:0 10px 30px rgba(0,0,0,.4)}
</style>
</head>
<body>
<header>
  <div class="brand">
    <span class="badge gold">0x62</span>
    <span>Aristotele Studio</span>
    <span class="badge" id="hdr-ver">v0.3</span>
  </div>
  <div class="header-pills">
    <span class="badge teal" id="hdr-hw">hw: loading</span>
    <span class="badge gold" id="hdr-prov">provider: kolibry</span>
    <span class="badge" id="hdr-rung">Rung 1</span>
    <span class="badge" id="hdr-sphist">SPHIST: 0</span>
    <button class="btn" onclick="toggleTheme()" title="Switch Dark / Light theme">Theme</button>
  </div>
</header>

<div class="shell">
  <aside>
    <button class="nav-btn active" onclick="showTab('chat', this)"><span>1. Chat</span><span class="badge">Studio</span></button>
    <button class="nav-btn" onclick="showTab('providers', this)"><span>2. Providers</span><span class="badge" id="nav-prov-cnt">23</span></button>
    <button class="nav-btn" onclick="showTab('integrations', this)"><span>3. Integrations</span><span class="badge">8b-is</span></button>
    <button class="nav-btn" onclick="showTab('connectors', this)"><span>4. Connectors</span><span class="badge" id="nav-conn-cnt">0</span></button>
    <button class="nav-btn" onclick="showTab('memory', this)"><span>5. Memory &amp; Tools</span><span class="badge" id="nav-eng-cnt">0</span></button>
    <button class="nav-btn" onclick="showTab('settings', this)"><span>6. Settings &amp; Audit</span><span class="badge">0x62</span></button>
  </aside>

  <main>
    <!-- CHAT -->
    <section id="tab-chat" class="view active">
      <div class="page-head">
        <div><h1>BeeHive Studio</h1><p>Routes across O(1) Engrams, F_TOSS 9-step coordinator, local kolibry ASM/Metal, and connected providers.</p></div>
        <button class="btn" onclick="refreshAll()">Refresh State</button>
      </div>
      <div class="chips">
        <button class="chip" onclick="quickPrompt('Check workspace architecture and status')">Workspace architecture</button>
        <button class="chip" onclick="quickPrompt('Run kolibry pack5 telemetry summary')">kolibry telemetry</button>
        <button class="chip" onclick="quickPrompt('What capabilities are active?')">Active capabilities</button>
      </div>
      <div id="chat-log" class="chat-log"></div>
      <div class="row">
        <textarea id="chat-input" rows="2" style="flex:1" placeholder="Ask Aristotele... (Cmd/Ctrl+Enter to send)"></textarea>
        <button class="btn primary" style="height:58px;padding-inline:22px" onclick="sendChat()">Send</button>
      </div>
    </section>

    <!-- PROVIDERS -->
    <section id="tab-providers" class="view">
      <div class="page-head">
        <div><h1>Model Providers (23 Built-In)</h1><p>Click <strong>Set Active</strong> on any local daemon, cloud HTTPS key provider, or zero-billing CLI subscription bridge.</p></div>
        <button class="btn" onclick="loadProviders()">Re-probe Endpoints</button>
      </div>
      <div id="providers-grid" class="grid"></div>
    </section>

    <!-- INTEGRATIONS -->
    <section id="tab-integrations" class="view">
      <div class="page-head">
        <div><h1>Protocols &amp; 8b-is Ecosystem</h1><p>Drop-in endpoints for Cursor, Claude Code, OpenAI SDKs, MCP hosts, A2A agents, and companion 8b-is tools.</p></div>
      </div>
      <div class="grid-2" style="margin-bottom:16px">
        <div class="card">
          <h3>OpenAI / Osaurus / Cursor <span class="badge teal">HTTP + SSE</span></h3>
          <pre class="code" id="snip-openai"></pre>
        </div>
        <div class="card">
          <h3>Anthropic / Claude Code <span class="badge teal">/v1/messages</span></h3>
          <pre class="code" id="snip-anthropic"></pre>
        </div>
        <div class="card">
          <h3>MCP 2.0 Server (stdio &amp; HTTP) <span class="badge gold">2024-11-05</span></h3>
          <pre class="code" id="snip-mcp"></pre>
        </div>
        <div class="card">
          <h3>Google A2A &amp; Webhooks <span class="badge">/a2a</span></h3>
          <pre class="code" id="snip-a2a"></pre>
        </div>
      </div>
      <div class="page-head"><div><h1>8b-is &amp; Rust Stack Status</h1></div></div>
      <div id="eco-grid" class="grid"></div>
    </section>

    <!-- CONNECTORS -->
    <section id="tab-connectors" class="view">
      <div class="page-head">
        <div><h1>Connectors</h1><p>Enable, test, or register external MCP servers, OpenAI endpoints, CLI tools, and outgoing webhooks.</p></div>
        <button class="btn" onclick="loadConnectors()">Refresh</button>
      </div>
      <div id="connectors-grid" class="grid" style="margin-bottom:18px"></div>
      <div class="card">
        <h3>Add or Update Connector</h3>
        <div class="grid">
          <div><label>ID (slug)</label><input id="c-id" placeholder="e.g. my-mcp"></div>
          <div><label>Display Name</label><input id="c-name" placeholder="My External MCP"></div>
          <div><label>Kind</label>
            <select id="c-kind">
              <option value="mcp-stdio">mcp-stdio</option>
              <option value="mcp-http">mcp-http</option>
              <option value="openai-provider">openai-provider</option>
              <option value="cli-tool">cli-tool</option>
              <option value="webhook-out">webhook-out</option>
            </select>
          </div>
          <div><label>Target (binary or URL)</label><input id="c-target" placeholder="st or http://127.0.0.1:8088/mcp"></div>
          <div><label>Args (space separated)</label><input id="c-args" placeholder="--mcp"></div>
          <div><label>Required Rung (0-3)</label><input id="c-rung" type="number" min="0" max="3" value="2"></div>
        </div>
        <label>Notes</label><input id="c-notes" placeholder="Optional description">
        <div class="row" style="margin-top:12px"><button class="btn primary" onclick="saveConnector()">Save Connector</button></div>
      </div>
    </section>

    <!-- MEMORY & TOOLS -->
    <section id="tab-memory" class="view">
      <div class="page-head">
        <div><h1>Default Memory, Engrams &amp; Tools</h1><p>Edit Hermes-compatible Markdown memory, inspect O(1) Engrams, and invoke honest-auth gated tools.</p></div>
      </div>
      <div class="grid-2">
        <div class="card">
          <h3>Persistent Memory Docs</h3>
          <div class="row" style="margin-bottom:8px">
            <button class="btn" onclick="selectDoc('MEMORY.md')">MEMORY.md</button>
            <button class="btn" onclick="selectDoc('USER.md')">USER.md</button>
            <button class="btn" onclick="selectDoc('SOUL.md')">SOUL.md</button>
          </div>
          <textarea id="mem-editor" rows="12"></textarea>
          <div class="row" style="margin-top:8px">
            <button class="btn primary" onclick="saveMemoryDoc()">Save Document</button>
            <input id="mem-search-q" style="flex:1" placeholder="Search memory & SKILL.md...">
            <button class="btn" onclick="searchMemory()">Search</button>
          </div>
          <pre class="code" id="mem-search-out">Memory status loaded.</pre>
        </div>

        <div class="card">
          <h3>Interactive Tool Runner <span class="badge gold" id="tool-rung-badge">honest-auth</span></h3>
          <label>Select Tool</label>
          <select id="tool-select"></select>
          <label>Arguments JSON</label>
          <textarea id="tool-args" rows="3">{}</textarea>
          <div class="row" style="margin-top:8px">
            <button class="btn primary" onclick="runTool()">Run Tool</button>
            <button class="btn" onclick="loadEngrams()">Reload Engrams</button>
          </div>
          <pre class="code" id="tool-out">Select any MCP tool and click Run Tool.</pre>
          <label>O(1) Engram Table (<span id="eng-cnt">0</span>) &amp; Skills (<span id="skill-cnt">0</span>)</label>
          <pre class="code" id="engram-out">[]</pre>
        </div>
      </div>
    </section>

    <!-- SETTINGS & AUDIT -->
    <section id="tab-settings" class="view">
      <div class="page-head">
        <div><h1>Settings &amp; SPHIST/1 Audit</h1><p>Simple live controls persisted directly to <code>config.json</code> and <code>policy.json</code>.</p></div>
      </div>
      <div class="grid-2">
        <div class="card">
          <h3>Runtime &amp; Provider Settings</h3>
          <label>Primary Provider Preset or URL</label>
          <select id="s-provider"></select>
          <label>Default Model</label>
          <input id="s-model" placeholder="kolibry-pack5">
          <label>Fallback Chain (comma separated)</label>
          <input id="s-fallbacks" placeholder="ollama, osaurus, openrouter, anthropic, gemini, openai">
          <label>honest-auth Capability Rung</label>
          <div class="rungs" id="s-rungs">
            <button class="rung-btn" data-rung="0" onclick="pickRung(0)">Rung 0<br>ReadOnly</button>
            <button class="rung-btn" data-rung="1" onclick="pickRung(1)">Rung 1<br>Workspace</button>
            <button class="rung-btn" data-rung="2" onclick="pickRung(2)">Rung 2<br>ToolExec</button>
            <button class="rung-btn" data-rung="3" onclick="pickRung(3)">Rung 3<br>ExternalNet</button>
          </div>
          <label>Denied Programs (policy.json, comma separated)</label>
          <input id="s-denied" placeholder="rm, mkfs, dd, shutdown">
          <label>Allowed Programs Override (optional, empty = unrestricted except denied)</label>
          <input id="s-allowed" placeholder="">
          <div class="row" style="margin-top:14px">
            <button class="btn primary" onclick="saveSettings()">Save Settings</button>
            <button class="btn" onclick="loadSettings()">Revert</button>
          </div>
        </div>

        <div class="card">
          <h3>SPHIST/1 Cryptographic Audit <span class="badge teal">0x62 Verified</span></h3>
          <pre class="code" id="sphist-out">loading...</pre>
          <div class="row" style="margin-top:8px">
            <button class="btn" onclick="loadHealth()">Verify SPHIST/1</button>
          </div>
          <label>State Home Directory</label>
          <pre class="code" id="home-out">-</pre>
        </div>
      </div>
    </section>
  </main>
</div>

<div id="toast" class="toast"></div>

<script>
const ORIGIN = window.location.origin;
let CUR_DOC = 'MEMORY.md';
let MEM_DOCS = {};
let PICKED_RUNG = 1;
let CHAT_HIST = [];

function toast(msg){
  const el=document.getElementById('toast');
  el.textContent=msg;
  el.style.display='block';
  clearTimeout(window._t);
  window._t=setTimeout(()=>el.style.display='none',2600);
}
function toggleTheme(){
  const h=document.documentElement;
  h.dataset.theme = h.dataset.theme==='dark' ? 'light' : 'dark';
}
function showTab(name, btn){
  document.querySelectorAll('.view').forEach(v=>v.classList.remove('active'));
  document.querySelectorAll('.nav-btn').forEach(b=>b.classList.remove('active'));
  document.getElementById('tab-'+name).classList.add('active');
  if(btn) btn.classList.add('active');
}
async function api(path, body){
  const opt = body===undefined ? {method:'GET'} : {method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)};
  const r = await fetch(path, opt);
  return await r.json();
}
function esc(s){return String(s).replace(/[&<>]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;'}[c]))}

function populateSnippets(ws){
  document.getElementById('snip-openai').textContent =
    `OPENAI_BASE_URL=${ORIGIN}/v1\nOPENAI_API_KEY=local\ncurl ${ORIGIN}/v1/chat/completions \\\n  -H 'Content-Type: application/json' \\\n  -d '{"model":"aristotele-beehive","messages":[{"role":"user","content":"status"}]}'`;
  document.getElementById('snip-anthropic').textContent =
    `ANTHROPIC_BASE_URL=${ORIGIN}\nANTHROPIC_API_KEY=local\ncurl ${ORIGIN}/v1/messages \\\n  -H 'Content-Type: application/json' \\\n  -d '{"model":"claude-sonnet-4","max_tokens":256,"messages":[{"role":"user","content":"hello"}]}'`;
  document.getElementById('snip-mcp').textContent =
    JSON.stringify({mcpServers:{aristotele:{command:'aristotele',args:['mcp','--workspace',ws||'YOUR_REPO','--rung','1']}}},null,2);
  document.getElementById('snip-a2a').textContent =
    `Agent Card: GET ${ORIGIN}/.well-known/agent.json\nA2A Task:   POST ${ORIGIN}/a2a\nWebhook:    POST ${ORIGIN}/v1/webhook  {"text":"..."}`;
}

async function loadHealth(){
  const h = await api('/health');
  document.getElementById('hdr-ver').textContent = 'v'+(h.version||'0.3.0');
  document.getElementById('hdr-hw').textContent = `${h.os}/${h.arch} · ${h.cpu_isa}`;
  document.getElementById('hdr-sphist').textContent = `SPHIST: ${h.sphist_events}`;
  const sp = await api('/v1/sphist');
  document.getElementById('sphist-out').textContent = JSON.stringify(sp, null, 2);
}

async function loadSettings(){
  const s = await api('/v1/settings');
  document.getElementById('hdr-prov').textContent = 'provider: '+s.primary_provider;
  document.getElementById('hdr-rung').textContent = 'Rung '+s.default_rung;
  document.getElementById('s-model').value = s.default_model || 'kolibry-pack5';
  document.getElementById('s-fallbacks').value = (s.fallback_providers||[]).join(', ');
  document.getElementById('s-denied').value = (s.denied_programs||[]).join(', ');
  document.getElementById('s-allowed').value = (s.allowed_programs||[]).join(', ');
  document.getElementById('home-out').textContent = `home: ${s.home_dir || '(ephemeral memory-off)'}\nworkspace: ${s.workspace_root}`;
  pickRung(s.default_rung ?? 1);
  const sel = document.getElementById('s-provider');
  if(sel.options.length && Array.from(sel.options).some(o=>o.value===s.primary_provider)){
    sel.value = s.primary_provider;
  }
  populateSnippets(s.workspace_root);
}

function pickRung(r){
  PICKED_RUNG = Number(r);
  document.querySelectorAll('.rung-btn').forEach(b=>b.classList.toggle('active', Number(b.dataset.rung)===PICKED_RUNG));
}

async function saveSettings(){
  const split = v => v.split(',').map(s=>s.trim()).filter(Boolean);
  const res = await api('/v1/settings', {
    primary_provider: document.getElementById('s-provider').value,
    default_model: document.getElementById('s-model').value,
    default_rung: PICKED_RUNG,
    fallback_providers: split(document.getElementById('s-fallbacks').value),
    denied_programs: split(document.getElementById('s-denied').value),
    allowed_programs: split(document.getElementById('s-allowed').value)
  });
  if(res.error){ toast('Error: '+res.error.message); return; }
  toast('Settings saved & SPHIST/1 sealed');
  await loadSettings();
  await loadHealth();
}

async function setProvider(id, model){
  const res = await api('/v1/settings', {primary_provider: id, default_model: model, default_rung: id==='kolibry' ? PICKED_RUNG : Math.max(PICKED_RUNG, 3)});
  if(res.error){ toast('Error: '+res.error.message); return; }
  toast('Switched provider -> '+id);
  await loadSettings();
  await loadHealth();
}

async function loadProviders(){
  const res = await api('/v1/providers');
  const list = res.providers || [];
  document.getElementById('nav-prov-cnt').textContent = String(list.length);
  const sel = document.getElementById('s-provider');
  const prev = sel.value;
  sel.innerHTML = list.map(p=>`<option value="${esc(p.id)}">${esc(p.id)} (${esc(p.dialect)})</option>`).join('');
  if(prev) sel.value = prev;
  document.getElementById('providers-grid').innerHTML = list.map(p=>`
    <div class="card">
      <h3><span>${esc(p.id)}</span><span class="badge ${p.available?'teal':''}">${p.available?'READY':'idle'}</span></h3>
      <div class="muted">${esc(p.name)}</div>
      <div class="muted" style="margin:6px 0;font-family:var(--mono);font-size:11.5px">model: ${esc(p.default_model)}<br>${esc(p.detail)}</div>
      <button class="btn primary" onclick="setProvider('${esc(p.id)}','${esc(p.default_model)}')">Set Active</button>
    </div>
  `).join('');
}

async function loadEcosystem(){
  const res = await api('/v1/ecosystem');
  const items = res.ecosystem || [];
  document.getElementById('eco-grid').innerHTML = items.map(e=>`
    <div class="card">
      <h3><span>${esc(e.name)}</span><span class="badge ${(e.in_process||e.binary)?'teal':''}">${e.binary?'installed':(e.in_process?'in-process':'catalog')}</span></h3>
      <p class="muted">${esc(e.role)}</p>
      <pre class="code">${esc(e.mcp_hint)}</pre>
    </div>
  `).join('');
}

async function loadConnectors(){
  const res = await api('/v1/connectors');
  const items = res.connectors || [];
  document.getElementById('nav-conn-cnt').textContent = String(items.length);
  document.getElementById('connectors-grid').innerHTML = items.map(c=>`
    <div class="card">
      <h3>
        <span>${esc(c.name)}</span>
        <label class="switch"><input type="checkbox" ${c.enabled?'checked':''} onchange="toggleConnector('${esc(c.id)}', this.checked)"><span class="slider"></span></label>
      </h3>
      <div class="row" style="margin-bottom:6px">
        <span class="badge gold">${esc(c.kind)}</span>
        <span class="badge">Rung ${c.required_rung}</span>
        <span class="badge ${c.detected?'teal':''}">${c.detected?'detected':'standby'}</span>
      </div>
      <div class="muted" style="font-family:var(--mono);font-size:11.5px;margin-bottom:8px">${esc(c.target)} ${esc((c.args||[]).join(' '))}<br>${esc(c.status_detail)}</div>
      <div class="muted" style="margin-bottom:10px">${esc(c.notes)}</div>
      <div class="row">
        <button class="btn" onclick="testConnector('${esc(c.id)}')">Test</button>
        <button class="btn danger" onclick="deleteConnector('${esc(c.id)}')">Remove</button>
      </div>
    </div>
  `).join('');
}

async function toggleConnector(id, enabled){
  await api('/v1/connectors/toggle', {id, enabled});
  toast(`${id} ${enabled?'enabled':'disabled'}`);
  loadConnectors();
}
async function testConnector(id){
  toast('Testing '+id+'...');
  const res = await api('/v1/connectors/test', {id});
  toast(`${res.ok?'OK':'FAIL'} (${res.latency_ms} ms): ${res.message}`);
}
async function saveConnector(){
  const id=document.getElementById('c-id').value.trim();
  const target=document.getElementById('c-target').value.trim();
  if(!id||!target){toast('ID and Target required');return;}
  const res = await api('/v1/connectors', {
    id,
    name: document.getElementById('c-name').value.trim() || id,
    kind: document.getElementById('c-kind').value,
    enabled: true,
    target,
    args: document.getElementById('c-args').value.split(/\s+/).filter(Boolean),
    required_rung: Number(document.getElementById('c-rung').value)||2,
    notes: document.getElementById('c-notes').value.trim()
  });
  if(res.error){toast(res.error.message);return;}
  toast('Saved connector '+id);
  loadConnectors();
}
async function deleteConnector(id){
  await api('/v1/connectors/delete', {id});
  toast('Removed connector '+id);
  loadConnectors();
}

async function loadMemory(){
  const res = await api('/v1/memory');
  MEM_DOCS = res.docs || {};
  if(res.content && !MEM_DOCS['MEMORY.md']) MEM_DOCS['MEMORY.md'] = res.content;
  document.getElementById('skill-cnt').textContent = String((res.skills||[]).length);
  selectDoc(CUR_DOC);
}
function selectDoc(name){
  CUR_DOC = name;
  document.getElementById('mem-editor').value = MEM_DOCS[name] || '(home directory not initialized — run `aristotele setup` or pass --home)';
}
async function saveMemoryDoc(){
  const res = await api('/v1/memory', {doc: CUR_DOC, content: document.getElementById('mem-editor').value});
  if(res.error){toast(res.error.message);return;}
  toast('Saved '+CUR_DOC);
  await loadMemory();
}
async function searchMemory(){
  const q=document.getElementById('mem-search-q').value.trim();
  if(!q)return;
  const res = await api('/v1/tools/call', {name:'memory_search', arguments:{query:q}});
  document.getElementById('mem-search-out').textContent = res.output || JSON.stringify(res);
}

async function loadTools(){
  const res = await api('/v1/tools');
  const tools = res.tools || [];
  document.getElementById('tool-select').innerHTML = tools.map(t=>`<option value="${esc(t.name)}">${esc(t.name)} [${esc(t.required_rung)}]</option>`).join('');
}
async function runTool(){
  const name=document.getElementById('tool-select').value;
  let args={};
  try{args=JSON.parse(document.getElementById('tool-args').value||'{}');}catch(e){toast('Invalid tool JSON');return;}
  const res = await api('/v1/tools/call', {name, arguments:args});
  document.getElementById('tool-out').textContent = `[${res.allowed?'ALLOWED':'REFUSED'} | witness=${res.witness_seal}]\n${res.output}`;
  loadHealth();
}
async function loadEngrams(){
  const res = await api('/v1/engram');
  document.getElementById('eng-cnt').textContent = String(res.count||0);
  document.getElementById('nav-eng-cnt').textContent = String(res.count||0);
  document.getElementById('engram-out').textContent = JSON.stringify(res.entries||[], null, 2);
}

function renderChat(){
  const log = document.getElementById('chat-log');
  if(!CHAT_HIST.length){
    log.innerHTML = '<div class="msg bot">Ready. All responses are sealed in <code>SPHIST/1</code> with a 64-byte <code>0x62</code> witness.</div>';
    return;
  }
  log.innerHTML = CHAT_HIST.map((m,idx)=>`
    <div class="msg ${m.role}">
      <div>${esc(m.text)}</div>
      ${m.meta ? `<div class="msg-meta"><span>${esc(m.meta)}</span>${m.prompt?`<button class="chip" onclick="promoteIdx(${idx})">Promote to Engram</button>`:''}</div>` : ''}
    </div>
  `).join('');
  log.scrollTop = log.scrollHeight;
}
function quickPrompt(txt){document.getElementById('chat-input').value = txt; sendChat();}
async function sendChat(){
  const inp = document.getElementById('chat-input');
  const prompt = inp.value.trim();
  if(!prompt) return;
  inp.value = '';
  CHAT_HIST.push({role:'user', text:prompt});
  renderChat();
  const r = await api('/v1/chat/completions', {model:'aristotele-beehive', messages:[{role:'user', content:prompt}]});
  const reply = (r.choices&&r.choices[0]&&r.choices[0].message) ? r.choices[0].message.content : JSON.stringify(r);
  const a = r.aristotele || {};
  const meta = `band=${a.winning_band||'-'} | engram_hit=${Boolean(a.engram_hit)} | ${a.latency_us||0}us | witness=${(a.witness_seal||'').slice(0,16)}...`;
  CHAT_HIST.push({role:'bot', text:reply, meta, prompt, reply});
  renderChat();
  loadHealth();
  loadEngrams();
}
async function promoteIdx(idx){
  const item = CHAT_HIST[idx];
  if(!item) return;
  await api('/v1/engram', {prompt:item.prompt, response:item.reply, skill:'studio-promoted'});
  toast('Promoted into O(1) Engram cache');
  loadEngrams();
  loadHealth();
}

document.getElementById('chat-input').addEventListener('keydown', e=>{
  if((e.metaKey||e.ctrlKey) && e.key==='Enter') sendChat();
});

async function refreshAll(){
  await loadProviders();
  await loadSettings();
  await loadHealth();
  await loadEcosystem();
  await loadConnectors();
  await loadMemory();
  await loadTools();
  await loadEngrams();
  renderChat();
}
refreshAll();
</script>
</body>
</html>
"##;
