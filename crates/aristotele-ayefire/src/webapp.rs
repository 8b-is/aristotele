//! Self-contained Sovereign BeeHive WebApp UI (`GET /` and `GET /app`) + Standalone Static Studio (`docs/studio.html`).
//! Combines non-technical-first UX, Hermes multi-session chat, built-in MemPalace + Honcho,
//! 6 curated themes, multimodal image support, and official Firebase AI Logic Hybrid Inference (v13.4.0).

/// Polished single-file WebApp serving both local `aristotele app` daemon and standalone Firebase/GitHub Pages Studio.
pub const WEBAPP_HTML: &str = r####"<!doctype html>
<html lang="en" data-theme="midnight-honey">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Aristotele — Personal Hybrid AI Studio</title>
<style>
:root, html[data-theme="midnight-honey"] {
  --bg:#0b0e14; --bg2:#101521; --panel:#161d2c; --panel2:#1d263a; --line:#27324a;
  --fg:#f2f5fa; --muted:#97a4ba; --accent:#f3c247; --accent-fg:#0b0e14; --accent-soft:rgba(243,194,71,.14);
  --good:#3bd6c6; --good-soft:rgba(59,214,198,.13); --warn:#ff7684; --warn-soft:rgba(255,118,132,.13);
  --info:#60a5fa; --info-soft:rgba(96,165,250,.14); --shadow:0 12px 32px rgba(0,0,0,.35);
}
html[data-theme="daylight-paper"] {
  --bg:#f7f5f0; --bg2:#ffffff; --panel:#ffffff; --panel2:#efece4; --line:#ded8cb;
  --fg:#1c1b18; --muted:#68635a; --accent:#b86e00; --accent-fg:#ffffff; --accent-soft:rgba(184,110,0,.11);
  --good:#0c8578; --good-soft:rgba(12,133,120,.10); --warn:#c92a3e; --warn-soft:rgba(201,42,62,.10);
  --info:#2563eb; --info-soft:rgba(37,99,235,.10); --shadow:0 8px 24px rgba(30,25,15,.08);
}
html[data-theme="nordic-frost"] {
  --bg:#0a111a; --bg2:#0f1926; --panel:#142233; --panel2:#1b2d43; --line:#253c56;
  --fg:#eef5fc; --muted:#8ea8c3; --accent:#38bdf8; --accent-fg:#07131e; --accent-soft:rgba(56,189,248,.14);
  --good:#34d399; --good-soft:rgba(52,211,153,.13); --warn:#fb7185; --warn-soft:rgba(251,113,133,.13);
  --info:#818cf8; --info-soft:rgba(129,140,248,.14); --shadow:0 12px 32px rgba(0,0,0,.38);
}
html[data-theme="matcha-sage"] {
  --bg:#f2f6f1; --bg2:#fafcf9; --panel:#ffffff; --panel2:#e6eee4; --line:#cfddcb;
  --fg:#17241a; --muted:#566a59; --accent:#2d6a4f; --accent-fg:#ffffff; --accent-soft:rgba(45,106,79,.11);
  --good:#15803d; --good-soft:rgba(21,128,61,.11); --warn:#be123c; --warn-soft:rgba(190,18,60,.10);
  --info:#0284c7; --info-soft:rgba(2,132,199,.10); --shadow:0 8px 24px rgba(20,45,25,.07);
}
html[data-theme="sunset-ember"] {
  --bg:#130d18; --bg2:#1b1222; --panel:#24182d; --panel2:#2e2039; --line:#3f2d4d;
  --fg:#f9eff4; --muted:#b59ec0; --accent:#fb923c; --accent-fg:#1a0c05; --accent-soft:rgba(251,146,60,.15);
  --good:#2dd4bf; --good-soft:rgba(45,212,191,.13); --warn:#f43f5e; --warn-soft:rgba(244,63,94,.14);
  --info:#c084fc; --info-soft:rgba(192,132,252,.14); --shadow:0 12px 32px rgba(8,3,14,.45);
}
html[data-theme="high-contrast"] {
  --bg:#000000; --bg2:#0a0a0a; --panel:#121212; --panel2:#1f1f1f; --line:#606060;
  --fg:#ffffff; --muted:#d4d4d4; --accent:#ffd400; --accent-fg:#000000; --accent-soft:rgba(255,212,0,.18);
  --good:#00f59b; --good-soft:rgba(0,245,155,.15); --warn:#ff5c77; --warn-soft:rgba(255,92,119,.18);
  --info:#7dd3fc; --info-soft:rgba(125,211,252,.18); --shadow:none;
}
:root {
  --sans:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Inter,"Helvetica Neue",sans-serif;
  --mono:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;
  --r:14px;
}
*{box-sizing:border-box}
html,body{margin:0;height:100%;background:var(--bg);color:var(--fg);font:15px/1.55 var(--sans);-webkit-font-smoothing:antialiased}
button{font:inherit;color:inherit}
svg.ic{width:15px;height:15px;flex-shrink:0;vertical-align:-2px}
.app{display:grid;grid-template-columns:276px 1fr;height:100vh;overflow:hidden}
aside{background:var(--bg2);border-right:1px solid var(--line);display:flex;flex-direction:column;min-height:0;z-index:25}
.sb-top{padding:16px 14px 12px;border-bottom:1px solid var(--line)}
.brand-row{display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:12px}
.brand{display:flex;align-items:center;gap:9px;font-weight:800;font-size:16px;letter-spacing:-.01em}
.logo-mark{width:30px;height:30px;border-radius:10px;background:var(--accent-soft);border:1px solid var(--accent);color:var(--accent);display:grid;place-items:center;font:800 11.5px var(--mono)}
.new-chat-btn{width:100%;padding:10px 14px;border-radius:11px;border:1px solid var(--accent);background:var(--accent);color:var(--accent-fg);font-weight:700;cursor:pointer;display:flex;align-items:center;justify-content:center;gap:8px;transition:filter .15s,transform .12s}
.new-chat-btn:hover{filter:brightness(1.06);transform:translateY(-1px)}
.sb-search-wrap{position:relative;margin-top:10px}
.sb-search-wrap svg.ic{position:absolute;left:10px;top:50%;transform:translateY(-50%);color:var(--muted)}
.sb-search{width:100%;padding:8px 11px 8px 31px;border-radius:10px;border:1px solid var(--line);background:var(--bg);color:var(--fg);font-size:13.5px;outline:none}
.sb-search:focus{border-color:var(--accent)}
.sb-label{padding:11px 16px 5px;font:700 11px var(--sans);text-transform:uppercase;letter-spacing:.07em;color:var(--muted)}
.chat-list{flex:1;overflow-y:auto;padding:4px 10px 10px;min-height:0}
.sess-item{display:flex;align-items:center;gap:7px;padding:8.5px 10px;border-radius:10px;cursor:pointer;border:1px solid transparent;margin-bottom:3px;font-size:13.5px;color:var(--muted);transition:background .12s}
.sess-item:hover{background:var(--panel2);color:var(--fg)}
.sess-item.active{background:var(--accent-soft);color:var(--fg);border-color:var(--accent)}
.sess-title{flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.sess-act{opacity:0;display:flex;gap:2px}
.sess-item:hover .sess-act,.sess-item.active .sess-act{opacity:1}
.icon-btn{background:none;border:none;cursor:pointer;padding:4px;border-radius:7px;color:var(--muted);display:inline-flex;align-items:center}
.icon-btn:hover{background:var(--panel);color:var(--fg)}
.sb-nav{border-top:1px solid var(--line);padding:10px;display:flex;flex-direction:column;gap:3px}
.nav-btn{width:100%;display:flex;align-items:center;justify-content:space-between;padding:9px 12px;border-radius:10px;border:1px solid transparent;background:none;color:var(--muted);font-weight:600;font-size:14px;cursor:pointer;text-align:left;transition:background .12s}
.nav-btn .nav-l{display:flex;align-items:center;gap:9px}
.nav-btn:hover{background:var(--panel2);color:var(--fg)}
.nav-btn.active{background:var(--accent-soft);color:var(--accent);border-color:rgba(243,194,71,.35)}
.pill{display:inline-flex;align-items:center;gap:5px;padding:3px 9px;border-radius:999px;font-size:11.5px;font-weight:600;border:1px solid var(--line);background:var(--panel2);color:var(--muted);white-space:nowrap}
.pill.accent{background:var(--accent-soft);color:var(--accent);border-color:var(--accent)}
.pill.good{background:var(--good-soft);color:var(--good);border-color:var(--good)}
.pill.info{background:var(--info-soft);color:var(--info);border-color:var(--info)}
.pill.warn{background:var(--warn-soft);color:var(--warn);border-color:var(--warn)}

.main-col{display:flex;flex-direction:column;min-width:0;min-height:0;background:var(--bg)}
header.topbar{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:10px 20px;background:var(--bg2);border-bottom:1px solid var(--line);flex-shrink:0}
.tb-left{display:flex;align-items:center;gap:10px;min-width:0}
.tb-title{font-weight:700;font-size:15px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;cursor:pointer}
.tb-title:hover{color:var(--accent)}
.tb-right{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
.theme-dots{display:flex;align-items:center;gap:5px;padding:4px 8px;border-radius:999px;border:1px solid var(--line);background:var(--panel)}
.dot{width:14px;height:14px;border-radius:50%;cursor:pointer;border:2px solid transparent;padding:0;transition:transform .15s}
.dot.active{border-color:var(--fg);transform:scale(1.16)}
.mobile-menu{display:none;background:var(--panel2);border:1px solid var(--line);border-radius:8px;padding:5px 10px;cursor:pointer}
@media(max-width:860px){
  .app{grid-template-columns:1fr}
  aside{position:fixed;inset:0 auto 0 0;width:276px;transform:translateX(-100%);transition:.2s;box-shadow:var(--shadow)}
  aside.open{transform:translateX(0)}
  .mobile-menu{display:inline-flex;align-items:center;gap:6px}
}

.content{flex:1;min-height:0;overflow-y:auto;padding:22px}
.view{display:none;max-width:1050px;margin:0 auto;width:100%}
.view.active{display:block}
#view-chat.active{display:flex;flex-direction:column;height:100%;max-width:880px}

.chat-scroll{flex:1;overflow-y:auto;padding-bottom:12px;display:flex;flex-direction:column;gap:14px}
.welcome-box{margin:auto 0;padding:24px 10px;text-align:center}
.welcome-box h1{margin:0 0 8px;font-size:2.05rem;letter-spacing:-.02em}
.welcome-box p{margin:0 auto 18px;max-width:590px;color:var(--muted)}
.hero-banner{background:var(--panel);border:1px solid var(--line);border-radius:var(--r);padding:15px 18px;max-width:660px;margin:0 auto 20px;display:flex;align-items:center;justify-content:space-between;gap:14px;text-align:left;flex-wrap:wrap;box-shadow:var(--shadow)}
.starter-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:10px;max-width:740px;margin:0 auto}
.starter-card{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:13px 15px;text-align:left;cursor:pointer;transition:.15s}
.starter-card:hover{border-color:var(--accent);transform:translateY(-1px)}
.starter-card strong{display:block;font-size:14px;margin-bottom:3px}
.starter-card span{color:var(--muted);font-size:12.5px}

.msg-wrap{display:flex;flex-direction:column;gap:5px}
.msg-wrap.user{align-items:flex-end}
.msg-wrap.assistant{align-items:flex-start}
.bubble{max-width:86%;padding:13px 17px;border-radius:16px;border:1px solid var(--line);line-height:1.6;word-wrap:break-word}
.msg-wrap.user .bubble{background:var(--accent-soft);border-color:var(--accent);border-bottom-right-radius:5px}
.msg-wrap.assistant .bubble{background:var(--panel);border-bottom-left-radius:5px;width:fit-content}
.bubble p{margin:0 0 9px}.bubble p:last-child{margin-bottom:0}
.bubble ul,.bubble ol{margin:6px 0 9px 20px;padding:0}.bubble li{margin-bottom:4px}
.bubble code{font:13px var(--mono);background:var(--panel2);padding:2px 6px;border-radius:6px}
.bubble pre{background:var(--bg);border:1px solid var(--line);border-radius:10px;padding:11px 13px;overflow-x:auto;font:12.5px/1.45 var(--mono);margin:8px 0}
.bubble pre code{background:none;padding:0}
.bubble blockquote{margin:8px 0;padding:6px 12px;border-left:3px solid var(--accent);background:var(--panel2);border-radius:0 8px 8px 0;color:var(--muted)}
.msg-img{max-width:240px;max-height:180px;border-radius:10px;margin-bottom:8px;border:1px solid var(--line);display:block}
.msg-actions{display:flex;align-items:center;gap:6px;flex-wrap:wrap;padding:0 2px}
.tiny-btn{background:none;border:none;color:var(--muted);font-size:12px;cursor:pointer;padding:3px 7px;border-radius:6px;display:inline-flex;align-items:center;gap:4px}
.tiny-btn:hover{background:var(--panel2);color:var(--fg)}
.dev-meta{font:11.5px var(--mono);color:var(--muted);background:var(--panel2);border:1px solid var(--line);border-radius:8px;padding:5px 10px;margin-top:2px;display:none}
.dev-meta.show, body.dev-on .dev-meta{display:block}
.dev-only{display:none!important}
body.dev-on .dev-only{display:block!important}

.hybrid-bar{display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;margin-bottom:8px;padding:0 2px}
.seg{display:inline-flex;background:var(--panel);border:1px solid var(--line);border-radius:999px;padding:3px;gap:2px;flex-wrap:wrap}
.seg button{border:none;background:none;color:var(--muted);padding:4px 10px;border-radius:999px;font-size:12px;font-weight:600;cursor:pointer;display:inline-flex;align-items:center;gap:5px}
.seg button.active{background:var(--accent);color:var(--accent-fg)}

.att-strip{display:none;align-items:center;gap:8px;padding:6px 10px;background:var(--panel2);border:1px solid var(--line);border-radius:11px;margin-bottom:8px}
.att-strip.show{display:flex}
.att-strip img{width:40px;height:40px;object-fit:cover;border-radius:7px;border:1px solid var(--line)}

.composer{background:var(--panel);border:1px solid var(--line);border-radius:16px;padding:10px 12px;display:flex;gap:8px;align-items:flex-end;box-shadow:var(--shadow);flex-shrink:0}
.composer textarea{flex:1;border:none;background:transparent;color:var(--fg);font:inherit;resize:none;outline:none;max-height:140px;padding:5px 2px}
.btn{padding:9px 14px;border-radius:10px;border:1px solid var(--line);background:var(--panel2);color:var(--fg);font-weight:600;font-size:13.5px;cursor:pointer;transition:.15s;display:inline-flex;align-items:center;gap:6px}
.btn:hover{filter:brightness(1.08)}
.btn.primary{background:var(--accent);color:var(--accent-fg);border-color:var(--accent);font-weight:700}
.btn.danger{color:var(--warn);border-color:var(--warn)}
.btn.sm{padding:6px 11px;font-size:12.5px;border-radius:8px}

.page-head{display:flex;align-items:flex-end;justify-content:space-between;gap:12px;flex-wrap:wrap;margin-bottom:18px}
.page-head h1{margin:0;font-size:1.55rem;letter-spacing:-.02em}
.page-head p{margin:4px 0 0;color:var(--muted);font-size:14px}
.subtabs{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:18px;border-bottom:1px solid var(--line);padding-bottom:10px}
.subtab{padding:7px 14px;border-radius:999px;border:1px solid var(--line);background:var(--panel);color:var(--muted);font-weight:600;font-size:13.5px;cursor:pointer}
.subtab.active{background:var(--accent-soft);color:var(--accent);border-color:var(--accent)}
.subpanel{display:none}.subpanel.active{display:block}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(275px,1fr));gap:14px}
.grid-2{display:grid;grid-template-columns:repeat(auto-fit,minmax(350px,1fr));gap:16px}
.card{background:var(--panel);border:1px solid var(--line);border-radius:var(--r);padding:17px}
.card.hero{border-color:var(--accent);box-shadow:var(--shadow)}
.card h3{margin:0 0 8px;font-size:15.5px;display:flex;align-items:center;justify-content:space-between;gap:8px}
.muted{color:var(--muted);font-size:13.5px}
.row{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
label{display:block;font-size:12.5px;font-weight:600;color:var(--muted);margin:10px 0 4px}
input.inp,select.inp,textarea.inp{width:100%;padding:9px 12px;border-radius:10px;border:1px solid var(--line);background:var(--bg);color:var(--fg);font:inherit;outline:none}
input.inp:focus,select.inp:focus,textarea.inp:focus{border-color:var(--accent)}
textarea.inp.mono{font-family:var(--mono);font-size:12.5px}
pre.code{background:var(--bg);border:1px solid var(--line);border-radius:10px;padding:12px;font:12.5px/1.45 var(--mono);overflow-x:auto;white-space:pre-wrap;margin:8px 0}

.switch{position:relative;display:inline-block;width:42px;height:23px;flex-shrink:0}
.switch input{opacity:0;width:0;height:0}
.slider{position:absolute;inset:0;background:var(--line);border-radius:999px;cursor:pointer;transition:.2s}
.slider:before{content:"";position:absolute;height:17px;width:17px;left:3px;bottom:3px;background:#fff;border-radius:50%;transition:.2s}
.switch input:checked + .slider{background:var(--good)}
.switch input:checked + .slider:before{transform:translateX(19px)}

.theme-card{border:2px solid var(--line);border-radius:var(--r);padding:14px;cursor:pointer;background:var(--panel);transition:.15s;text-align:left}
.theme-card.active{border-color:var(--accent);background:var(--accent-soft)}
.theme-preview{height:38px;border-radius:8px;display:flex;align-items:center;gap:6px;padding:0 10px;margin-bottom:10px;border:1px solid rgba(128,128,128,.25)}
.swatch{width:16px;height:16px;border-radius:50%}
.safety-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:10px;margin-top:8px}
.safety-card{border:2px solid var(--line);border-radius:12px;padding:13px;cursor:pointer;background:var(--bg);text-align:left}
.safety-card.active{border-color:var(--accent);background:var(--accent-soft)}
.safety-card strong{display:block;margin-bottom:4px}
.toast{position:fixed;bottom:20px;right:20px;background:var(--panel);border:1px solid var(--accent);color:var(--fg);padding:11px 16px;border-radius:12px;font-weight:600;font-size:13.5px;display:none;z-index:80;box-shadow:var(--shadow)}
</style>
</head>
<body>
<div class="app">
  <aside id="sidebar">
    <div class="sb-top">
      <div class="brand-row">
        <div class="brand"><span class="logo-mark">0x62</span><span>Aristotele</span></div>
        <span class="pill" id="sb-ver">v0.6.0</span>
      </div>
      <button class="new-chat-btn" onclick="createNewChat()"><span id="ic-plus"></span><span>New Chat</span></button>
      <div class="sb-search-wrap">
        <span id="ic-search"></span>
        <input class="sb-search" id="chat-filter" placeholder="Search conversations..." oninput="renderSessionList()">
      </div>
    </div>
    <div class="sb-label">Conversations</div>
    <div class="chat-list" id="chat-list"></div>
    <div class="sb-nav">
      <button class="nav-btn active" data-view="chat" onclick="showView('chat')"><span class="nav-l" data-ic="chat"><span>Chat</span></span><span class="pill" id="nav-sess-cnt">0</span></button>
      <button class="nav-btn" data-view="memory" onclick="showView('memory')"><span class="nav-l" data-ic="brain"><span>Memory</span></span><span class="pill" id="nav-mem-cnt">0</span></button>
      <button class="nav-btn" data-view="models" onclick="showView('models')"><span class="nav-l" data-ic="sparkles"><span>AI Models</span></span><span class="pill" id="nav-prov-cnt">23</span></button>
      <button class="nav-btn" data-view="apps" onclick="showView('apps')"><span class="nav-l" data-ic="plug"><span>Apps &amp; Tools</span></span><span class="pill" id="nav-conn-cnt">0</span></button>
      <button class="nav-btn" data-view="settings" onclick="showView('settings')"><span class="nav-l" data-ic="sliders"><span>Settings</span></span></button>
    </div>
  </aside>

  <div class="main-col">
    <header class="topbar">
      <div class="tb-left">
        <button class="mobile-menu" onclick="toggleSidebar()">Menu</button>
        <div class="tb-title" id="top-chat-title" onclick="promptRenameCurrent()" title="Click to rename conversation">New chat</div>
      </div>
      <div class="tb-right">
        <span class="pill good" id="top-privacy-pill" title="Percentage of turns kept completely private on-device">100% On-Device</span>
        <button class="pill accent" id="top-model-pill" onclick="showView('models')" style="cursor:pointer" title="Configure Firebase Hybrid &amp; AI Models">Offline Mode</button>
        <div class="theme-dots" id="top-theme-dots" title="Switch Theme"></div>
        <button class="btn sm" id="dev-toggle-btn" onclick="toggleDevMode()">Dev Mode: Off</button>
      </div>
    </header>

    <div class="content">
      <!-- CHAT -->
      <section id="view-chat" class="view active">
        <div id="chat-scroll" class="chat-scroll"></div>
        <div class="hybrid-bar">
          <div class="seg" id="route-seg">
            <button id="rm-prefer_on_device" onclick="setQuickRoute('prefer_on_device')">Hybrid: Auto (Nano -> Cloud)</button>
            <button id="rm-only_on_device" onclick="setQuickRoute('only_on_device')">Private Only</button>
            <button id="rm-prefer_in_cloud" onclick="setQuickRoute('prefer_in_cloud')">Cloud First</button>
            <button id="rm-local_rust" onclick="setQuickRoute('local_rust')">Local / Configured AI</button>
          </div>
          <span class="pill" id="nano-status-pill">Checking Gemini Nano...</span>
        </div>
        <div class="att-strip" id="att-strip">
          <img id="att-img" alt="Attached preview">
          <span class="muted" id="att-name" style="flex:1">Image attached</span>
          <button class="btn sm danger" onclick="clearAttachment()">Remove</button>
        </div>
        <div class="composer">
          <input type="file" id="img-picker" accept="image/png,image/jpeg,image/webp" style="display:none" onchange="onImagePicked(event)">
          <button class="btn sm" onclick="document.getElementById('img-picker').click()" title="Attach image for multimodal vision"><span id="ic-img"></span></button>
          <textarea id="chat-input" rows="2" placeholder="Ask anything, attach an image, or say 'Remember that I prefer concise replies'..."></textarea>
          <button class="btn primary" onclick="sendChat()"><span id="ic-send"></span><span>Send</span></button>
        </div>
      </section>

      <!-- MEMORY HUB -->
      <section id="view-memory" class="view">
        <div class="page-head">
          <div>
            <h1>Memory System</h1>
            <p>Unified <strong>Honcho</strong> dialectic profile + <strong>MemPalace</strong> spatial memory + zero-latency <strong>Instant Answers</strong>.</p>
          </div>
          <button class="btn" onclick="loadMemoryHub()">Refresh Memory</button>
        </div>
        <div class="subtabs">
          <button class="subtab active" onclick="showMemTab('honcho', this)">About You (Honcho)</button>
          <button class="subtab" onclick="showMemTab('palace', this)">Memory Palace</button>
          <button class="subtab" onclick="showMemTab('notes', this)">Notes &amp; Diary</button>
          <button class="subtab" onclick="showMemTab('engrams', this)">Instant Answers</button>
        </div>

        <div id="mem-honcho" class="subpanel active">
          <div class="grid-2">
            <div class="card">
              <h3>Your Profile &amp; Preferences</h3>
              <label>Your Name</label>
              <input class="inp" id="h-name" placeholder="What should Aristotele call you?">
              <label>Assistant Name</label>
              <input class="inp" id="h-aname" placeholder="Aristotele">
              <label>How Aristotele Should Talk</label>
              <select class="inp" id="h-style">
                <option value="warm, clear & helpful">Warm, clear &amp; helpful</option>
                <option value="short & direct">Short &amp; direct</option>
                <option value="friendly step-by-step coach">Friendly step-by-step coach</option>
                <option value="deep technical collaborator">Deep technical collaborator</option>
              </select>
              <div class="row" style="justify-content:space-between;margin-top:14px">
                <div>
                  <strong>Auto-Learn as We Chat</strong>
                  <div class="muted">Notice your name, goals &amp; "remember..." cues across on-device &amp; cloud models</div>
                </div>
                <label class="switch"><input type="checkbox" id="h-autolearn"><span class="slider"></span></label>
              </div>
              <label>Honcho Summary (Injected Into Hybrid Context)</label>
              <textarea class="inp" id="h-summary" rows="3"></textarea>
              <div class="row" style="margin-top:12px"><button class="btn primary" onclick="saveHonchoProfile()">Save Profile</button></div>
            </div>

            <div class="card">
              <h3>What Honcho Knows <span class="pill" id="h-card-cnt">0 cards</span></h3>
              <div class="row" style="margin-bottom:10px">
                <select class="inp" id="hc-cat" style="width:140px">
                  <option value="preference">Preference</option>
                  <option value="goal">Goal</option>
                  <option value="fact">Fact</option>
                  <option value="style">Style</option>
                </select>
                <input class="inp" id="hc-text" style="flex:1" placeholder="e.g. Prefers plain explanations">
                <button class="btn primary sm" onclick="addHonchoCard()">Add</button>
              </div>
              <div id="honcho-cards" style="display:flex;flex-direction:column;gap:8px"></div>
            </div>
          </div>
        </div>

        <div id="mem-palace" class="subpanel">
          <div class="card" style="margin-bottom:14px">
            <div class="row" style="justify-content:space-between;margin-bottom:10px">
              <div class="row" id="palace-wings"></div>
              <div class="row">
                <input class="inp" id="p-new-wing" style="width:140px" placeholder="New wing...">
                <button class="btn sm" onclick="addPalaceWing()">+ Wing</button>
              </div>
            </div>
            <div class="row">
              <input class="inp" id="p-search" style="flex:1" placeholder="Search memories across wings & rooms..." oninput="searchPalace()">
              <button class="btn primary sm" onclick="searchPalace()">Search</button>
            </div>
          </div>
          <div class="grid-2" style="margin-bottom:16px">
            <div class="card">
              <h3>Save a Memory Drawer</h3>
              <div class="grid" style="grid-template-columns:1fr 1fr">
                <div><label>Wing</label><select class="inp" id="p-wing"></select></div>
                <div><label>Room</label><input class="inp" id="p-room" placeholder="e.g. projects, notes"></div>
              </div>
              <label>Title</label><input class="inp" id="p-title" placeholder="Short title">
              <label>Memory Note</label><textarea class="inp" id="p-content" rows="3" placeholder="Anything you want to keep in this room..."></textarea>
              <div class="grid" style="grid-template-columns:2fr 1fr">
                <div><label>Tags</label><input class="inp" id="p-tags" placeholder="hybrid, recipe"></div>
                <div><label>Importance (1-5)</label><input class="inp" id="p-imp" type="number" min="1" max="5" value="4"></div>
              </div>
              <div class="row" style="margin-top:12px"><button class="btn primary" onclick="addPalaceDrawer()">Save Drawer</button></div>
            </div>
            <div class="card">
              <h3>Knowledge Graph Timeline <span class="pill" id="kg-cnt">0</span></h3>
              <p class="muted" style="margin-top:0">Track facts over time and mark old facts outdated cleanly.</p>
              <div class="grid" style="grid-template-columns:1fr 1fr 1fr;gap:8px">
                <input class="inp" id="kg-s" placeholder="Subject">
                <input class="inp" id="kg-p" placeholder="Relation">
                <input class="inp" id="kg-o" placeholder="Object">
              </div>
              <div class="row" style="margin:8px 0 12px"><button class="btn primary sm" onclick="addKgTriple()">Add Fact</button></div>
              <div id="kg-list" style="display:flex;flex-direction:column;gap:8px;max-height:240px;overflow-y:auto"></div>
            </div>
          </div>
          <div class="card" style="margin-bottom:16px">
            <h3>Memory Drawers <span class="pill" id="p-drawer-cnt">0</span></h3>
            <div id="palace-drawers" class="grid"></div>
          </div>
          <div class="card">
            <h3>Cross-Wing Tunnels</h3>
            <div class="row" style="margin-bottom:10px">
              <input class="inp" id="tun-fw" style="width:110px" placeholder="from wing">
              <input class="inp" id="tun-fr" style="width:110px" placeholder="from room">
              <span class="muted">-&gt;</span>
              <input class="inp" id="tun-tw" style="width:110px" placeholder="to wing">
              <input class="inp" id="tun-tr" style="width:110px" placeholder="to room">
              <input class="inp" id="tun-lbl" style="flex:1" placeholder="Label">
              <button class="btn sm" onclick="addPalaceTunnel()">Link Rooms</button>
            </div>
            <div id="palace-tunnels" class="row"></div>
          </div>
        </div>

        <div id="mem-notes" class="subpanel">
          <div class="grid-2">
            <div class="card">
              <h3>Markdown Memory Files</h3>
              <div class="row" style="margin-bottom:8px">
                <button class="btn sm" onclick="selectDoc('MEMORY.md')">MEMORY.md</button>
                <button class="btn sm" onclick="selectDoc('USER.md')">USER.md</button>
                <button class="btn sm" onclick="selectDoc('SOUL.md')">SOUL.md</button>
              </div>
              <textarea class="inp mono" id="mem-editor" rows="13"></textarea>
              <div class="row" style="margin-top:10px"><button class="btn primary" onclick="saveMemoryDoc()">Save Document</button></div>
            </div>
            <div class="card">
              <h3>Agent Diary</h3>
              <div class="row" style="margin-bottom:10px">
                <input class="inp" id="diary-topic" style="width:130px" placeholder="Topic">
                <input class="inp" id="diary-entry" style="flex:1" placeholder="Write a diary observation...">
                <button class="btn primary sm" onclick="addDiaryEntry()">Record</button>
              </div>
              <div id="diary-list" style="display:flex;flex-direction:column;gap:8px;max-height:310px;overflow-y:auto"></div>
            </div>
          </div>
        </div>

        <div id="mem-engrams" class="subpanel">
          <div class="card">
            <h3>Pinned Instant Answers (O(1) Cache)</h3>
            <p class="muted">Zero-latency recalls served before calling on-device or cloud models. Unpin anytime below.</p>
            <div id="engram-list" class="grid"></div>
          </div>
        </div>
      </section>

      <!-- AI MODELS (FIREBASE HYBRID + 23 PRESETS) -->
      <section id="view-models" class="view">
        <div class="page-head">
          <div>
            <h1>Hybrid AI &amp; Model Routing</h1>
            <p>Combine <strong>Firebase AI Logic Hybrid Inference</strong> (On-Device Gemini Nano + Cloud Gemini) with local Ollama, LM Studio, or 23+ presets.</p>
          </div>
          <div class="row">
            <button class="btn primary" onclick="autoDetectProviders()">Auto-Detect Local AI</button>
            <button class="btn" onclick="loadProviders()">Refresh</button>
          </div>
        </div>

        <div class="card hero" style="margin-bottom:18px">
          <h3>
            <span>Firebase AI Logic — Hybrid Inference Router (#BuildHybridAI 2026)</span>
            <span class="pill good" id="fb-badge">Ready</span>
          </h3>
          <p class="muted" style="margin-top:0">Uses <code>firebase/ai</code> v13.4.0 <code>InferenceMode.PREFER_ON_DEVICE</code> (Chrome Gemini Nano) with automatic cloud Gemini fallback, multimodal vision, and App Check protection.</p>
          <div class="row" style="justify-content:space-between;margin:10px 0">
            <div>
              <strong>Enable Firebase Hybrid Routing</strong>
              <div class="muted">Prioritizes Firebase AI Logic hybrid inference inside Chat</div>
            </div>
            <label class="switch"><input type="checkbox" id="fb-enabled"><span class="slider"></span></label>
          </div>
          <div class="grid">
            <div><label>Firebase API Key</label><input class="inp" type="password" id="fb-apikey" placeholder="AIzaSy..."></div>
            <div><label>Project ID</label><input class="inp" id="fb-project" placeholder="my-hybrid-ai-app"></div>
            <div><label>App ID</label><input class="inp" id="fb-appid" placeholder="1:123456:web:abcdef"></div>
            <div><label>Auth Domain (optional)</label><input class="inp" id="fb-authdom" placeholder="my-app.firebaseapp.com"></div>
            <div><label>Backend Provider</label>
              <select class="inp" id="fb-backend">
                <option value="google_ai">GoogleAIBackend (Gemini Developer API)</option>
                <option value="agent_platform">AgentPlatformBackend (Vertex AI Gemini API)</option>
              </select>
            </div>
            <div><label>Inference Mode</label>
              <select class="inp" id="fb-mode">
                <option value="prefer_on_device">PREFER_ON_DEVICE (Nano -> Cloud Fallback)</option>
                <option value="only_on_device">ONLY_ON_DEVICE (Strictly Local Nano)</option>
                <option value="prefer_in_cloud">PREFER_IN_CLOUD (Cloud -> Nano Offline)</option>
                <option value="only_in_cloud">ONLY_IN_CLOUD (Gemini Cloud Only)</option>
              </select>
            </div>
            <div><label>Cloud Fallback Model</label><input class="inp" id="fb-model" value="gemini-2.5-flash" placeholder="gemini-2.5-flash"></div>
            <div><label>App Check reCAPTCHA Enterprise Site Key (optional)</label><input class="inp" id="fb-appcheck" placeholder="6Le... (or use Debug Mode)"></div>
          </div>
          <div class="row" style="justify-content:space-between;margin-top:12px">
            <label style="margin:0;display:flex;align-items:center;gap:8px;cursor:pointer">
              <input type="checkbox" id="fb-debug" checked style="width:auto"> Enable App Check Debug Token for Localhost
            </label>
            <div class="row">
              <button class="btn sm" onclick="pasteFirebaseJson()">Paste Firebase Config JSON</button>
              <button class="btn sm" onclick="testFirebaseHybrid()">Test Hybrid Route</button>
              <button class="btn primary sm" onclick="saveFirebaseConfig()">Save &amp; Enable</button>
            </div>
          </div>
          <div id="fb-test-out" class="muted" style="margin-top:8px"></div>
        </div>

        <div class="card" id="autodetect-banner" style="margin-bottom:16px;display:none"></div>
        <div id="models-sections"></div>
      </section>

      <!-- APPS & TOOLS -->
      <section id="view-apps" class="view">
        <div class="page-head">
          <div>
            <h1>Apps, Connectors &amp; Tools</h1>
            <p>Enable companion MCP tools or connect Aristotele into Cursor, Claude Code, and OpenAI apps.</p>
          </div>
          <button class="btn" onclick="loadAppsTab()">Refresh</button>
        </div>
        <div id="connectors-grid" class="grid" style="margin-bottom:18px"></div>
        <div class="card" style="margin-bottom:18px">
          <h3>Add Custom Connector</h3>
          <div class="grid">
            <div><label>ID</label><input class="inp" id="c-id" placeholder="my-tool"></div>
            <div><label>Name</label><input class="inp" id="c-name" placeholder="My Tool"></div>
            <div><label>Type</label>
              <select class="inp" id="c-kind">
                <option value="mcp-stdio">Local MCP App</option>
                <option value="mcp-http">Remote MCP URL</option>
                <option value="openai-provider">OpenAI-Compatible Server</option>
                <option value="cli-tool">Terminal Tool</option>
                <option value="webhook-out">Outgoing Webhook</option>
              </select>
            </div>
            <div><label>Target (command or URL)</label><input class="inp" id="c-target" placeholder="http://127.0.0.1:8088/mcp"></div>
            <div><label>Arguments</label><input class="inp" id="c-args" placeholder="--mcp"></div>
            <div><label>Safety Level (0-3)</label><input class="inp" id="c-rung" type="number" min="0" max="3" value="2"></div>
          </div>
          <label>Description</label><input class="inp" id="c-notes" placeholder="Optional helpful note">
          <div class="row" style="margin-top:12px"><button class="btn primary" onclick="saveConnector()">Save Connector</button></div>
        </div>

        <div class="grid-2" style="margin-bottom:18px">
          <div class="card"><h3>Use Inside Cursor / OpenAI Apps</h3><pre class="code" id="snip-openai"></pre></div>
          <div class="card"><h3>Use Inside Claude Code</h3><pre class="code" id="snip-anthropic"></pre></div>
        </div>

        <div class="dev-only">
          <div class="page-head" style="margin-top:18px"><div><h1>Developer Tools &amp; 8b-is Ecosystem</h1></div></div>
          <div class="grid-2" style="margin-bottom:16px">
            <div class="card">
              <h3>Interactive MCP Tool Runner</h3>
              <label>Tool</label><select class="inp" id="tool-select"></select>
              <label>Arguments JSON</label><textarea class="inp mono" id="tool-args" rows="3">{}</textarea>
              <div class="row" style="margin-top:10px"><button class="btn primary sm" onclick="runTool()">Run Tool</button></div>
              <pre class="code" id="tool-out">Pick a tool and click Run.</pre>
            </div>
            <div class="card">
              <h3>MCP &amp; A2A Snippets</h3>
              <pre class="code" id="snip-mcp"></pre>
              <pre class="code" id="snip-a2a"></pre>
            </div>
          </div>
          <div id="eco-grid" class="grid"></div>
        </div>
      </section>

      <!-- SETTINGS -->
      <section id="view-settings" class="view">
        <div class="page-head">
          <div>
            <h1>Settings &amp; Appearance</h1>
            <p>Choose your favorite theme, adjust permissions cleanly, and manage local data.</p>
          </div>
          <button class="btn primary" onclick="saveSettings()">Save Settings</button>
        </div>

        <div class="card" style="margin-bottom:16px">
          <h3>Appearance — 6 Curated Themes</h3>
          <div class="grid" id="theme-gallery"></div>
        </div>

        <div class="card" style="margin-bottom:16px">
          <h3>Safety &amp; Permissions</h3>
          <p class="muted">Control how much system access Aristotele is allowed.</p>
          <div class="safety-grid" id="safety-cards"></div>
          <div class="grid" style="margin-top:14px">
            <div><label>Active AI Provider</label><input class="inp" id="set-prov" placeholder="kolibry"></div>
            <div><label>Default Model</label><input class="inp" id="set-model" placeholder="kolibry-pack5"></div>
            <div><label>Backup Providers (comma separated)</label><input class="inp" id="set-fbs"></div>
          </div>
        </div>

        <div class="card">
          <div class="row" style="justify-content:space-between">
            <div>
              <h3>Developer Mode &amp; Sovereign Audit</h3>
              <div class="muted">Expose witness seals, command safety allow/deny lists, and interactive MCP tools.</div>
            </div>
            <label class="switch"><input type="checkbox" id="set-devmode" onchange="onDevSwitch(this.checked)"><span class="slider"></span></label>
          </div>
          <div class="dev-only" style="margin-top:12px">
            <div class="grid">
              <div><label>Blocked Programs</label><input class="inp" id="set-deny"></div>
              <div><label>Allowed Programs</label><input class="inp" id="set-allow"></div>
            </div>
            <pre class="code" id="audit-out" style="margin-top:12px">Loading audit state...</pre>
          </div>
        </div>
      </section>
    </div>
  </div>
</div>

<div id="toast" class="toast"></div>

<script>
const ICONS = {
  chat: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>',
  brain: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5a3 3 0 1 0-5.997.125 4 4 0 0 0-2.526 5.77 4 4 0 0 0 .556 6.588A4 4 0 1 0 12 18Z"/><path d="M12 5a3 3 0 1 1 5.997.125 4 4 0 0 1 2.526 5.77 4 4 0 0 1-.556 6.588A4 4 0 1 1 12 18Z"/></svg>',
  sparkles: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l1.9 5.8L20 11l-6.1 2.2L12 19l-1.9-5.8L4 11l6.1-2.2z"/></svg>',
  plug: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22v-5"/><path d="M9 8V2"/><path d="M15 8V2"/><path d="M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z"/></svg>',
  sliders: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><line x1="4" x2="4" y1="21" y2="14"/><line x1="4" x2="4" y1="10" y2="3"/><line x1="12" x2="12" y1="21" y2="12"/><line x1="12" x2="12" y1="8" y2="3"/><line x1="20" x2="20" y1="21" y2="16"/><line x1="20" x2="20" y1="12" y2="3"/></svg>',
  plus: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>',
  search: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>',
  image: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.1-3.1a2 2 0 0 0-2.8 0L6 21"/></svg>',
  send: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m22 2-7 20-4-9-9-4Z"/><path d="M22 2 11 13"/></svg>',
  shield: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10"/></svg>',
  cloud: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/></svg>',
  zap: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>'
};

const THEMES = [
  { id:'midnight-honey', name:'Midnight Honey', desc:'Warm obsidian & gold', colors:['#0b0e14','#161d2c','#f3c247'] },
  { id:'daylight-paper', name:'Daylight Paper', desc:'Clean warm editorial light', colors:['#f7f5f0','#ffffff','#b86e00'] },
  { id:'nordic-frost',   name:'Nordic Frost',   desc:'Deep slate & glacier cyan', colors:['#0a111a','#142233','#38bdf8'] },
  { id:'matcha-sage',    name:'Matcha Sage',    desc:'Botanical daylight calm', colors:['#f2f6f1','#ffffff','#2d6a4f'] },
  { id:'sunset-ember',   name:'Sunset Ember',   desc:'Twilight plum & amber', colors:['#130d18','#24182d','#fb923c'] },
  { id:'high-contrast',  name:'High Contrast',  desc:'Crisp AAA accessibility', colors:['#000000','#121212','#ffd400'] }
];

const SAFETY_LEVELS = [
  { rung:0, title:'Chat Only', desc:'Answers & memory only — cannot read files or access web.' },
  { rung:1, title:'Read Files', desc:'Can inspect your folder notes and project files safely.' },
  { rung:2, title:'Run Tools', desc:'Can launch approved local connectors & tools.' },
  { rung:3, title:'Full AI + Web', desc:'Required for cloud AI models & hybrid cloud fallback.' }
];

let S = {
  standalone: false,
  settings: { primary_provider:'kolibry', default_model:'kolibry-pack5', default_rung:1, theme:'midnight-honey' },
  sessions: [],
  activeSession: null,
  honcho: null,
  palace: null,
  engrams: [],
  firebase: { enabled:false, api_key:'', auth_domain:'', project_id:'', app_id:'', backend:'google_ai', inference_mode:'prefer_on_device', cloud_model:'gemini-2.5-flash', app_check_site_key:'', app_check_debug:true },
  hybridStats: { on_device_turns:0, cloud_turns:0, engram_turns:0, local_turns:0, privacy_pct:100 },
  quickRoute: localStorage.getItem('aristotele_quick_route') || 'prefer_on_device',
  nanoReady: false,
  nanoStatusText: 'Offline Mode',
  attachment: null,
  activeWing: 'all',
  currentDoc: 'MEMORY.md',
  devMode: false
};

let FB_MOD = null;
let FB_APP = null;
let FB_AI = null;

function mountIcons() {
  document.getElementById('ic-plus').innerHTML = ICONS.plus;
  document.getElementById('ic-search').innerHTML = ICONS.search;
  document.getElementById('ic-img').innerHTML = ICONS.image;
  document.getElementById('ic-send').innerHTML = ICONS.send;
  document.querySelectorAll('[data-ic]').forEach(el => {
    const k = el.getAttribute('data-ic');
    if (ICONS[k]) el.insertAdjacentHTML('afterbegin', ICONS[k]);
  });
}

// --- STANDALONE STORAGE FALLBACK (WHEN HOSTED WITHOUT LOCAL DAEMON) ---
function lsLoad(k, fallback) {
  try { const v = localStorage.getItem('ar_st_' + k); return v ? JSON.parse(v) : fallback; } catch { return fallback; }
}
function lsSave(k, v) {
  try { localStorage.setItem('ar_st_' + k, JSON.stringify(v)); } catch {}
}

const api = async (path, method='GET', body=null) => {
  if (S.standalone) return standaloneApi(path, method, body);
  try {
    const opt = { method, headers: {'Content-Type':'application/json'} };
    if (body !== null) opt.body = JSON.stringify(body);
    const res = await fetch(path, opt);
    const txt = await res.text();
    let data;
    try { data = JSON.parse(txt); } catch { data = { raw: txt }; }
    if (!res.ok) throw new Error(data.error || ('Request failed (' + res.status + ')'));
    return data;
  } catch (err) {
    if (err.message && err.message.startsWith('Request failed')) throw err;
    throw err;
  }
};

function ensureStandaloneSeed() {
  if (!lsLoad('honcho', null)) lsSave('honcho', { user_name:'', assistant_name:'Aristotele', communication_style:'warm, clear & helpful', auto_learn:true, dialectic_summary:'Hosted Hybrid Studio ready (MemPalace + Honcho in browser storage).', peer_cards:[] });
  if (!lsLoad('palace', null)) lsSave('palace', { wings:['personal','projects','ideas','people','knowledge'], drawers:[{id:'drw-welcome',wing:'personal',room:'welcome',title:'Welcome to Hosted Studio',content:'Running standalone in your browser! Configure Firebase AI Logic under AI Models or enable Chrome Gemini Nano for instant private chat.',tags:['guide'],importance:4}], kg_triples:[], tunnels:[], diary:[], stats:{wings:5,drawers:1,active_facts:0} });
  if (!lsLoad('sessions', null)) lsSave('sessions', []);
  if (!lsLoad('engrams', null)) lsSave('engrams', []);
  if (!lsLoad('firebase', null)) lsSave('firebase', S.firebase);
}

function autoLearnBrowser(msg, honcho, palace) {
  if (!honcho.auto_learn) return null;
  const low = msg.trim().toLowerCase();
  const mName = low.match(/(?:my name is|call me)\s+([a-z0-9_-]{2,24})/);
  if (mName) {
    const nm = mName[1].charAt(0).toUpperCase() + mName[1].slice(1);
    honcho.user_name = nm;
    honcho.peer_cards.unshift({ id:'hc-'+Date.now(), category:'fact', summary:'Name: '+nm, pinned:true });
    lsSave('honcho', honcho);
    return 'Your name (' + nm + ')';
  }
  const mRem = msg.match(/^(?:remember that|remember:|remember|please note)\s+(.{4,200})/i);
  if (mRem && !low.startsWith('what do you remember')) {
    const fact = mRem[1].trim();
    honcho.peer_cards.unshift({ id:'hc-'+Date.now(), category:'fact', summary:fact, pinned:false });
    palace.drawers.push({ id:'drw-'+Date.now(), wing:'personal', room:'notes', title:fact.slice(0,48), content:fact, tags:['remembered'], importance:4 });
    lsSave('honcho', honcho);
    lsSave('palace', palace);
    return fact;
  }
  return null;
}

function standaloneApi(path, method, body) {
  ensureStandaloneSeed();
  let sessions = lsLoad('sessions', []);
  let honcho = lsLoad('honcho', {});
  let palace = lsLoad('palace', {});
  let engrams = lsLoad('engrams', []);
  let fb = lsLoad('firebase', S.firebase);
  let stats = lsLoad('stats', S.hybridStats);

  if (path === '/v1/settings') {
    if (method === 'POST') {
      Object.assign(S.settings, body || {});
      lsSave('settings', S.settings);
    } else {
      S.settings = lsLoad('settings', S.settings);
    }
    return { ...S.settings, firebase: fb, hybrid_stats: stats, honcho_user_name: honcho.user_name, palace_stats:{wings:palace.wings.length,drawers:palace.drawers.length,active_facts:(palace.kg_triples||[]).filter(k=>k.active!==false).length} };
  }
  if (path === '/v1/firebase') {
    if (method === 'POST') { fb = { ...fb, ...(body||{}) }; lsSave('firebase', fb); return { ok:true, firebase:fb }; }
    return fb;
  }
  if (path === '/v1/sessions') {
    if (method === 'POST') {
      const s = { id:'chat-'+Date.now(), title:(body&&body.title)||'New chat', pinned:false, updated_at:Date.now(), messages:[] };
      sessions.unshift(s);
      lsSave('sessions', sessions);
      return { ok:true, session:s, sessions };
    }
    return { sessions };
  }
  if (path === '/v1/sessions/get') {
    const s = sessions.find(x => x.id === body.id) || sessions[0];
    if (!s) throw new Error('Session not found');
    return { session: s };
  }
  if (path === '/v1/sessions/rename') {
    const s = sessions.find(x => x.id === body.id);
    if (s) { s.title = body.title; lsSave('sessions', sessions); }
    return { ok:true, session:s, sessions };
  }
  if (path === '/v1/sessions/pin') {
    const s = sessions.find(x => x.id === body.id);
    if (s) { s.pinned = !!body.pinned; sessions.sort((a,b)=>Number(!!b.pinned)-Number(!!a.pinned)); lsSave('sessions', sessions); }
    return { ok:true, session:s, sessions };
  }
  if (path === '/v1/sessions/delete') {
    sessions = sessions.filter(x => x.id !== body.id);
    lsSave('sessions', sessions);
    return { ok:true, sessions };
  }
  if (path === '/v1/memory/context') {
    const q = ((body&&body.query)||'').trim().toLowerCase();
    const hit = engrams.find(e => e.prompt.toLowerCase() === q);
    const sys = `You are ${honcho.assistant_name||'Aristotele'} (${honcho.communication_style||'warm & helpful'}).` +
      (honcho.user_name ? ` User's name is ${honcho.user_name}.` : '') +
      (honcho.peer_cards.length ? ' Key facts: ' + honcho.peer_cards.slice(0,5).map(c=>c.summary).join('; ') : '');
    const s = sessions.find(x => x.id === (body&&body.session_id));
    return { engram_hit: hit||null, system_prompt:sys, history:(s?s.messages.slice(-12):[]), firebase:fb, hybrid_stats:stats };
  }
  if (path === '/v1/sessions/record' || path === '/v1/sessions/chat') {
    let s = sessions.find(x => x.id === (body&&body.session_id));
    if (!s) { s = { id:'chat-'+Date.now(), title:'New chat', pinned:false, updated_at:Date.now(), messages:[] }; sessions.unshift(s); }
    const prompt = (body&&body.message)||'';
    if (s.messages.length === 0 && s.title === 'New chat') s.title = prompt.slice(0,44);
    const saved = autoLearnBrowser(prompt, honcho, palace);
    const reply = path === '/v1/sessions/record' ? body.reply :
      (saved ? `Got it! I saved that to Honcho & MemPalace: **${saved}**` :
      `Running in **Browser Standalone Studio**. Enable **Firebase AI Logic** under **AI Models** (or open in Chrome with Gemini Nano) for full hybrid on-device + cloud inference.`);
    const src = (body&&body.inference_source) || 'local';
    if (src.includes('cloud')) stats.cloud_turns++; else if (src.includes('engram')) stats.engram_turns++; else stats.on_device_turns++;
    const tot = stats.on_device_turns + stats.cloud_turns + stats.engram_turns + stats.local_turns;
    stats.privacy_pct = tot ? Math.round(((stats.on_device_turns + stats.engram_turns + stats.local_turns)*100)/tot) : 100;
    lsSave('stats', stats);
    s.messages.push({ id:'u-'+Date.now(), role:'user', content:prompt });
    const aMsg = { id:'a-'+Date.now(), role:'assistant', content:reply, provider:src, model:(body&&body.model)||'studio', latency_us:(body&&body.latency_us)||500, memory_saved:saved };
    s.messages.push(aMsg);
    lsSave('sessions', sessions);
    return { ok:true, session:s, sessions, message:aMsg, reply, memory_saved:saved, honcho, settings:{ ...S.settings, firebase:fb, hybrid_stats:stats } };
  }
  if (path === '/v1/honcho') {
    if (method === 'POST') { Object.assign(honcho, body||{}); lsSave('honcho', honcho); }
    return honcho;
  }
  if (path === '/v1/honcho/card') {
    honcho.peer_cards.unshift({ id:'hc-'+Date.now(), category:body.category||'fact', summary:body.summary, pinned:!!body.pinned });
    lsSave('honcho', honcho); return { honcho };
  }
  if (path === '/v1/honcho/card/delete') {
    honcho.peer_cards = honcho.peer_cards.filter(c => c.id !== body.id); lsSave('honcho', honcho); return honcho;
  }
  if (path === '/v1/honcho/card/pin') {
    const c = honcho.peer_cards.find(c => c.id === body.id); if (c) c.pinned = !!body.pinned; lsSave('honcho', honcho); return honcho;
  }
  if (path === '/v1/palace') return palace;
  if (path === '/v1/palace/wing') { if (!palace.wings.includes(body.wing)) palace.wings.push(body.wing); lsSave('palace', palace); return palace; }
  if (path === '/v1/palace/drawer') { palace.drawers.push({ id:'drw-'+Date.now(), wing:body.wing||'personal', room:body.room||'general', title:body.title||'Note', content:body.content, tags:body.tags||[], importance:body.importance||4 }); lsSave('palace', palace); return { palace }; }
  if (path === '/v1/palace/drawer/delete') { palace.drawers = palace.drawers.filter(d=>d.id!==body.id); lsSave('palace', palace); return palace; }
  if (path === '/v1/palace/search') {
    const q = ((body&&body.query)||'').toLowerCase();
    return { drawers: palace.drawers.filter(d=>!q || (d.title+d.content+d.room).toLowerCase().includes(q)), kg_triples: palace.kg_triples||[] };
  }
  if (path === '/v1/palace/kg') { (palace.kg_triples=palace.kg_triples||[]).push({ id:'kg-'+Date.now(), ...body, active:true }); lsSave('palace', palace); return { palace }; }
  if (path === '/v1/palace/kg/invalidate') { const k=(palace.kg_triples||[]).find(x=>x.id===body.id); if (k) k.active=false; lsSave('palace', palace); return palace; }
  if (path === '/v1/palace/tunnel') { (palace.tunnels=palace.tunnels||[]).push({ id:'t-'+Date.now(), ...body }); lsSave('palace', palace); return { palace }; }
  if (path === '/v1/palace/diary') { (palace.diary=palace.diary||[]).push({ ts:Date.now(), ...body }); lsSave('palace', palace); return { palace }; }
  if (path === '/v1/engram') {
    if (method === 'POST') { engrams.push({ slot:engrams.length, hits:0, prompt:body.prompt, response:body.response, skill:body.skill||'pinned' }); lsSave('engrams', engrams); return { ok:true }; }
    return { count: engrams.length, entries: engrams };
  }
  if (path === '/v1/engram/delete') {
    engrams = engrams.filter(e => e.slot !== body.slot); lsSave('engrams', engrams); return { ok:true, entries:engrams };
  }
  if (path === '/v1/providers') return { providers:[{id:'kolibry',name:'Browser Standalone / Gemini Nano',dialect:'on-device',base_url:'local://',default_model:'gemini-nano',requires_network:false,available:S.nanoReady,detail:'Configure Firebase Hybrid above or launch `aristotele app` for all 23 native providers'}] };
  if (path === '/v1/connectors') return { connectors:[] };
  return {};
}

const esc = s => String(s||'').replace(/[&<>"]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const toast = m => {
  const el = document.getElementById('toast');
  el.textContent = m;
  el.style.display = 'block';
  clearTimeout(window.__t);
  window.__t = setTimeout(() => el.style.display='none', 3200);
};

function renderMd(raw) {
  let src = String(raw || '').replace(/\r\n/g, '\n');
  const codeBlocks = [];
  src = src.replace(/```([\w-]*)\n([\s\S]*?)```/g, (_, lang, code) => {
    const idx = codeBlocks.length;
    codeBlocks.push('<pre><code>' + esc(code.trimEnd()) + '</code></pre>');
    return '\x00CB' + idx + '\x00';
  });
  const lines = src.split('\n');
  let html = '', inUl = false;
  for (let line of lines) {
    const trimmed = line.trim();
    if (trimmed.startsWith('\x00CB')) {
      if (inUl) { html += '</ul>'; inUl = false; }
      const idx = parseInt(trimmed.replace(/\x00CB|\x00/g, ''), 10);
      html += (codeBlocks[idx] || '');
      continue;
    }
    if (/^[-*•]\s+/.test(trimmed) || /^\d+\.\s+/.test(trimmed)) {
      if (!inUl) { html += '<ul>'; inUl = true; }
      html += '<li>' + inlineMd(trimmed.replace(/^([-*•]|\d+\.)\s+/, '')) + '</li>';
      continue;
    }
    if (inUl) { html += '</ul>'; inUl = false; }
    if (!trimmed) continue;
    if (trimmed.startsWith('> ')) html += '<blockquote>' + inlineMd(trimmed.slice(2)) + '</blockquote>';
    else if (/^#{1,3}\s+/.test(trimmed)) html += '<p><strong>' + inlineMd(trimmed.replace(/^#{1,3}\s+/, '')) + '</strong></p>';
    else html += '<p>' + inlineMd(trimmed) + '</p>';
  }
  if (inUl) html += '</ul>';
  return html || '<p></p>';
}
function inlineMd(s) {
  return esc(s)
    .replace(/`([^`]+)`/g, '<code>$1</code>')
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/\*([^*]+)\*/g, '<em>$1</em>');
}

// --- FIREBASE AI LOGIC v13.4.0 HYBRID ENGINE ---
async function detectOnDeviceCapability() {
  const pill = document.getElementById('nano-status-pill');
  try {
    if (window.LanguageModel && typeof window.LanguageModel.availability === 'function') {
      const avail = await window.LanguageModel.availability();
      S.nanoReady = (avail === 'readily' || avail === 'available' || avail === 'downloadable');
      S.nanoStatusText = 'Chrome Gemini Nano: ' + avail;
    } else if (window.ai && window.ai.languageModel && typeof window.ai.languageModel.capabilities === 'function') {
      const cap = await window.ai.languageModel.capabilities();
      S.nanoReady = cap && cap.available !== 'no';
      S.nanoStatusText = 'Gemini Nano: ' + (cap ? cap.available : 'unavailable');
    } else {
      S.nanoReady = false;
      S.nanoStatusText = S.firebase.enabled ? 'Cloud Gemini Fallback Ready' : 'Offline Mode';
    }
  } catch {
    S.nanoReady = false;
    S.nanoStatusText = 'Cloud / Offline Ready';
  }
  pill.innerHTML = (S.nanoReady ? ICONS.shield : ICONS.cloud) + '<span>' + esc(S.nanoStatusText) + '</span>';
  pill.className = 'pill ' + (S.nanoReady ? 'good' : 'info');
}

async function ensureFirebaseClient() {
  const fb = S.firebase || {};
  if (!fb.api_key || !fb.project_id || !fb.app_id) {
    throw new Error('Firebase API Key, Project ID, and App ID are required under AI Models -> Firebase AI Logic');
  }
  if (!FB_MOD) {
    const [appMod, aiMod, acMod] = await Promise.all([
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-app.js'),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-ai.js'),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-app-check.js').catch(() => null)
    ]);
    FB_MOD = { ...appMod, ...aiMod, ...(acMod || {}) };
  }
  const keyHash = fb.api_key + '|' + fb.project_id + '|' + fb.backend + '|' + fb.app_check_site_key;
  if (!FB_APP || FB_APP.__keyHash !== keyHash) {
    if (fb.app_check_debug) self.FIREBASE_APPCHECK_DEBUG_TOKEN = true;
    const appName = 'aristotele-hybrid-' + Date.now();
    FB_APP = FB_MOD.initializeApp({
      apiKey: fb.api_key,
      authDomain: fb.auth_domain || (fb.project_id + '.firebaseapp.com'),
      projectId: fb.project_id,
      appId: fb.app_id
    }, appName);
    FB_APP.__keyHash = keyHash;
    if (fb.app_check_site_key && FB_MOD.initializeAppCheck && FB_MOD.ReCaptchaEnterpriseProvider) {
      try {
        FB_MOD.initializeAppCheck(FB_APP, {
          provider: new FB_MOD.ReCaptchaEnterpriseProvider(fb.app_check_site_key),
          isTokenAutoRefreshEnabled: true
        });
      } catch (e) { console.warn('AppCheck init skipped:', e); }
    }
    const backend = fb.backend === 'agent_platform'
      ? new FB_MOD.AgentPlatformBackend()
      : new FB_MOD.GoogleAIBackend();
    FB_AI = FB_MOD.getAI(FB_APP, { backend });
  }
  return { FB_MOD, FB_AI };
}

function mapInferenceMode(mod, modeStr) {
  const M = mod.InferenceMode || {};
  switch (modeStr) {
    case 'only_on_device': return M.ONLY_ON_DEVICE || 'only_on_device';
    case 'prefer_in_cloud': return M.PREFER_IN_CLOUD || 'prefer_in_cloud';
    case 'only_in_cloud': return M.ONLY_IN_CLOUD || 'only_in_cloud';
    default: return M.PREFER_ON_DEVICE || 'prefer_on_device';
  }
}

async function runFirebaseHybridChat(prompt, ctx, routeMode, attachment, onChunk) {
  const t0 = performance.now();
  const fb = S.firebase || {};
  const cloudModel = fb.cloud_model || 'gemini-2.5-flash';

  // If Firebase config is missing AND Chrome Gemini Nano native API is present on-device, run directly!
  if ((!fb.api_key || !fb.project_id) && routeMode !== 'only_in_cloud' && window.LanguageModel) {
    const sess = await window.LanguageModel.create({ systemPrompt: ctx.system_prompt || '' });
    const stream = sess.promptStreaming(prompt);
    let full = '';
    for await (const chunk of stream) {
      full = (typeof chunk === 'string' && chunk.startsWith(full)) ? chunk : (full + chunk);
      onChunk(full);
    }
    return {
      reply: full,
      inference_source: 'chrome:on_device',
      model: 'gemini-nano-chrome',
      latency_us: Math.round((performance.now() - t0) * 1000)
    };
  }

  const { FB_MOD: mod, FB_AI: ai } = await ensureFirebaseClient();
  const model = mod.getGenerativeModel(ai, {
    mode: mapInferenceMode(mod, routeMode),
    inCloudParams: { model: cloudModel },
    systemInstruction: ctx.system_prompt || undefined
  });

  const parts = [];
  const hist = (ctx.history || []).slice(-6);
  let promptWithHist = prompt;
  if (hist.length) {
    const histBlock = hist.map(h => (h.role === 'assistant' ? 'Assistant: ' : 'User: ') + h.content).join('\n');
    promptWithHist = '[Recent Chat]\n' + histBlock + '\n\nUser: ' + prompt;
  }
  parts.push(promptWithHist);
  if (attachment && attachment.base64) {
    parts.push({ inlineData: { data: attachment.base64, mimeType: attachment.mimeType } });
  }

  const result = await model.generateContentStream(parts.length === 1 ? parts[0] : parts);
  let full = '';
  for await (const chunk of result.stream) {
    const txt = chunk.text();
    if (txt) { full += txt; onChunk(full); }
  }
  const finalResp = await result.response;
  const text = full || (finalResp && finalResp.text ? finalResp.text() : '');
  const srcRaw = (finalResp && finalResp.inferenceSource) ? String(finalResp.inferenceSource) : 'IN_CLOUD';
  const normSrc = srcRaw.toUpperCase().includes('ON_DEVICE') ? 'on_device' : 'in_cloud';
  return {
    reply: text,
    inference_source: normSrc,
    model: normSrc === 'on_device' ? 'gemini-nano' : cloudModel,
    latency_us: Math.round((performance.now() - t0) * 1000)
  };
}

function setQuickRoute(mode) {
  S.quickRoute = mode;
  localStorage.setItem('aristotele_quick_route', mode);
  document.querySelectorAll('#route-seg button').forEach(b => b.classList.remove('active'));
  const btn = document.getElementById('rm-' + mode);
  if (btn) btn.classList.add('active');
  renderHeaderState();
}

function onImagePicked(ev) {
  const file = ev.target.files && ev.target.files[0];
  if (!file) return;
  const reader = new FileReader();
  reader.onload = () => {
    const dataUrl = String(reader.result || '');
    const comma = dataUrl.indexOf(',');
    if (comma > 0) {
      S.attachment = { name: file.name, mimeType: file.type || 'image/png', dataUrl, base64: dataUrl.slice(comma + 1) };
      document.getElementById('att-img').src = dataUrl;
      document.getElementById('att-name').textContent = file.name + ' (' + Math.round(file.size/1024) + ' KB)';
      document.getElementById('att-strip').classList.add('show');
    }
  };
  reader.readAsDataURL(file);
  ev.target.value = '';
}
function clearAttachment() {
  S.attachment = null;
  document.getElementById('att-strip').classList.remove('show');
}

function applyTheme(id, persist=true) {
  const found = THEMES.find(t => t.id === id) ? id : 'midnight-honey';
  document.documentElement.setAttribute('data-theme', found);
  localStorage.setItem('aristotele_theme', found);
  document.getElementById('top-theme-dots').innerHTML = THEMES.map(t =>
    `<button class="dot ${t.id===found?'active':''}" style="background:${t.colors[2]}" title="${esc(t.name)}" onclick="applyTheme('${t.id}')"></button>`
  ).join('');
  renderThemeGallery(found);
  if (persist) api('/v1/settings', 'POST', { theme: found }).catch(() => {});
}
function renderThemeGallery(activeId) {
  const el = document.getElementById('theme-gallery');
  if (!el) return;
  el.innerHTML = THEMES.map(t => `
    <button class="theme-card ${t.id===activeId?'active':''}" onclick="applyTheme('${t.id}')">
      <div class="theme-preview" style="background:${t.colors[0]};border-color:${t.colors[2]}">
        <span class="swatch" style="background:${t.colors[0]};border:1px solid #888"></span>
        <span class="swatch" style="background:${t.colors[1]};border:1px solid #888"></span>
        <span class="swatch" style="background:${t.colors[2]}"></span>
      </div>
      <strong>${esc(t.name)}</strong>
      <div class="muted">${esc(t.desc)}</div>
    </button>
  `).join('');
}

function toggleDevMode() { setDevMode(!S.devMode, true); }
function onDevSwitch(v) { setDevMode(!!v, true); }
function setDevMode(on, persist=false) {
  S.devMode = !!on;
  document.body.classList.toggle('dev-on', S.devMode);
  document.getElementById('dev-toggle-btn').textContent = 'Dev Mode: ' + (S.devMode ? 'On' : 'Off');
  const sw = document.getElementById('set-devmode');
  if (sw) sw.checked = S.devMode;
  if (persist) api('/v1/settings', 'POST', { developer_mode: S.devMode }).then(() => { if (S.devMode && !S.standalone) { loadTools(); loadEcosystem(); loadAudit(); } }).catch(() => {});
}
function toggleSidebar() { document.getElementById('sidebar').classList.toggle('open'); }
function showView(id) {
  document.querySelectorAll('.view').forEach(v => v.classList.remove('active'));
  document.querySelectorAll('.nav-btn').forEach(b => b.classList.toggle('active', b.dataset.view === id));
  document.getElementById('view-' + id).classList.add('active');
  document.getElementById('sidebar').classList.remove('open');
  if (id === 'memory') loadMemoryHub();
  if (id === 'models') loadProviders();
  if (id === 'apps') loadAppsTab();
  if (id === 'settings') loadSettingsView();
}
function showMemTab(name, btn) {
  document.querySelectorAll('#view-memory .subtab').forEach(b => b.classList.remove('active'));
  if (btn) btn.classList.add('active');
  document.querySelectorAll('#view-memory .subpanel').forEach(p => p.classList.remove('active'));
  document.getElementById('mem-' + name).classList.add('active');
}

function renderHeaderState() {
  const s = S.settings || {};
  const fb = S.firebase || {};
  const pill = document.getElementById('top-model-pill');
  if (S.quickRoute !== 'local_rust' && (fb.enabled || S.nanoReady)) {
    const label = fb.enabled ? ('Firebase Hybrid · ' + (fb.cloud_model || 'gemini-2.5-flash')) : 'Chrome Gemini Nano';
    pill.innerHTML = ICONS.sparkles + '<span>' + esc(label) + '</span>';
    pill.className = 'pill good';
  } else {
    const prov = s.primary_provider || 'kolibry';
    const model = s.default_model || 'kolibry-pack5';
    if (prov === 'kolibry') {
      pill.innerHTML = ICONS.shield + '<span>' + (S.standalone ? 'Hosted Demo Mode' : 'Offline Mode') + '</span>';
      pill.className = 'pill accent';
    } else {
      pill.innerHTML = ICONS.cloud + '<span>' + esc(prov + ' · ' + model) + '</span>';
      pill.className = 'pill good';
    }
  }
  const hs = S.hybridStats || s.hybrid_stats || { privacy_pct:100 };
  const pp = document.getElementById('top-privacy-pill');
  pp.innerHTML = ICONS.shield + '<span>' + (hs.privacy_pct ?? 100) + '% Private</span>';
  document.getElementById('top-chat-title').textContent = S.activeSession ? S.activeSession.title : 'New chat';
  const pstats = s.palace_stats || {};
  document.getElementById('nav-mem-cnt').textContent = (pstats.drawers || 0) + (pstats.active_facts || 0);
}

// --- SESSIONS & CHAT ---
async function loadSessions() {
  const d = await api('/v1/sessions');
  S.sessions = d.sessions || [];
  document.getElementById('nav-sess-cnt').textContent = S.sessions.length;
  renderSessionList();
  const savedSid = localStorage.getItem('aristotele_sid');
  const pick = S.sessions.find(x => x.id === savedSid) || S.sessions[0];
  if (pick) await selectSession(pick.id);
  else { S.activeSession = null; renderChatMessages(); renderHeaderState(); }
}
function renderSessionList() {
  const q = (document.getElementById('chat-filter').value || '').toLowerCase();
  const list = document.getElementById('chat-list');
  const items = S.sessions.filter(s => !q || (s.title||'').toLowerCase().includes(q));
  if (!items.length) { list.innerHTML = '<div class="muted" style="padding:10px;font-size:13px">No conversations yet. Say hello to start!</div>'; return; }
  const activeId = S.activeSession ? S.activeSession.id : '';
  list.innerHTML = items.map(s => `
    <div class="sess-item ${s.id===activeId?'active':''}" onclick="selectSession('${esc(s.id)}')">
      <span class="sess-title">${s.pinned ? '* ' : ''}${esc(s.title)}</span>
      <span class="sess-act" onclick="event.stopPropagation()">
        <button class="icon-btn" title="${s.pinned?'Unpin':'Pin'}" onclick="pinSession('${esc(s.id)}', ${!s.pinned})">${s.pinned?'Unpin':'Pin'}</button>
        <button class="icon-btn" title="Rename" onclick="renameSession('${esc(s.id)}','${esc(s.title)}')">Edit</button>
        <button class="icon-btn" title="Delete" onclick="deleteSession('${esc(s.id)}')">Del</button>
      </span>
    </div>
  `).join('');
}
async function createNewChat() {
  const d = await api('/v1/sessions', 'POST', {});
  S.sessions = d.sessions || [];
  S.activeSession = d.session;
  localStorage.setItem('aristotele_sid', S.activeSession.id);
  document.getElementById('nav-sess-cnt').textContent = S.sessions.length;
  renderSessionList(); renderChatMessages(); renderHeaderState(); showView('chat');
  document.getElementById('chat-input').focus();
}
async function selectSession(id) {
  const d = await api('/v1/sessions/get', 'POST', { id });
  S.activeSession = d.session;
  localStorage.setItem('aristotele_sid', id);
  renderSessionList(); renderChatMessages(); renderHeaderState();
}
async function promptRenameCurrent() { if (S.activeSession) await renameSession(S.activeSession.id, S.activeSession.title); }
async function renameSession(id, cur) {
  const next = prompt('Rename conversation:', cur);
  if (!next || !next.trim()) return;
  const d = await api('/v1/sessions/rename', 'POST', { id, title: next.trim() });
  S.sessions = d.sessions || [];
  if (S.activeSession && S.activeSession.id === id) S.activeSession = d.session;
  renderSessionList(); renderHeaderState();
}
async function pinSession(id, pinned) {
  const d = await api('/v1/sessions/pin', 'POST', { id, pinned });
  S.sessions = d.sessions || [];
  renderSessionList();
}
async function deleteSession(id) {
  const d = await api('/v1/sessions/delete', 'POST', { id });
  S.sessions = d.sessions || [];
  document.getElementById('nav-sess-cnt').textContent = S.sessions.length;
  if (S.activeSession && S.activeSession.id === id) {
    S.activeSession = null;
    if (S.sessions.length) await selectSession(S.sessions[0].id);
  }
  renderSessionList(); renderChatMessages(); renderHeaderState();
}

function sourceBadgeHtml(m) {
  const prov = String(m.provider || '');
  if (m.engram_hit || prov === 'engram-o1') return `<span class="pill accent">${ICONS.zap} Instant Cache (O(1))</span>`;
  if (prov.includes('on_device') || prov.includes('nano')) return `<span class="pill good">${ICONS.shield} On-Device · ${esc(m.model||'Gemini Nano')}</span>`;
  if (prov.startsWith('firebase:in_cloud')) return `<span class="pill info">${ICONS.cloud} Firebase Cloud · ${esc(m.model||'gemini-2.5-flash')}</span>`;
  if (prov.startsWith('kolibry')) return `<span class="pill accent">${ICONS.shield} Local Offline Mode</span>`;
  return `<span class="pill good">${ICONS.cloud} ${esc(prov)} · ${esc(m.model||'')}</span>`;
}

function renderChatMessages() {
  const box = document.getElementById('chat-scroll');
  const msgs = S.activeSession && S.activeSession.messages ? S.activeSession.messages : [];
  if (!msgs.length) {
    const uname = (S.settings && S.settings.honcho_user_name) ? (', ' + S.settings.honcho_user_name) : '';
    const fbOn = S.firebase && S.firebase.enabled;
    box.innerHTML = `
      <div class="welcome-box">
        <h1>Hello${esc(uname)}</h1>
        <p>Hybrid On-Device + Cloud AI with persistent <strong>Honcho</strong> &amp; <strong>MemPalace</strong> memory.</p>
        <div class="hero-banner">
          <div>
            <strong>${fbOn ? 'Firebase Hybrid Routing Active (' + esc(S.firebase.inference_mode) + ')' : 'Connect On-Device Gemini Nano + Cloud Fallback'}</strong>
            <div class="muted">${fbOn ? 'On-device private execution first, automatic ' + esc(S.firebase.cloud_model) + ' cloud fallback.' : 'Configure Firebase AI Logic (free tier) or auto-detect local Ollama in seconds.'}</div>
          </div>
          <div class="row">
            ${!S.standalone ? '<button class="btn primary sm" onclick="quickAutoDetect()">Auto-Detect Local AI</button>' : ''}
            <button class="btn ${fbOn?'':'primary'} sm" onclick="showView('models')">Setup Firebase Hybrid</button>
          </div>
        </div>
        <div class="starter-grid">
          <button class="starter-card" onclick="useStarter('Hello! My name is ')"><strong>Introduce yourself</strong><span>Honcho learns your name &amp; style automatically</span></button>
          <button class="starter-card" onclick="useStarter('Remember that I prefer concise, plain-language summaries')"><strong>Save a preference</strong><span>Files cleanly into your Memory Palace</span></button>
          <button class="starter-card" onclick="sendText('What do you remember about me?')"><strong>Recall your profile</strong><span>See active Honcho &amp; MemPalace facts</span></button>
          <button class="starter-card" onclick="sendText('Compare on-device Gemini Nano vs cloud Gemini routing in one clear table')"><strong>Test Hybrid Routing</strong><span>See live privacy &amp; latency badges</span></button>
        </div>
      </div>`;
    return;
  }

  box.innerHTML = msgs.map((m, idx) => {
    const isBot = m.role === 'assistant';
    const detailId = 'meta-' + esc(m.id || String(idx));
    return `
      <div class="msg-wrap ${isBot?'assistant':'user'}">
        <div class="bubble">
          ${m.imageDataUrl ? `<img class="msg-img" src="${m.imageDataUrl}" alt="Attached">` : ''}
          <div id="btxt-${idx}">${renderMd(m.content)}</div>
        </div>
        ${isBot ? `
        <div class="msg-actions">
          ${sourceBadgeHtml(m)}
          ${m.memory_saved ? `<span class="pill good">Remembered: ${esc(m.memory_saved)}</span>` : ''}
          <button class="tiny-btn" onclick="copyTextIdx(${idx})">Copy</button>
          <button class="tiny-btn" onclick="saveMsgToPalace(${idx})">Save to Palace</button>
          <button class="tiny-btn" onclick="pinEngramIdx(${idx})">Pin</button>
          <button class="tiny-btn" onclick="document.getElementById('${detailId}').classList.toggle('show')">Details</button>
        </div>
        <div id="${detailId}" class="dev-meta">provider=${esc(m.provider)} | model=${esc(m.model||'')} | band=${esc(m.band||'hybrid')} | ${Math.round((m.latency_us||0)/1000)}ms | witness=${esc((m.witness_hex||'').slice(0,16))}</div>
        ` : ''}
      </div>`;
  }).join('');
  box.scrollTop = box.scrollHeight;
}

function useStarter(prefix) { const i = document.getElementById('chat-input'); i.value = prefix; i.focus(); }
async function sendText(txt) { document.getElementById('chat-input').value = txt; await sendChat(); }

async function sendChat() {
  const inp = document.getElementById('chat-input');
  const text = inp.value.trim();
  if (!text) return;
  inp.value = '';
  const att = S.attachment;
  clearAttachment();

  if (!S.activeSession) {
    const created = await api('/v1/sessions', 'POST', {});
    S.activeSession = created.session;
    S.sessions = created.sessions || [];
  }
  const uIdx = S.activeSession.messages.length;
  S.activeSession.messages.push({ id:'pending-u', role:'user', content:text, imageDataUrl: att ? att.dataUrl : null });
  const aIdx = uIdx + 1;
  S.activeSession.messages.push({ id:'pending-a', role:'assistant', content:'Thinking...', provider:'hybrid', model:'' });
  renderChatMessages();

  const shouldUseHybrid = S.quickRoute !== 'local_rust' && (
    S.firebase.enabled || (S.nanoReady && S.quickRoute !== 'only_in_cloud') || !!att
  );

  try {
    if (shouldUseHybrid) {
      const ctx = await api('/v1/memory/context', 'POST', { session_id: S.activeSession.id, query: text });
      if (ctx.engram_hit && !att) {
        const rec = await api('/v1/sessions/record', 'POST', {
          session_id: S.activeSession.id, message: text, reply: ctx.engram_hit.response,
          inference_source: 'engram', model: 'engram-o1', latency_us: 1
        });
        applyRecordedResponse(rec, null);
        return;
      }
      if (S.firebase.enabled || S.nanoReady) {
        const out = await runFirebaseHybridChat(text, ctx, S.quickRoute, att, streamTxt => {
          const el = document.getElementById('btxt-' + aIdx);
          if (el) { el.innerHTML = renderMd(streamTxt); const sc = document.getElementById('chat-scroll'); sc.scrollTop = sc.scrollHeight; }
        });
        const rec = await api('/v1/sessions/record', 'POST', {
          session_id: S.activeSession.id, message: text, reply: out.reply,
          inference_source: out.inference_source, model: out.model, latency_us: out.latency_us
        });
        applyRecordedResponse(rec, att ? att.dataUrl : null);
        return;
      }
    }

    const d = await api('/v1/sessions/chat', 'POST', { session_id: S.activeSession.id, message: text });
    applyRecordedResponse(d, att ? att.dataUrl : null);
  } catch (e) {
    toast('Routing notice: ' + e.message);
    if (!S.standalone) {
      try {
        const fallback = await api('/v1/sessions/chat', 'POST', { session_id: S.activeSession.id, message: text });
        applyRecordedResponse(fallback, att ? att.dataUrl : null);
        return;
      } catch {}
    }
    if (S.activeSession.messages.length >= 2) {
      S.activeSession.messages[aIdx] = { id:'err', role:'assistant', content:'I could not complete that cloud/hybrid request: ' + e.message + '\n\nCheck your **Firebase AI Logic** config in **AI Models** or switch to **Local**.', provider:'error', model:'' };
    }
    renderChatMessages();
  }
}

function applyRecordedResponse(d, attUrl) {
  S.activeSession = d.session;
  if (attUrl && S.activeSession.messages.length >= 2) {
    S.activeSession.messages[S.activeSession.messages.length - 2].imageDataUrl = attUrl;
  }
  S.sessions = d.sessions || S.sessions;
  localStorage.setItem('aristotele_sid', S.activeSession.id);
  if (d.honcho) { S.honcho = d.honcho; S.settings.honcho_user_name = d.honcho.user_name || ''; }
  if (d.settings && d.settings.hybrid_stats) S.hybridStats = d.settings.hybrid_stats;
  if (d.palace_stats) S.settings.palace_stats = d.palace_stats;
  document.getElementById('nav-sess-cnt').textContent = S.sessions.length;
  renderSessionList(); renderChatMessages(); renderHeaderState();
  if (d.memory_saved) toast('Remembered: ' + d.memory_saved);
}

function copyTextIdx(idx) {
  const m = S.activeSession && S.activeSession.messages[idx];
  if (m && navigator.clipboard) { navigator.clipboard.writeText(m.content); toast('Copied'); }
}
async function saveMsgToPalace(idx) {
  const m = S.activeSession && S.activeSession.messages[idx];
  if (!m) return;
  await api('/v1/palace/drawer', 'POST', { wing:'knowledge', room:'saved-chats', title:S.activeSession?S.activeSession.title:'Saved Reply', content:m.content, tags:['chat'], importance:4 });
  toast('Saved to Memory Palace');
}
async function pinEngramIdx(idx) {
  const m = S.activeSession && S.activeSession.messages[idx];
  const prev = idx > 0 ? S.activeSession.messages[idx-1] : null;
  if (!m || !prev) return;
  await api('/v1/engram', 'POST', { prompt: prev.content, response: m.content, skill: 'pinned-chat' });
  toast('Pinned as Instant Answer');
}

// --- MEMORY HUB ---
async function loadMemoryHub() { await Promise.all([loadHoncho(), loadPalace(), loadNotesDocs(), loadEngrams()]); }
async function loadHoncho() {
  const h = await api('/v1/honcho'); S.honcho = h;
  document.getElementById('h-name').value = h.user_name || '';
  document.getElementById('h-aname').value = h.assistant_name || 'Aristotele';
  document.getElementById('h-style').value = h.communication_style || 'warm, clear & helpful';
  document.getElementById('h-autolearn').checked = h.auto_learn !== false;
  document.getElementById('h-summary').value = h.dialectic_summary || '';
  const cards = h.peer_cards || [];
  document.getElementById('h-card-cnt').textContent = cards.length + ' cards';
  document.getElementById('honcho-cards').innerHTML = cards.length ? cards.map(c => `
    <div class="card" style="padding:12px;background:var(--bg)">
      <div class="row" style="justify-content:space-between;margin-bottom:4px">
        <span class="pill ${c.pinned?'accent':''}">${esc(c.category)}${c.pinned?' · Pinned':''}</span>
        <div class="row">
          <button class="btn sm" onclick="pinHonchoCard('${esc(c.id)}', ${!c.pinned})">${c.pinned?'Unpin':'Pin'}</button>
          <button class="btn sm danger" onclick="delHonchoCard('${esc(c.id)}')">Delete</button>
        </div>
      </div>
      <div>${esc(c.summary)}</div>
    </div>`).join('') : '<div class="muted">No observations yet. Chat naturally or add a card!</div>';
}
async function saveHonchoProfile() {
  await api('/v1/honcho', 'POST', { user_name:document.getElementById('h-name').value, assistant_name:document.getElementById('h-aname').value, communication_style:document.getElementById('h-style').value, auto_learn:document.getElementById('h-autolearn').checked, dialectic_summary:document.getElementById('h-summary').value });
  S.settings.honcho_user_name = document.getElementById('h-name').value; toast('Saved Honcho profile'); loadHoncho();
}
async function addHonchoCard() {
  const sum = document.getElementById('hc-text').value.trim(); if (!sum) return;
  await api('/v1/honcho/card', 'POST', { category:document.getElementById('hc-cat').value, summary:sum, pinned:false });
  document.getElementById('hc-text').value = ''; toast('Added note'); loadHoncho();
}
async function pinHonchoCard(id, pinned) { await api('/v1/honcho/card/pin', 'POST', { id, pinned }); loadHoncho(); }
async function delHonchoCard(id) { await api('/v1/honcho/card/delete', 'POST', { id }); loadHoncho(); }

async function loadPalace() { const p = await api('/v1/palace'); S.palace = p; renderPalace(p); }
function renderPalace(p) {
  const wings = p.wings || ['personal'];
  document.getElementById('palace-wings').innerHTML = ['all', ...wings].map(w => `<button class="btn sm ${S.activeWing===w?'primary':''}" onclick="selectWing('${esc(w)}')">${esc(w==='all'?'All Wings':w)}</button>`).join('');
  document.getElementById('p-wing').innerHTML = wings.map(w => `<option value="${esc(w)}">${esc(w)}</option>`).join('');
  renderDrawers(p.drawers || []); renderKg(p.kg_triples || []); renderTunnels(p.tunnels || []); renderDiary(p.diary || []);
}
function selectWing(w) { S.activeWing = w; renderPalace(S.palace || {}); searchPalace(); }
function renderDrawers(list) {
  const filtered = S.activeWing==='all' ? list : list.filter(d=>d.wing===S.activeWing);
  document.getElementById('p-drawer-cnt').textContent = filtered.length;
  document.getElementById('palace-drawers').innerHTML = filtered.length ? filtered.map(d => `
    <div class="card" style="background:var(--bg)">
      <div class="row" style="justify-content:space-between;margin-bottom:6px"><span class="pill accent">${esc(d.wing)} / ${esc(d.room)}</span><span class="muted">${'*'.repeat(d.importance||3)}</span></div>
      <strong>${esc(d.title)}</strong>
      <p class="muted" style="margin:6px 0 8px;white-space:pre-wrap">${esc(d.content)}</p>
      <div class="row" style="justify-content:space-between"><div class="row">${(d.tags||[]).map(t=>`<span class="pill">${esc(t)}</span>`).join('')}</div><button class="btn sm danger" onclick="delPalaceDrawer('${esc(d.id)}')">Remove</button></div>
    </div>`).join('') : '<div class="muted">No matching memory drawers.</div>';
}
function renderKg(list) {
  document.getElementById('kg-cnt').textContent = list.length;
  document.getElementById('kg-list').innerHTML = list.length ? list.map(k => `
    <div class="row" style="justify-content:space-between;padding:8px 10px;border:1px solid var(--line);border-radius:9px;background:var(--bg)">
      <div><strong>${esc(k.subject)}</strong> <span class="muted">${esc(k.predicate)}</span> <strong>${esc(k.object)}</strong></div>
      <div class="row"><span class="pill ${k.active!==false?'good':''}">${k.active!==false?'Active':'Outdated'}</span>${k.active!==false?`<button class="btn sm" onclick="invalidateKg('${esc(k.id)}')">Mark Outdated</button>`:''}</div>
    </div>`).join('') : '<div class="muted">No facts recorded yet.</div>';
}
function renderTunnels(list) {
  document.getElementById('palace-tunnels').innerHTML = list.length ? list.map(t => `<span class="pill accent">${esc(t.from_wing)}/${esc(t.from_room)} -&gt; ${esc(t.to_wing)}/${esc(t.to_room)}</span>`).join('') : '<span class="muted">No cross-wing tunnels yet.</span>';
}
function renderDiary(list) {
  document.getElementById('diary-list').innerHTML = [...list].reverse().map(d => `<div class="card" style="padding:10px;background:var(--bg)"><span class="pill">${esc(d.topic)}</span><div style="margin-top:5px">${esc(d.entry)}</div></div>`).join('') || '<div class="muted">No diary entries yet.</div>';
}
async function searchPalace() { const r = await api('/v1/palace/search', 'POST', { query: document.getElementById('p-search').value, wing: S.activeWing }); renderDrawers(r.drawers||[]); renderKg(r.kg_triples||[]); }
async function addPalaceWing() { const w = document.getElementById('p-new-wing').value.trim(); if (!w) return; S.palace = await api('/v1/palace/wing', 'POST', { wing: w }); document.getElementById('p-new-wing').value=''; renderPalace(S.palace); }
async function addPalaceDrawer() {
  const c = document.getElementById('p-content').value.trim(); if (!c) return toast('Enter a memory note');
  const res = await api('/v1/palace/drawer', 'POST', { wing:document.getElementById('p-wing').value, room:document.getElementById('p-room').value||'general', title:document.getElementById('p-title').value, content:c, tags:document.getElementById('p-tags').value.split(',').map(x=>x.trim()).filter(Boolean), importance:Number(document.getElementById('p-imp').value||4) });
  S.palace = res.palace; document.getElementById('p-title').value=''; document.getElementById('p-content').value=''; renderPalace(S.palace); toast('Saved drawer');
}
async function delPalaceDrawer(id) { S.palace = await api('/v1/palace/drawer/delete', 'POST', { id }); renderPalace(S.palace); }
async function addKgTriple() {
  const s=document.getElementById('kg-s').value.trim(), p=document.getElementById('kg-p').value.trim(), o=document.getElementById('kg-o').value.trim();
  if (!s||!p||!o) return toast('Fill all fields');
  const res = await api('/v1/palace/kg', 'POST', { subject:s, predicate:p, object:o }); S.palace = res.palace; renderPalace(S.palace);
}
async function invalidateKg(id) { S.palace = await api('/v1/palace/kg/invalidate', 'POST', { id }); renderPalace(S.palace); }
async function addPalaceTunnel() { const res = await api('/v1/palace/tunnel', 'POST', { from_wing:document.getElementById('tun-fw').value, from_room:document.getElementById('tun-fr').value||'general', to_wing:document.getElementById('tun-tw').value, to_room:document.getElementById('tun-tr').value||'general', label:document.getElementById('tun-lbl').value }); S.palace = res.palace; renderPalace(S.palace); }
async function addDiaryEntry() { const e=document.getElementById('diary-entry').value.trim(); if (!e) return; const res = await api('/v1/palace/diary', 'POST', { topic:document.getElementById('diary-topic').value||'general', entry:e }); S.palace=res.palace; document.getElementById('diary-entry').value=''; renderPalace(S.palace); }

let cachedDocs = {};
async function loadNotesDocs() { const d = await api('/v1/memory'); cachedDocs = d.docs || {}; selectDoc(S.currentDoc); }
function selectDoc(name) { S.currentDoc = name; document.getElementById('mem-editor').value = cachedDocs[name] || ''; }
async function saveMemoryDoc() { const c = document.getElementById('mem-editor').value; await api('/v1/memory', 'POST', { doc: S.currentDoc, content: c }); cachedDocs[S.currentDoc] = c; toast('Saved ' + S.currentDoc); }
async function loadEngrams() {
  const d = await api('/v1/engram');
  const list = d.entries || [];
  document.getElementById('engram-list').innerHTML = list.length ? list.map(e => `
    <div class="card" style="background:var(--bg)">
      <div class="row" style="justify-content:space-between;margin-bottom:4px">
        <span class="pill accent">${esc(e.skill)}</span>
        <div class="row"><span class="muted">${e.hits} hit(s)</span><button class="btn sm danger" onclick="unpinEngram(${e.slot})">Unpin</button></div>
      </div>
      <strong>${esc(e.prompt)}</strong>
      <p class="muted" style="margin:6px 0 0">${esc(e.response)}</p>
    </div>`).join('') : '<div class="muted">No pinned instant answers yet.</div>';
}
async function unpinEngram(slot) {
  await api('/v1/engram/delete', 'POST', { slot });
  toast('Removed Instant Answer');
  loadEngrams();
}

// --- FIREBASE HYBRID & PROVIDERS ---
function populateFirebaseForm(fb) {
  fb = fb || {};
  document.getElementById('fb-enabled').checked = !!fb.enabled;
  document.getElementById('fb-apikey').value = fb.api_key || '';
  document.getElementById('fb-project').value = fb.project_id || '';
  document.getElementById('fb-appid').value = fb.app_id || '';
  document.getElementById('fb-authdom').value = fb.auth_domain || '';
  document.getElementById('fb-backend').value = fb.backend || 'google_ai';
  document.getElementById('fb-mode').value = fb.inference_mode || 'prefer_on_device';
  document.getElementById('fb-model').value = fb.cloud_model || 'gemini-2.5-flash';
  document.getElementById('fb-appcheck').value = fb.app_check_site_key || '';
  document.getElementById('fb-debug').checked = fb.app_check_debug !== false;
  const b = document.getElementById('fb-badge');
  b.textContent = fb.enabled ? ('Active · ' + (fb.inference_mode || 'prefer_on_device')) : 'Not Configured';
  b.className = 'pill ' + (fb.enabled ? 'good' : '');
}
function readFirebaseForm() {
  return {
    enabled: document.getElementById('fb-enabled').checked,
    api_key: document.getElementById('fb-apikey').value.trim(),
    project_id: document.getElementById('fb-project').value.trim(),
    app_id: document.getElementById('fb-appid').value.trim(),
    auth_domain: document.getElementById('fb-authdom').value.trim(),
    backend: document.getElementById('fb-backend').value,
    inference_mode: document.getElementById('fb-mode').value,
    cloud_model: document.getElementById('fb-model').value.trim() || 'gemini-2.5-flash',
    app_check_site_key: document.getElementById('fb-appcheck').value.trim(),
    app_check_debug: document.getElementById('fb-debug').checked
  };
}
function pasteFirebaseJson() {
  const raw = prompt('Paste Firebase SDK firebaseConfig JSON object:');
  if (!raw) return;
  try {
    const cleaned = raw.replace(/([{,]\s*)([a-zA-Z0-9_]+)\s*:/g, '$1"$2":').replace(/'/g, '"');
    const obj = JSON.parse(cleaned);
    if (obj.apiKey) document.getElementById('fb-apikey').value = obj.apiKey;
    if (obj.projectId) document.getElementById('fb-project').value = obj.projectId;
    if (obj.appId) document.getElementById('fb-appid').value = obj.appId;
    if (obj.authDomain) document.getElementById('fb-authdom').value = obj.authDomain;
    document.getElementById('fb-enabled').checked = true;
    toast('Populated Firebase config — click Save & Enable');
  } catch (e) { toast('Could not parse config: ' + e.message); }
}
async function saveFirebaseConfig() {
  const payload = readFirebaseForm();
  const r = await api('/v1/firebase', 'POST', payload);
  S.firebase = r.firebase || payload;
  FB_APP = null; FB_AI = null;
  if (payload.enabled) setQuickRoute(payload.inference_mode);
  populateFirebaseForm(S.firebase);
  renderHeaderState();
  detectOnDeviceCapability();
  toast(payload.enabled ? 'Firebase Hybrid Routing enabled!' : 'Saved Firebase settings');
}
async function testFirebaseHybrid() {
  const out = document.getElementById('fb-test-out');
  out.textContent = 'Probing Firebase AI Logic v13.4.0 & Chrome Gemini Nano...';
  S.firebase = readFirebaseForm();
  FB_APP = null;
  try {
    const r = await runFirebaseHybridChat('Say "Hybrid routing OK!" in 4 words.', { system_prompt:'Be brief.', history:[] }, S.firebase.inference_mode, null, () => {});
    out.textContent = `Success [${r.inference_source} · ${r.model} · ${Math.round(r.latency_us/1000)}ms]: ${r.reply}`;
  } catch (e) {
    out.textContent = 'Probe notice: ' + e.message;
  }
}

async function quickAutoDetect() {
  const r = await api('/v1/providers/auto-detect', 'POST', { activate: true });
  S.settings = r.settings || S.settings;
  if (r.activated) { setQuickRoute('local_rust'); toast('Connected to ' + r.activated); }
  else { toast('No running local server — configure Firebase Hybrid or paste a key'); showView('models'); }
  renderHeaderState(); renderChatMessages();
}
async function autoDetectProviders() {
  const r = await api('/v1/providers/auto-detect', 'POST', { activate: true });
  S.settings = r.settings || S.settings;
  if (r.activated) setQuickRoute('local_rust');
  renderHeaderState();
  const box = document.getElementById('autodetect-banner');
  box.style.display = 'block';
  const found = r.detected || [];
  box.innerHTML = found.length
    ? `<strong>Detected Ready Providers:</strong> ${found.map(f=>`<span class="pill good">${esc(f.name)}</span>`).join(' ')} ${r.activated ? ' — Activated <strong>'+esc(r.activated)+'</strong>!' : ''}`
    : `<strong>No local server detected.</strong> Start Ollama (port 11434), use Chrome Gemini Nano, or configure Firebase AI Logic above.`;
  await loadProviders();
}
async function loadProviders() {
  const [fb, d] = await Promise.all([api('/v1/firebase').catch(()=>S.firebase), api('/v1/providers')]);
  S.firebase = fb || S.firebase;
  populateFirebaseForm(S.firebase);
  const list = d.providers || [];
  document.getElementById('nav-prov-cnt').textContent = list.length;
  const active = (S.settings && S.settings.primary_provider) || 'kolibry';
  const localList = list.filter(p => !p.requires_network || (p.base_url||'').startsWith('http://'));
  const cloudList = list.filter(p => (p.base_url||'').startsWith('https://'));
  const cliList = list.filter(p => p.dialect === 'cli-subscription');
  const cardHtml = p => {
    const isAct = p.id === active;
    const isCloud = (p.base_url||'').startsWith('https://');
    return `
      <div class="card" style="${isAct?'border-color:var(--accent)':''}">
        <h3><span>${esc(p.name)}</span><span class="pill ${p.available?'good':''}">${p.available?'Ready':(p.has_saved_key?'Key Saved':'Setup')}</span></h3>
        <div class="muted" style="margin-bottom:8px">${esc(p.detail)}</div>
        ${isCloud ? `
          <input class="inp" type="password" id="pk-${esc(p.id)}" placeholder="${p.has_saved_key?'API key saved (paste to replace)':'Paste '+esc(p.api_key_env||'API Key')}">
          <input class="inp" id="pm-${esc(p.id)}" value="${esc(p.default_model)}" style="margin-top:6px" placeholder="Model ID">
          <div class="row" style="margin-top:10px">
            <button class="btn primary sm" onclick="saveKeyProvider('${esc(p.id)}')">Save Key &amp; Connect</button>
            <button class="btn sm" onclick="activateProvider('${esc(p.id)}','${esc(p.default_model)}')">Use</button>
          </div>` : `
          <div class="muted" style="font-size:12px;margin-bottom:10px">Model: <code>${esc(p.default_model)}</code></div>
          <button class="btn ${isAct?'primary':''} sm" onclick="activateProvider('${esc(p.id)}','${esc(p.default_model)}')">${isAct?'Active':'Connect'}</button>`}
      </div>`;
  };
  document.getElementById('models-sections').innerHTML = `
    <h2 style="font-size:1.1rem;margin:8px 0 10px">Local &amp; Private</h2><div class="grid" style="margin-bottom:20px">${localList.map(cardHtml).join('')}</div>
    ${cloudList.length ? `<h2 style="font-size:1.1rem;margin:8px 0 10px">Direct Cloud APIs (Key Stored 0600 Locally)</h2><div class="grid" style="margin-bottom:20px">${cloudList.map(cardHtml).join('')}</div>` : ''}
    ${cliList.length ? `<h2 style="font-size:1.1rem;margin:8px 0 10px">CLI Subscription Bridges</h2><div class="grid">${cliList.map(cardHtml).join('')}</div>` : ''}`;
}
async function activateProvider(id, model) {
  S.settings = await api('/v1/settings', 'POST', { primary_provider: id, default_model: model });
  setQuickRoute('local_rust'); renderHeaderState(); await loadProviders(); toast('Switched AI to ' + id);
}
async function saveKeyProvider(id) {
  const k = document.getElementById('pk-' + id).value.trim(), m = document.getElementById('pm-' + id).value.trim();
  if (!k) return toast('Paste your API key first');
  const r = await api('/v1/providers/key', 'POST', { provider_id: id, api_key: k, model: m, activate: true });
  S.settings = r.settings || S.settings; setQuickRoute('local_rust'); renderHeaderState(); await loadProviders(); toast('Saved key & connected ' + id);
}

// --- APPS & SETTINGS ---
async function loadAppsTab() {
  const origin = location.origin;
  document.getElementById('snip-openai').textContent = `Base URL: ${origin}/v1\nModel: aristotele-beehive\nAPI Key: sovereign-local`;
  document.getElementById('snip-anthropic').textContent = `ANTHROPIC_BASE_URL=${origin}\nANTHROPIC_API_KEY=sovereign-local`;
  document.getElementById('snip-mcp').textContent = `stdio: aristotele mcp\nHTTP:  POST ${origin}/mcp`;
  document.getElementById('snip-a2a').textContent = `Agent Card: ${origin}/.well-known/agent.json\nTask POST:  ${origin}/a2a`;
  const d = await api('/v1/connectors');
  const list = d.connectors || [];
  document.getElementById('nav-conn-cnt').textContent = list.filter(c=>c.enabled).length;
  document.getElementById('connectors-grid').innerHTML = list.length ? list.map(c => `
    <div class="card">
      <h3><span>${esc(c.name)}</span><label class="switch"><input type="checkbox" ${c.enabled?'checked':''} onchange="toggleConnector('${esc(c.id)}',this.checked)"><span class="slider"></span></label></h3>
      <div class="row" style="margin-bottom:6px"><span class="pill ${c.detected?'good':''}">${c.detected?'Ready':'Idle'}</span><span class="pill">${esc(c.kind)}</span></div>
      <div class="muted">${esc(c.notes||'')}</div>
      <div class="row" style="margin-top:10px"><button class="btn sm" onclick="testConnector('${esc(c.id)}')">Test</button><button class="btn sm danger" onclick="deleteConnector('${esc(c.id)}')">Remove</button></div>
    </div>`).join('') : '<div class="muted">Run <code>aristotele app</code> locally to manage system MCP &amp; CLI connectors.</div>';
  if (S.devMode && !S.standalone) { loadTools(); loadEcosystem(); }
}
async function toggleConnector(id, enabled) { await api('/v1/connectors/toggle', 'POST', { id, enabled }); loadAppsTab(); }
async function testConnector(id) { const r = await api('/v1/connectors/test', 'POST', { id }); toast((r.ok?'OK: ':'Not ready: ') + r.message); }
async function deleteConnector(id) { await api('/v1/connectors/delete', 'POST', { id }); loadAppsTab(); }
async function saveConnector() {
  const id=document.getElementById('c-id').value.trim(), target=document.getElementById('c-target').value.trim();
  if (!id||!target) return toast('Provide ID and Target');
  await api('/v1/connectors', 'POST', { id, name:document.getElementById('c-name').value.trim()||id, kind:document.getElementById('c-kind').value, enabled:true, target, args:document.getElementById('c-args').value.split(' ').filter(Boolean), required_rung:Number(document.getElementById('c-rung').value||2), notes:document.getElementById('c-notes').value });
  toast('Saved connector'); loadAppsTab();
}
async function loadTools() { const d = await api('/v1/tools'); document.getElementById('tool-select').innerHTML = (d.tools||[]).map(t=>`<option value="${esc(t.name)}">${esc(t.name)}</option>`).join(''); }
async function runTool() { let a={}; try{a=JSON.parse(document.getElementById('tool-args').value||'{}')}catch{return toast('Invalid JSON')}; const r=await api('/v1/tools/call','POST',{name:document.getElementById('tool-select').value,arguments:a}); document.getElementById('tool-out').textContent=r.output; }
async function loadEcosystem() { const d = await api('/v1/ecosystem'); document.getElementById('eco-grid').innerHTML = (d.ecosystem||[]).map(e=>`<div class="card"><h3><span>${esc(e.name)}</span><span class="pill ${e.in_process||e.binary?'good':''}">${e.in_process?'Built-In':(e.binary?'Installed':'Catalog')}</span></h3><div class="muted">${esc(e.role)}</div></div>`).join(''); }

let selectedRung = 1;
async function loadSettingsView() {
  const s = await api('/v1/settings'); S.settings = s; selectedRung = Number(s.default_rung ?? 1);
  renderThemeGallery(s.theme || document.documentElement.getAttribute('data-theme'));
  renderSafetyCards(selectedRung);
  document.getElementById('set-prov').value = s.primary_provider || 'kolibry';
  document.getElementById('set-model').value = s.default_model || 'kolibry-pack5';
  document.getElementById('set-fbs').value = (s.fallback_providers || []).join(', ');
  document.getElementById('set-deny').value = (s.denied_programs || []).join(', ');
  document.getElementById('set-allow').value = (s.allowed_programs || []).join(', ');
  if (S.devMode && !S.standalone) loadAudit();
}
function renderSafetyCards(active) {
  document.getElementById('safety-cards').innerHTML = SAFETY_LEVELS.map(l => `
    <button class="safety-card ${l.rung===active?'active':''}" onclick="pickSafety(${l.rung})">
      <strong>${esc(l.title)} ${S.devMode?'(Rung '+l.rung+')':''}</strong><div class="muted">${esc(l.desc)}</div>
    </button>`).join('');
}
function pickSafety(r) { selectedRung = r; renderSafetyCards(r); api('/v1/settings', 'POST', { default_rung: r }).then(s => { S.settings=s; renderHeaderState(); toast('Updated safety level'); }); }
async function saveSettings() {
  S.settings = await api('/v1/settings', 'POST', {
    primary_provider: document.getElementById('set-prov').value.trim(), default_model: document.getElementById('set-model').value.trim(),
    default_rung: selectedRung, fallback_providers: document.getElementById('set-fbs').value.split(',').map(x=>x.trim()).filter(Boolean),
    denied_programs: document.getElementById('set-deny').value.split(',').map(x=>x.trim()).filter(Boolean), allowed_programs: document.getElementById('set-allow').value.split(',').map(x=>x.trim()).filter(Boolean)
  });
  renderHeaderState(); toast('Saved settings');
}
async function loadAudit() {
  const [h, sp] = await Promise.all([api('/health'), api('/v1/sphist')]);
  document.getElementById('audit-out').textContent = `Version: ${h.version} | ${h.os}/${h.arch}\nSPHIST/1: events=${sp.events}, committed=${sp.committed_ops}, refused=${sp.refused_ops}\nAudit Head: ${sp.audit_head}`;
}

document.getElementById('chat-input').addEventListener('keydown', e => {
  if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); sendChat(); }
});

(async function boot() {
  mountIcons();
  const localTheme = localStorage.getItem('aristotele_theme') || 'midnight-honey';
  applyTheme(localTheme, false);
  setQuickRoute(S.quickRoute);
  try {
    const res = await fetch('/health');
    if (!res.ok) throw new Error('no daemon');
    const health = await res.json();
    if (!health || !health.assistant) throw new Error('not aristotele');
    if (health.version) document.getElementById('sb-ver').textContent = 'v' + health.version;
    const [settings, conns] = await Promise.all([api('/v1/settings'), api('/v1/connectors')]);
    S.settings = settings;
    if (settings.firebase) S.firebase = settings.firebase;
    if (settings.hybrid_stats) S.hybridStats = settings.hybrid_stats;
    if (settings.theme && !localStorage.getItem('aristotele_theme')) applyTheme(settings.theme, false);
    setDevMode(!!settings.developer_mode, false);
    document.getElementById('nav-conn-cnt').textContent = (conns.connectors||[]).filter(c=>c.enabled).length;
    await detectOnDeviceCapability();
    await loadSessions();
  } catch {
    S.standalone = true;
    ensureStandaloneSeed();
    S.settings = await standaloneApi('/v1/settings', 'GET');
    S.firebase = await standaloneApi('/v1/firebase', 'GET');
    if (S.settings.hybrid_stats) S.hybridStats = S.settings.hybrid_stats;
    await detectOnDeviceCapability();
    await loadSessions();
  }
})();
</script>
</body>
</html>
"####;
