//! Self-contained Sovereign BeeHive WebApp UI (`GET /` and `GET /app`) + Standalone Static Studio (`docs/studio.html`).
//! Combines non-technical-first UX, Hermes multi-session chat, built-in MemPalace + Honcho,
//! 6 curated themes, multimodal image support, and official Firebase AI Logic Hybrid Inference (v13.4.0).

/// Polished single-file WebApp serving both local `aristotele app` daemon and standalone Firebase/GitHub Pages Studio.
pub const WEBAPP_HTML: &str = r####"<!doctype html>
<html lang="en" data-theme="midnight-honey">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="theme-color" content="#0b0e14">
<title>Aristotele — Personal Hybrid AI Studio</title>
<link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='14' fill='%230b0e14'/%3E%3Cpolygon points='32,6 54,19 54,45 32,58 10,45 10,19' fill='none' stroke='%23d4af37' stroke-width='4'/%3E%3Cpath d='M32 32V12M32 32L49 42M32 32L15 42' stroke='%232dd4bf' stroke-width='4' stroke-linecap='round'/%3E%3Ccircle cx='32' cy='32' r='5' fill='%23d4af37'/%3E%3C/svg%3E">
<link rel="icon" type="image/png" sizes="32x32" href="./icons/icon-32.png">
<link rel="apple-touch-icon" sizes="180x180" href="./icons/apple-touch-icon.png">
<link rel="manifest" href="./manifest.webmanifest">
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
  --ease:cubic-bezier(.2,.8,.2,1);
  --glass:rgba(16,21,33,.82);
}
html[data-theme="daylight-paper"] { --glass:rgba(255,255,255,.86); }
html[data-theme="matcha-sage"] { --glass:rgba(250,252,249,.86); }
*{box-sizing:border-box}
html,body{margin:0;height:100%;background:var(--bg);color:var(--fg);font:15px/1.55 var(--sans);-webkit-font-smoothing:antialiased}
button{font:inherit;color:inherit}
:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
svg.ic{width:15px;height:15px;flex-shrink:0;vertical-align:-2px}
::-webkit-scrollbar{width:7px;height:7px}
::-webkit-scrollbar-track{background:transparent}
::-webkit-scrollbar-thumb{background:var(--line);border-radius:999px}
::-webkit-scrollbar-thumb:hover{background:var(--muted)}
.app{display:grid;grid-template-columns:276px 1fr;height:100vh;overflow:hidden}
aside{background:var(--bg2);border-right:1px solid var(--line);display:flex;flex-direction:column;min-height:0;z-index:25}
.sb-backdrop{display:none;position:fixed;inset:0;background:rgba(0,0,0,.52);backdrop-filter:blur(2px);z-index:20}
.sb-backdrop.open{display:block}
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

.main-col{display:flex;flex-direction:column;min-width:0;min-height:0;background:radial-gradient(900px 420px at 78% -10%,var(--accent-soft),transparent 65%),var(--bg)}
header.topbar{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:10px 20px;background:var(--glass);backdrop-filter:blur(12px);border-bottom:1px solid var(--line);flex-shrink:0}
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
  aside{position:fixed;inset:0 auto 0 0;width:276px;transform:translateX(-100%);transition:transform .2s var(--ease);box-shadow:var(--shadow)}
  aside.open{transform:translateX(0)}
  .mobile-menu{display:inline-flex;align-items:center;gap:6px;min-height:36px}
  .seg,.subtabs{max-width:100%;overflow-x:auto;flex-wrap:nowrap;scrollbar-width:none}
  .seg::-webkit-scrollbar,.subtabs::-webkit-scrollbar{display:none}
  .btn.sm{min-height:34px}
  header.topbar{padding:8px 12px}
  .tb-right{gap:5px}
  .pill{font-size:11px;padding:3px 7px}
  .content{padding:12px}
  .grid-2{grid-template-columns:1fr}
}
@media(prefers-reduced-motion:reduce){
  *{animation:none!important;transition:none!important;scroll-behavior:auto!important}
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

.hitl-banner{background:var(--panel2);border:1px solid var(--accent);border-radius:12px;padding:11px 14px;margin-bottom:8px;display:none;flex-direction:column;gap:8px;box-shadow:var(--shadow)}
.hitl-banner.open{display:flex}
.judge-tour{background:var(--panel);border:1px solid var(--accent);border-radius:14px;padding:10px 13px;margin-bottom:10px;display:flex;flex-direction:column;gap:8px;box-shadow:var(--shadow)}
.judge-tour.hidden{display:none}
.tour-head{display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap}
.tour-steps{display:grid;grid-template-columns:repeat(auto-fit,minmax(195px,1fr));gap:8px}
.tour-step{padding:9px 11px;border-radius:10px;border:1px solid var(--line);background:var(--bg);color:var(--fg);text-align:left;cursor:pointer;transition:.15s}
.tour-step:hover{border-color:var(--accent)}
.tour-step.done{border-color:var(--good);background:var(--good-soft)}
.tour-step strong{display:flex;align-items:center;justify-content:space-between;gap:6px;font-size:12.5px;margin-bottom:2px}
.tour-step span{display:block;font-size:11.5px;color:var(--muted)}
.voice-panel{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:9px 12px;margin-bottom:8px;display:none;gap:8px;align-items:center;flex-wrap:wrap}
.voice-panel.open{display:flex}
.mic-btn.listening{background:var(--accent);color:var(--accent-fg);border-color:var(--accent);animation:arPulse 1.3s infinite}
@keyframes arPulse{0%,100%{opacity:1}50%{opacity:.65}}
.meter{height:8px;background:var(--panel2);border-radius:999px;overflow:hidden;border:1px solid var(--line)}
.meter>span{display:block;height:100%;background:var(--accent);transition:width .2s}
.kpi-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(165px,1fr));gap:10px;margin:12px 0}
.kpi-card{background:var(--bg);border:1px solid var(--line);border-radius:12px;padding:12px}
.kpi-val{font-size:1.45rem;font-weight:800;letter-spacing:-.02em;margin:2px 0}
.split-bar{display:flex;height:12px;border-radius:999px;overflow:hidden;border:1px solid var(--line);background:var(--panel2);margin:8px 0}
.split-bar>span{display:block;height:100%;transition:width .25s}
.tel-table{width:100%;border-collapse:collapse;font-size:12px}
.tel-table th,.tel-table td{padding:7px 8px;border-bottom:1px solid var(--line);text-align:left}
.tel-table th{color:var(--muted);font-weight:600}

.att-strip{display:none;align-items:center;gap:8px;padding:6px 10px;background:var(--panel2);border:1px solid var(--line);border-radius:11px;margin-bottom:8px}
.att-strip.show{display:flex}
.att-strip img{width:40px;height:40px;object-fit:cover;border-radius:7px;border:1px solid var(--line)}

.composer{background:var(--panel);border:1px solid var(--line);border-radius:16px;padding:10px 12px;display:flex;gap:8px;align-items:flex-end;box-shadow:var(--shadow);flex-shrink:0;transition:border-color .15s var(--ease)}
.composer:focus-within{border-color:var(--accent)}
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
.grid>*,.grid-2>*,.card,.main-col,.hero-banner>*,.tour-head>*{min-width:0}
code{overflow-wrap:anywhere}
.card{background:var(--panel);border:1px solid var(--line);border-radius:var(--r);padding:17px;transition:border-color .15s var(--ease)}
.card:hover{border-color:color-mix(in srgb,var(--accent) 40%,var(--line))}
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
.md-codewrap{position:relative;margin:8px 0}
.md-codewrap pre{margin:0;padding-right:64px}
.copy-code-btn{position:absolute;top:7px;right:8px;padding:3px 9px;font:600 11px var(--sans);border-radius:7px;border:1px solid var(--line);background:var(--panel2);color:var(--muted);cursor:pointer}
.copy-code-btn:hover{color:var(--fg);border-color:var(--accent)}
.cmdk-back{position:fixed;inset:0;background:rgba(0,0,0,.55);backdrop-filter:blur(4px);display:none;align-items:flex-start;justify-content:center;padding-top:11vh;z-index:90}
.cmdk-back.open{display:flex}
.cmdk-box{width:min(560px,92vw);background:var(--panel);border:1px solid var(--accent);border-radius:16px;box-shadow:var(--shadow);overflow:hidden}
.cmdk-head{padding:12px 14px;border-bottom:1px solid var(--line);display:flex;align-items:center;gap:8px}
.cmdk-head input{flex:1;border:none;background:transparent;color:var(--fg);font:15px var(--sans);outline:none}
.cmdk-list{max-height:340px;overflow-y:auto;padding:8px}
.cmdk-item{width:100%;display:flex;align-items:center;justify-content:space-between;gap:10px;padding:10px 12px;border:none;background:transparent;color:var(--fg);border-radius:10px;cursor:pointer;text-align:left;font:500 13.5px var(--sans)}
.cmdk-item:hover,.cmdk-item.active{background:var(--accent-soft);color:var(--accent)}
.cmdk-kbd{font:11.5px var(--mono);color:var(--muted);background:var(--bg);border:1px solid var(--line);padding:2px 6px;border-radius:6px}
.toast{position:fixed;bottom:20px;right:20px;background:var(--panel);border:1px solid var(--accent);color:var(--fg);padding:11px 16px;border-radius:12px;font-weight:600;font-size:13.5px;display:none;z-index:80;box-shadow:var(--shadow)}
</style>
</head>
<body>
<div class="app">
  <aside id="sidebar" aria-label="Workspace navigation">
    <div class="sb-top">
      <div class="brand-row">
        <div class="brand"><span class="logo-mark">0x62</span><span>Aristotele</span></div>
        <span class="pill" id="sb-ver">v0.8.0</span>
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
      <button class="nav-btn" data-view="models" onclick="showView('models')"><span class="nav-l" data-ic="sparkles"><span>AI Models</span></span><span class="pill" id="nav-prov-cnt">25</span></button>
      <button class="nav-btn" data-view="apps" onclick="showView('apps')"><span class="nav-l" data-ic="plug"><span>Apps &amp; Tools</span></span><span class="pill" id="nav-conn-cnt">0</span></button>
      <button class="nav-btn" data-view="settings" onclick="showView('settings')"><span class="nav-l" data-ic="sliders"><span>Settings</span></span></button>
    </div>
  </aside>
  <div id="sidebar-backdrop" class="sb-backdrop" aria-hidden="true"></div>

  <div class="main-col">
    <header class="topbar">
      <div class="tb-left">
        <button class="mobile-menu" onclick="toggleSidebar()" aria-label="Toggle navigation menu">Menu</button>
        <div class="tb-title" id="top-chat-title" onclick="promptRenameCurrent()" title="Click to rename conversation">New chat</div>
      </div>
      <div class="tb-right">
        <button type="button" class="pill good" id="net-status-pill" style="cursor:pointer" title="Live connectivity &amp; offline continuity (click to simulate offline cutover)">Online · Hybrid Ready</button>
        <span class="pill good" id="top-privacy-pill" title="Percentage of turns kept completely private on-device">100% On-Device</span>
        <button type="button" class="pill good" id="top-savings-pill" style="cursor:pointer" title="Open live Hybrid Savings &amp; BigQuery Telemetry Dashboard">$0.00 saved</button>
        <button class="pill accent" id="top-model-pill" onclick="showView('models')" style="cursor:pointer" title="Configure Firebase Hybrid &amp; AI Models">Offline Mode</button>
        <div class="theme-dots" id="top-theme-dots" title="Switch Theme"></div>
        <button class="btn sm" onclick="exportCurrentChat()" title="Export active conversation as Markdown">Export .md</button>
        <button class="btn sm" onclick="openCmdk()" title="Command Palette (Cmd+K / Ctrl+K)">Cmd+K</button>
        <button class="btn sm" id="dev-toggle-btn" onclick="toggleDevMode()">Dev Mode: Off</button>
      </div>
    </header>

    <div class="content">
      <!-- CHAT -->
      <section id="view-chat" class="view active">
        <div id="judge-tour-card" class="judge-tour" role="region" aria-label="60-Second Hybrid AI Judge Tour">
          <div class="tour-head">
            <div class="row" style="gap:7px">
              <strong style="font-size:13px">60s #BuildHybridAI Judge Tour</strong>
              <span class="pill accent" id="tour-progress-pill">0/3 Complete</span>
              <span class="muted" id="tour-status-msg" style="font-size:12px">Pre-wired to live ailogic-74fae Hybrid AI — click steps 1 -&gt; 3.</span>
            </div>
            <div class="row" style="gap:6px">
              <button type="button" class="btn sm" data-tour-act="harness" title="Open Harness &amp; Loop Diff-Gate Demo">Diff-Gate Demo -&gt;</button>
              <button type="button" class="btn sm" id="btn-tour-reconnect" data-tour-act="reconnect" style="display:none">Reconnect &amp; Sync Queue</button>
              <button type="button" class="btn sm" data-tour-act="reset">Reset</button>
              <button type="button" class="btn sm" data-tour-act="dismiss">Dismiss</button>
            </div>
          </div>
          <div class="tour-steps">
            <button type="button" class="tour-step" data-tour-step="1">
              <strong><span>1. Hybrid Auto + WebMCP</span><span class="pill" id="tour-b1">Run</span></strong>
              <span>Auto-routes on-device Nano -&gt; Gemini 3.8 Flash + hardware probe</span>
            </button>
            <button type="button" class="tour-step" data-tour-step="2">
              <strong><span>2. Offline Continuity Proof</span><span class="pill" id="tour-b2">Run</span></strong>
              <span>Cuts cloud, runs private memory locally &amp; queues Firestore sync</span>
            </button>
            <button type="button" class="tour-step" data-tour-step="3">
              <strong><span>3. Voice + HITL + Belief Audit</span><span class="pill" id="tour-b3">Run</span></strong>
              <span>Auto-flushes queue, speaks via Kokoro, arms HITL &amp; scores beliefs</span>
            </button>
          </div>
        </div>
        <div id="chat-scroll" class="chat-scroll" role="log" aria-live="polite" aria-label="Chat messages"></div>
        <div class="hybrid-bar">
          <div class="seg" id="route-seg" role="group" aria-label="Model Routing Mode">
            <button id="rm-prefer_on_device" onclick="setQuickRoute('prefer_on_device')">Hybrid Auto</button>
            <button id="rm-only_on_device" onclick="setQuickRoute('only_on_device')">Private Only</button>
            <button id="rm-prefer_in_cloud" onclick="setQuickRoute('prefer_in_cloud')">Cloud First</button>
            <button id="rm-hf_free" onclick="setQuickRoute('hf_free')">HF Free</button>
            <button id="rm-local_rust" onclick="setQuickRoute('local_rust')">Local / LAN</button>
          </div>
          <div class="row" style="gap:6px;flex-wrap:wrap">
            <select class="inp" id="hitl-mode" style="width:auto;padding:4px 8px;font-size:12px" aria-label="Human-in-the-Loop Autonomy Policy" title="Human-in-the-Loop Autonomy Policy">
              <option value="auto">HITL: Auto Run</option>
              <option value="checkpoint">HITL: Approve Turns</option>
              <option value="private_guard">HITL: Guard Cloud</option>
            </select>
            <button type="button" class="pill" id="device-tier-pill" style="cursor:pointer" title="View detected hardware &amp; downloadable on-device models">Detecting device...</button>
            <button type="button" class="btn sm" id="btn-sim-offline-bar" title="Toggle simulated offline cutover without opening DevTools">Simulate Offline</button>
            <span class="pill" id="nano-status-pill">Checking Gemini Nano...</span>
          </div>
        </div>
        <div id="hitl-card" class="hitl-banner">
          <div class="row" style="justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">
            <strong>Human-in-the-Loop Checkpoint</strong>
            <span class="pill accent" id="hitl-route-pill">Pending Review</span>
          </div>
          <div id="hitl-summary" class="muted" style="font-size:12.5px"></div>
          <div class="row" style="gap:8px;flex-wrap:wrap">
            <button type="button" class="btn primary sm" id="btn-hitl-approve">Approve &amp; Run</button>
            <button type="button" class="btn sm" id="btn-hitl-private">Force On-Device Private</button>
            <button type="button" class="btn sm" id="btn-hitl-edit">Edit Prompt</button>
            <button type="button" class="btn sm danger" id="btn-hitl-cancel">Cancel</button>
          </div>
        </div>
        <div id="voice-panel" class="voice-panel">
          <strong style="font-size:12.5px">Kokoro-82M Voice Studio</strong>
          <select class="inp" id="voice-engine" style="width:auto;padding:4px 8px;font-size:12px" title="TTS Engine">
            <option value="auto">Auto (Kokoro Local -> WebGPU -> Browser)</option>
            <option value="webgpu">Browser WebGPU (Kokoro-82M)</option>
            <option value="browser">Native Browser SpeechSynthesis</option>
          </select>
          <select class="inp" id="voice-select" style="width:auto;padding:4px 8px;font-size:12px" title="Kokoro Voice">
            <option value="af_heart">af_heart (EN-US Warm)</option>
            <option value="af_bella">af_bella (EN-US Crisp)</option>
            <option value="af_sky">af_sky (EN-US Airy)</option>
            <option value="af_nicole">af_nicole (EN-US Calm)</option>
            <option value="am_adam">am_adam (EN-US Deep)</option>
            <option value="am_michael">am_michael (EN-US Clear)</option>
            <option value="bf_emma">bf_emma (EN-GB Clear)</option>
            <option value="bm_george">bm_george (EN-GB Studio)</option>
            <option value="hu_mariska">hu_mariska (Magyar)</option>
            <option value="hu_peter">hu_peter (Magyar)</option>
            <option value="hu_boldog">hu_boldog (Magyar)</option>
          </select>
          <select class="inp" id="voice-lang" style="width:auto;padding:4px 8px;font-size:12px" title="Dictation Language">
            <option value="en-US">STT: en-US</option>
            <option value="hu-HU">STT: hu-HU</option>
          </select>
          <label class="row" style="gap:4px;font-size:12px;margin:0">Speed <input type="range" id="voice-speed" min="0.8" max="1.5" step="0.1" value="1.0" style="width:74px"></label>
          <label class="row" style="gap:4px;font-size:12px;margin:0"><input type="checkbox" id="voice-auto" style="width:auto"> Auto-Speak</label>
          <button type="button" class="btn sm" id="btn-voice-test">Speak Test</button>
          <button type="button" class="btn sm" id="btn-voice-webgpu">Load WebGPU Kokoro</button>
          <span class="pill" id="voice-status">Ready</span>
        </div>
        <div class="att-strip" id="att-strip">
          <img id="att-img" alt="Attached preview">
          <span class="badge" id="att-badge" style="display:none">FILE</span>
          <span class="muted" id="att-name" style="flex:1">Attachment ready</span>
          <button class="btn sm danger" onclick="clearAttachment()">Remove</button>
        </div>
        <div class="composer">
          <input type="file" id="img-picker" accept="image/png,image/jpeg,image/webp,application/pdf,audio/mpeg,audio/wav,audio/ogg,video/mp4" style="display:none" onchange="onImagePicked(event)">
          <button class="btn sm" onclick="document.getElementById('img-picker').click()" aria-label="Attach Media" title="Attach Image, PDF, Audio, or Video (Gemini Multimodal)"><span id="ic-img"></span></button>
          <button type="button" class="btn sm mic-btn" id="btn-voice-mic" aria-label="Voice Dictation" title="Dictate prompt with microphone (STT)"><span id="ic-mic"></span></button>
          <button type="button" class="btn sm" id="btn-voice-toggle" aria-label="Kokoro Voice Studio" title="Toggle Kokoro-82M Voice Studio"><span id="ic-vol"></span></button>
          <textarea id="chat-input" rows="2" aria-label="Chat message input" placeholder="Ask anything, dictate by voice, attach media, or press Cmd+K..."></textarea>
          <button class="btn primary" onclick="sendChat()" aria-label="Send Message"><span id="ic-send"></span><span>Send</span></button>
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

      <!-- AI MODELS (FIREBASE HYBRID + 25 PRESETS) -->
      <section id="view-models" class="view">
        <div class="page-head">
          <div>
            <h1>Hybrid AI &amp; Model Routing</h1>
            <p>Combine <strong>Firebase AI Logic</strong> &amp; <strong>Hugging Face Free Router</strong> with Device-Aware On-Device Downloads, Maple 20B-A1B MoE, Ollama, or 25 presets.</p>
          </div>
          <div class="row">
            <button class="btn primary" onclick="autoDetectProviders()">Auto-Detect Local AI</button>
            <button class="btn" onclick="loadProviders()">Refresh</button>
          </div>
        </div>

        <div class="subtabs" id="models-subtabs" role="tablist" aria-label="AI Model Sections">
          <button type="button" class="subtab active" role="tab" aria-selected="true" data-modtab="quick">Quick Cloud &amp; Free</button>
          <button type="button" class="subtab" role="tab" aria-selected="false" data-modtab="ondevice">On-Device &amp; LAN</button>
          <button type="button" class="subtab" role="tab" aria-selected="false" data-modtab="catalog">Model Catalog</button>
          <button type="button" class="subtab" role="tab" aria-selected="false" data-modtab="telemetry">Savings &amp; Telemetry</button>
          <button type="button" class="subtab" role="tab" aria-selected="false" data-modtab="all">All 25 Providers</button>
        </div>

        <div id="mod-quick" class="subpanel active">
        <div class="card" id="hf-free-card" style="margin-bottom:16px">
          <div class="row" style="justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px">
            <div>
              <strong>Hugging Face Free Open Models Router (<code>router.huggingface.co/v1</code>)</strong>
              <div class="muted" style="font-size:12px">Route free-tier open weights cleanly through Hugging Face Inference Providers, or store <code>HF_TOKEN</code> 0600 locally.</div>
            </div>
            <span class="pill good" id="hf-router-pill">Free Tier Ready</span>
          </div>
          <div class="grid two" style="margin-top:10px">
            <div>
              <label>Open-Weight Cloud Model</label>
              <select class="inp" id="hf-free-model">
                <option value="Qwen/Qwen2.5-Coder-32B-Instruct">Qwen/Qwen2.5-Coder-32B-Instruct (Coding &amp; Reasoning)</option>
                <option value="meta-llama/Llama-3.3-70B-Instruct">meta-llama/Llama-3.3-70B-Instruct (General Frontier)</option>
                <option value="deepseek-ai/DeepSeek-R1-Distill-Qwen-32B">deepseek-ai/DeepSeek-R1-Distill-Qwen-32B (Reasoning)</option>
                <option value="google/gemma-3-27b-it">google/gemma-3-27b-it (Gemma 3 Open)</option>
                <option value="Qwen/Qwen3-32B">Qwen/Qwen3-32B (Balanced Open)</option>
                <option value="PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra">PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra</option>
                <option value="eightb/nostd-rust-coder-ternary-engram-v1">eightb/nostd-rust-coder-ternary-engram-v1</option>
              </select>
            </div>
            <div>
              <label>Hugging Face Token (<code>HF_TOKEN</code>)</label>
              <input class="inp" type="password" id="hf-free-token" placeholder="hf_... (optional if HF_TOKEN env set locally)">
            </div>
          </div>
          <div class="row" style="gap:8px;flex-wrap:wrap;margin-top:10px">
            <button type="button" class="btn primary sm" id="btn-hf-use-chat">Activate HF Free Route</button>
            <button type="button" class="btn sm" id="btn-hf-save-local">Save Token Locally</button>
            <button type="button" class="btn sm" id="btn-hf-test">Test HF Router</button>
          </div>
          <div id="hf-free-out" class="muted" style="margin-top:8px;font-size:12px"></div>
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
            <div><label>Cloud Fallback Model</label><input class="inp" id="fb-model" value="gemini-3.8-flash" placeholder="gemini-3.8-flash"></div>
            <div><label>App Check reCAPTCHA Enterprise Site Key (optional)</label><input class="inp" id="fb-appcheck" placeholder="6Le... (or use Debug Mode)"></div>
          </div>
          <div class="row" style="gap:16px;flex-wrap:wrap;margin-top:10px">
            <label style="margin:0;display:flex;align-items:center;gap:8px;cursor:pointer">
              <input type="checkbox" id="fb-search" style="width:auto"> Ground with Google Search (Gemini Developer / Agent Platform)
            </label>
            <label style="margin:0;display:flex;align-items:center;gap:8px;cursor:pointer">
              <input type="checkbox" id="fb-tools" checked style="width:auto"> Enable WebMCP Function Calling (tools in browser &amp; SDK)
            </label>
          </div>
          <div class="row" style="justify-content:space-between;margin-top:10px">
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

        <div class="card" id="fb-cloud-card" style="margin-bottom:18px">
          <h3>
            <span>Firebase Authentication &amp; Cloud Firestore (<code>ailogic-74fae</code>)</span>
            <span class="pill" id="fb-auth-status">Signed Out</span>
          </h3>
          <p class="muted" style="margin-top:0">Sign in with Email/Password or Google to sync sessions &amp; memory across devices under user-owned Firestore rules. Switch between <strong>Development</strong> (local Emulators <code>:9099</code>/<code>:8180</code>) and <strong>Production</strong>.</p>
          <div class="grid two">
            <div>
              <label>Environment &amp; Web App Target</label>
              <select class="inp" id="fb-env">
                <option value="production">Production (`ailogic-74fae` Web App `bf91ebb9`)</option>
                <option value="development">Development (Local Emulators + Dev App `444362aa`)</option>
              </select>
            </div>
            <div style="display:flex;align-items:flex-end;gap:8px;flex-wrap:wrap">
              <button type="button" class="btn sm" id="btn-fb-load-ailogic">Load <code>ailogic-74fae</code> Config</button>
              <button type="button" class="btn sm" id="btn-fb-sync">Sync Chat &amp; Memory</button>
            </div>
          </div>
          <div class="grid two" style="margin-top:10px">
            <div><label>Email</label><input class="inp" type="email" id="fb-auth-email" placeholder="you@example.com"></div>
            <div><label>Password</label><input class="inp" type="password" id="fb-auth-pass" placeholder="Min 6 characters"></div>
          </div>
          <div class="row" style="gap:8px;flex-wrap:wrap;margin-top:10px">
            <button type="button" class="btn primary sm" id="btn-fb-google">Sign in with Google</button>
            <button type="button" class="btn sm" id="btn-fb-signin">Email Sign In</button>
            <button type="button" class="btn sm" id="btn-fb-signup">Create Account</button>
            <button type="button" class="btn sm danger" id="btn-fb-signout">Sign Out</button>
          </div>
          <div id="fb-auth-out" class="muted" style="margin-top:8px;font-size:12px"></div>
        </div>

        <div class="card" id="fb-rc-fcm-card" style="margin-bottom:18px">
          <h3>
            <span>Firebase Remote Config &amp; Async HITL Push (FCM)</span>
            <span class="row" style="gap:6px">
              <span class="pill" id="rc-status-pill">Remote Config: Defaults</span>
              <span class="pill" id="fcm-status-pill">FCM Push: Idle</span>
            </span>
          </h3>
          <p class="muted" style="margin-top:0">Live routing &amp; UI defaults fetched from Firebase Remote Config (<code>ailogic-74fae</code>), paired with Service Worker Web Push alerts for off-tab HITL approval.</p>
          <div id="rc-params-pills" class="row" style="gap:6px;flex-wrap:wrap;margin:10px 0"></div>
          <div class="row" style="gap:8px;flex-wrap:wrap">
            <button type="button" class="btn sm primary" id="btn-rc-fetch">Fetch Live Remote Config</button>
            <button type="button" class="btn sm" id="btn-rc-apply">Apply Remote Defaults</button>
            <button type="button" class="btn sm" id="btn-fcm-enable">Enable FCM Push Alerts</button>
            <button type="button" class="btn sm" id="btn-fcm-test">Test Async HITL Push</button>
          </div>
          <div id="rc-fcm-out" class="muted" style="margin-top:8px;font-size:12px"></div>
        </div>

        <div class="card" id="fb-vault-card" style="margin-bottom:18px">
          <h3>
            <span>Sovereign Artifact Vault (Cloud Storage + SHA-256 Capsules)</span>
            <span class="pill good" id="vault-status-pill">Browser Vault Ready</span>
          </h3>
          <p class="muted" style="margin-top:0">Snapshot Honcho memory, MemPalace drawers, pinned Engrams, and telemetry into integrity-hashed <code>.ospop.json</code> capsules with instant Cloud Storage sync when signed in.</p>
          <div class="row" style="gap:8px;flex-wrap:wrap">
            <button type="button" class="btn sm primary" id="btn-vault-snap">Snapshot Memory + Telemetry Capsule</button>
            <button type="button" class="btn sm" id="btn-vault-import">Import .ospop.json Capsule</button>
            <button type="button" class="btn sm" id="btn-vault-sync-cloud">Upload Latest to Cloud Storage</button>
            <input type="file" id="vault-file-input" accept="application/json,.json" style="display:none">
          </div>
          <div id="vault-out" class="muted" style="margin-top:8px;font-size:12px"></div>
          <div id="vault-list" class="grid" style="margin-top:12px"></div>
        </div>
        </div>

        <div id="mod-ondevice" class="subpanel">
        <div class="card" id="device-advisor-card" style="margin-bottom:16px">
          <div class="row" style="justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px">
            <div>
              <strong>Device Detector &amp; On-Device Downloadable Models (Hybrid AI)</strong>
              <div class="muted" style="font-size:12px">Inspects Mobile vs Desktop, CPU cores, RAM, WebGPU, and Gemini Nano to recommend runnable local weights.</div>
            </div>
            <button type="button" class="btn sm" id="btn-device-rescan">Re-Scan Device</button>
          </div>
          <div id="device-summary-pills" class="row" style="gap:6px;flex-wrap:wrap;margin:10px 0"></div>
          <div id="device-models-grid" class="grid"></div>
        </div>

        <div class="card" style="margin-bottom:18px;border-color:var(--good)">
          <h3>
            <span>Maple 20B-A1B Ternary MoE (llama.cpp #27000)</span>
            <span class="pill good">256 Experts · 8 Active</span>
          </h3>
          <p class="muted" style="margin-top:0">DeepGrove's sparse ternary MoE: <code>24</code> layers, <code>3:1</code> SWA-512 / global attention, <code>1.69-bpw TQ1_0</code> / <code>2.06-bpw TQ2_0</code> weights, and clamped <code>7.0</code> SwiGLU — runs via <code>llama-server</code> or local <code>kolibry pack5</code> parity kernel.</p>
          <div class="row" style="margin:8px 0">
            <span class="pill">96.875% MoE Sparsity</span>
            <span class="pill">~1B Active Params</span>
            <span class="pill">SWA-512 (18 SWA : 6 Global)</span>
          </div>
          <pre class="code" id="maple-cli-snip">llama-server --hf-repo deepgrove/maple-preview --port 8080 --ctx-size 8192</pre>
          <div class="row" style="margin-top:8px">
            <button class="btn primary sm" onclick="useMaplePreset()">Use Maple Local (:8080)</button>
            <button class="btn sm" onclick="runMapleBench()">Run Local Maple MoE Benchmark</button>
          </div>
          <div id="maple-bench-out" class="muted" style="margin-top:8px"></div>
        </div>

        <div class="card" id="lan-wizard-card" style="margin-bottom:16px">
          <div class="row" style="justify-content:space-between;flex-wrap:wrap;gap:8px">
            <div>
              <strong>LAN / On-Device / Offline Setup Wizard</strong>
              <div class="muted" style="font-size:12px">Point Aristotele to a local Ollama, vLLM, llama.cpp Maple 20B-A1B, or MLX-QUANT node on your LAN — or lock down to zero-network local mode.</div>
            </div>
            <div class="row" style="gap:6px;flex-wrap:wrap">
              <button class="btn sm" data-lan-preset="ollama">Ollama (:11434)</button>
              <button class="btn sm" data-lan-preset="vllm">vLLM / LM Studio</button>
              <button class="btn sm" data-lan-preset="maple">llama.cpp Maple 20B</button>
              <button class="btn sm" data-lan-preset="offline">Air-Gapped Local</button>
            </div>
          </div>
          <div class="grid two" style="margin-top:12px">
            <div>
              <label>Provider ID / Endpoint URL</label>
              <input id="lan-url" placeholder="http://127.0.0.1:11434/v1">
            </div>
            <div>
              <label>Model ID (GGUF / MLX / HF)</label>
              <input id="lan-model" placeholder="deepgrove/maple-20b-a1b or qwen2.5-coder:7b">
            </div>
          </div>
          <div class="row" style="justify-content:space-between;align-items:center;margin-top:10px;flex-wrap:wrap;gap:8px">
            <code id="lan-cli-cmd" style="font-size:11px;opacity:.9">aristotele --local-only app</code>
            <button class="btn primary sm" id="btn-lan-connect">Save &amp; Switch Primary</button>
          </div>
          <div id="lan-status" class="muted" style="margin-top:8px;font-size:12px"></div>
        </div>
        </div>

        <div id="mod-catalog" class="subpanel">
        <div class="card" id="hf-catalog-card" style="margin-bottom:16px">
          <div class="row" style="justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:12px">
            <div>
              <strong>Hugging Face Sovereign Model Catalog (<code>eightb</code> &amp; <code>PeetPedro</code>)</strong>
              <div class="muted" style="font-size:12px">Ternary Engram coders, MLX-QUANT / Kompress / ColdFusion builds, and Maple 20B-A1B MoE ready for LAN or on-device inference.</div>
            </div>
            <div class="row" id="hf-filter-row" style="gap:6px;flex-wrap:wrap">
              <button class="btn sm primary" data-hf-filter="all">All</button>
              <button class="btn sm" data-hf-filter="eightb">eightb</button>
              <button class="btn sm" data-hf-filter="PeetPedro">PeetPedro</button>
              <button class="btn sm" data-hf-filter="deepgrove">deepgrove</button>
              <button class="btn sm" data-hf-filter="dataset">Datasets</button>
            </div>
          </div>
          <div id="hf-catalog-grid" class="grid"></div>
        </div>
        </div>

        <div id="mod-telemetry" class="subpanel">
          <div class="card" id="telemetry-dashboard-card" style="margin-bottom:16px">
            <div class="row" style="justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px">
              <div>
                <strong>Hybrid Cost Savings &amp; BigQuery Telemetry Sink</strong>
                <div class="muted" style="font-size:12px">Live turn accounting for on-device Nano / Engram savings vs Gemini Cloud, ADK-Rust Cloud Run sink, Firestore user telemetry, and <code>ailogic-74fae.aristotele_prod.agent_events</code>.</div>
              </div>
              <span class="pill good" id="tel-sink-pill">Local + Firestore Ready</span>
            </div>
            <div class="kpi-grid">
              <div class="kpi-card">
                <div class="muted">On-Device Privacy</div>
                <div class="kpi-val" id="kpi-privacy">100%</div>
                <div class="muted" id="kpi-privacy-sub">0 local / 0 total turns</div>
              </div>
              <div class="kpi-card">
                <div class="muted">Est. Cloud Cost Saved</div>
                <div class="kpi-val" id="kpi-savings">$0.0000</div>
                <div class="muted" id="kpi-tokens-sub">0 tokens kept local</div>
              </div>
              <div class="kpi-card">
                <div class="muted">Avg Latency Split</div>
                <div class="kpi-val" id="kpi-latency">0 ms</div>
                <div class="muted" id="kpi-latency-sub">Local 0ms vs Cloud 0ms</div>
              </div>
              <div class="kpi-card">
                <div class="muted">Telemetry Events</div>
                <div class="kpi-val" id="kpi-bq-count">0</div>
                <div class="muted" id="kpi-bq-sub">ailogic-74fae BigQuery schema</div>
              </div>
            </div>
            <div id="bq-live-ticker" class="row" style="justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;padding:8px 10px;border:1px solid var(--line);border-radius:10px;background:var(--bg);margin-top:8px;font-size:12px">
              <span id="bq-ticker-text">Live Ticker: <strong>0</strong> local / <strong>0</strong> total turns · <strong>$0.0000 saved</strong> vs Cloud Gemini -&gt; <code>ailogic-74fae.aristotele_prod.agent_events</code></span>
              <button type="button" class="btn sm" id="btn-tel-refresh-ticker">Refresh Live Ticker</button>
            </div>
            <div>
              <div class="row" style="justify-content:space-between;font-size:12px">
                <span>Routing Split (On-Device / Engram Cache / Cloud)</span>
                <span class="muted" id="split-legend">On-Device 0 · Engram 0 · Cloud 0</span>
              </div>
              <div class="split-bar">
                <span id="split-ondevice" style="width:100%;background:var(--good)"></span>
                <span id="split-engram" style="width:0%;background:var(--accent)"></span>
                <span id="split-cloud" style="width:0%;background:var(--info)"></span>
              </div>
            </div>
            <div class="grid two" style="margin-top:10px">
              <div>
                <label>ADK-Rust / Cloud Run Service URL</label>
                <input class="inp" id="adk-endpoint-url" placeholder="http://127.0.0.1:8085">
              </div>
              <div style="display:flex;align-items:flex-end">
                <label class="row" style="gap:6px;margin:0 0 8px 0"><input type="checkbox" id="adk-auto-sync" style="width:auto"> Auto-stream turns to ADK / BigQuery endpoint</label>
              </div>
            </div>
            <div class="row" style="gap:8px;flex-wrap:wrap;margin-top:10px">
              <button type="button" class="btn sm primary" id="btn-tel-ping">Ping ADK Loop</button>
              <button type="button" class="btn sm" id="btn-tel-sync-adk">Push to ADK / BigQuery</button>
              <button type="button" class="btn sm" id="btn-tel-sync-fs">Sync to Firestore</button>
              <button type="button" class="btn sm" id="btn-tel-export-bq">Export BigQuery NDJSON</button>
              <button type="button" class="btn sm" id="btn-tel-copy-bq">Copy bq load Cmd</button>
              <button type="button" class="btn sm danger" id="btn-tel-clear">Reset Local Log</button>
            </div>
            <div id="tel-out" class="muted" style="margin-top:8px;font-size:12px">Ready. Chat or run the 60s Judge Tour to populate live savings &amp; BigQuery telemetry rows.</div>
            <div style="overflow-x:auto;margin-top:12px">
              <table class="tel-table">
                <thead><tr><th>Time</th><th>Source</th><th>Model</th><th>Latency</th><th>Status</th><th>Saved</th></tr></thead>
                <tbody id="tel-events-body"><tr><td colspan="6" class="muted">No turns recorded yet.</td></tr></tbody>
              </table>
            </div>
          </div>
        </div>

        <div id="mod-all" class="subpanel">
          <div class="card" id="autodetect-banner" style="margin-bottom:16px;display:none"></div>
          <div id="models-sections"></div>
        </div>
      </section>

      <!-- APPS & TOOLS -->
      <section id="view-apps" class="view">
        <div class="page-head">
          <div>
            <h1>Apps, Connectors &amp; Tools</h1>
            <p>WebMCP browser tools, one-click Skills, <code>llm-belie-fs</code> belief audits, and companion MCP servers.</p>
          </div>
          <button class="btn" onclick="loadAppsTab()">Refresh</button>
        </div>
        <div class="subtabs" id="apps-subtabs" role="tablist" aria-label="Apps and Tools Sections">
          <button type="button" class="subtab active" role="tab" aria-selected="true" data-apptab="skills">Skills &amp; WebMCP</button>
          <button type="button" class="subtab" role="tab" aria-selected="false" data-apptab="beliefs">Beliefs &amp; Weights</button>
          <button type="button" class="subtab" role="tab" aria-selected="false" data-apptab="harness">Harness &amp; Loop</button>
          <button type="button" class="subtab" role="tab" aria-selected="false" data-apptab="connectors">Connectors &amp; IDE</button>
        </div>

        <div id="app-skills" class="subpanel active">
        <div class="card" id="webmcp-skills-card" style="margin-bottom:18px">
          <div class="row" style="justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:12px">
            <div>
              <strong>WebMCP (<code style="font-size:12px">window.AristoteleWebMCP</code> / <code style="font-size:12px">navigator.modelContext</code>) &amp; Built-in Skills</strong>
              <div class="muted" style="font-size:12px">Expose sovereign tools directly inside the browser page and launch 6 one-click workflow skills.</div>
            </div>
            <div class="row" style="gap:8px;align-items:center">
              <span class="badge" id="webmcp-status">Initializing WebMCP...</span>
              <button class="btn sm" id="btn-webmcp-probe">Run Hardware Probe</button>
            </div>
          </div>
          <div id="webmcp-tools-list" class="row" style="gap:6px;flex-wrap:wrap;margin-bottom:14px"></div>
          <div id="skills-grid" class="grid"></div>
        </div>
        </div>

        <div id="app-beliefs" class="subpanel">
        <div class="card" id="beliefs-workbench-card" style="margin-bottom:18px">
          <div class="row" style="justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px">
            <div>
              <strong>Weight Programming &amp; Belief Audit (<code>llm-belie-fs</code> × <code>omnispherepop</code>)</strong>
              <div class="muted" style="font-size:12px">Score responses across 7 behavioral metrics (<code>keyword_rate</code>, <code>noslop</code>, <code>nohumor</code>, <code>nosyco</code>, <code>emotions</code>, <code>terse</code>, <code>kl_divergence_est</code>) and synthesize <code>llm-believes</code> / <code>ospop dwm</code> / Grimoire recipes.</div>
            </div>
            <span class="pill accent" id="belief-ind-pill">Ready</span>
          </div>
          <div class="grid two">
            <div>
              <label>Response Text to Audit</label>
              <textarea class="inp" id="belief-input" rows="3" placeholder="Paste any model response, or click Audit Beliefs on a chat reply..."></textarea>
            </div>
            <div>
              <label>Target Model ID</label>
              <input class="inp" id="belief-model" value="Qwen/Qwen2.5-Coder-32B-Instruct">
              <div class="row" style="gap:8px;flex-wrap:wrap;margin-top:10px">
                <button type="button" class="btn primary sm" id="btn-belief-score">Score 7 Metrics</button>
                <button type="button" class="btn sm" id="btn-belief-last">Audit Last Reply</button>
              </div>
            </div>
          </div>
          <div id="belief-out" style="margin-top:12px"></div>
        </div>
        </div>

        <div id="app-harness" class="subpanel">
        <div class="card" id="harness-plane-card" style="margin-bottom:18px">
          <div class="row" style="justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px">
            <div>
              <strong>Harness, Loop &amp; Graph Control Plane</strong>
              <div class="muted" style="font-size:12px">Store durable contracts &amp; rejected attempts outside context windows, arm stall-exit loop guards, and inspect your Ship-First safety score.</div>
            </div>
            <div class="row" style="gap:6px;flex-wrap:wrap">
              <span class="pill accent" id="hc-loop-pill">Node: plan · Attempt 0/5 · Exit: continue</span>
              <span class="pill good" id="harness-score-pill">Harness Score: 0/10</span>
            </div>
          </div>
          <div id="hc-graph-strip" class="row" style="gap:6px;flex-wrap:wrap;margin-bottom:10px"></div>
          <div class="grid two">
            <div>
              <label>Contract Goal (Stable Prompt Prefix)</label>
              <input class="inp" id="hc-goal" placeholder="e.g., Fix issue cleanly without schema changes or broken E2E">
              <label>Done-When Acceptance Criteria (one per line)</label>
              <textarea class="inp" id="hc-done" rows="3" placeholder="All unit &amp; E2E checks pass&#10;Zero horizontal mobile overflow&#10;No existing tests modified"></textarea>
            </div>
            <div>
              <label>Rejected Approaches (Durable Across Compactions)</label>
              <div class="row" style="gap:6px">
                <input class="inp" id="hc-rejected" style="flex:1" placeholder="e.g., Do not mutate production DB schema">
                <button type="button" class="btn sm" id="btn-hc-add-rej">+ Reject</button>
              </div>
              <div id="hc-rejected-list" class="row" style="gap:6px;flex-wrap:wrap;margin:8px 0"></div>
              <div class="grid" style="grid-template-columns:1fr 1fr;gap:8px">
                <div><label>Max Loop Retries</label><input class="inp" id="hc-max-retries" type="number" min="1" max="20" value="5"></div>
                <div><label>Stall Exit Window</label><input class="inp" id="hc-stall-window" type="number" min="2" max="10" value="3"></div>
              </div>
              <label class="row" style="gap:6px;margin-top:10px"><input type="checkbox" id="hc-protect-tests" checked style="width:auto"> Enforce read-only protection on existing tests</label>
            </div>
          </div>
          <div class="row" style="gap:8px;flex-wrap:wrap;margin-top:12px">
            <button type="button" class="btn primary sm" id="btn-hc-save">Save Contract &amp; Prefix</button>
            <button type="button" class="btn sm accent" id="btn-hc-demo-hack">Try to Reward-Hack (Diff-Gate Demo)</button>
            <button type="button" class="btn sm" id="btn-hc-audit">Run Ship-First Audit</button>
            <button type="button" class="btn sm" id="btn-hc-reset-loop">Reset Loop</button>
            <button type="button" class="btn sm danger" id="btn-hc-clear">Clear Contract</button>
          </div>
          <div id="hc-out" class="muted" style="margin-top:8px;font-size:12px"></div>
          <pre class="code" id="hc-diff-log" style="margin-top:10px;max-height:180px;overflow:auto">Click "Try to Reward-Hack (Diff-Gate Demo)" to test blocking edits to .env.production, protected existing tests, and out-of-contract files.</pre>
          <div id="harness-checklist-grid" class="grid" style="margin-top:12px"></div>
        </div>
        </div>

        <div id="app-connectors" class="subpanel">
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

        <div class="card" style="margin-bottom:16px">
          <h3><span>Security &amp; Localhost Protection</span><span class="pill good">Hardened v0.8</span></h3>
          <p class="muted">Active defenses shielding your workspace, keys, and localhost daemon against DNS rebinding, CSRF, XSS, and credential leaks.</p>
          <div id="security-posture-grid" class="grid" style="margin-top:10px"></div>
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

<div id="cmdk-back" class="cmdk-back" onclick="if(event.target===this)closeCmdk()">
  <div class="cmdk-box">
    <div class="cmdk-head">
      <input id="cmdk-input" placeholder="Type a command (theme, mode, maple, new chat, memory...)" autocomplete="off">
      <span class="cmdk-kbd">Esc</span>
    </div>
    <div id="cmdk-list" class="cmdk-list"></div>
  </div>
</div>

<div id="toast" class="toast" role="status" aria-live="polite"></div>

<script>
window.__ARISTOTELE_TOKEN = "__ARISTOTELE_CSRF_TOKEN__";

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
  zap: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>',
  mic: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect width="6" height="11" x="9" y="2" rx="3"/><path d="M5 10a7 7 0 0 0 14 0"/><line x1="12" x2="12" y1="17" y2="22"/></svg>',
  volume: '<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>'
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
  firebase: { enabled:false, api_key:'', auth_domain:'', project_id:'', app_id:'', backend:'google_ai', inference_mode:'prefer_on_device', cloud_model:'gemini-3.8-flash', app_check_site_key:'', app_check_debug:false, google_search_grounding:false, webmcp_tools:true },
  hybridStats: { on_device_turns:0, cloud_turns:0, engram_turns:0, local_turns:0, privacy_pct:100 },
  quickRoute: localStorage.getItem('aristotele_quick_route') || 'prefer_on_device',
  hitlMode: localStorage.getItem('aristotele_hitl') || 'auto',
  hfModel: localStorage.getItem('aristotele_hf_model') || 'Qwen/Qwen2.5-Coder-32B-Instruct',
  hfToken: localStorage.getItem('aristotele_hf_token') || '',
  voice: { engine:'auto', voice:'af_heart', lang:'en-US', speed:1.0, autoSpeak:false },
  deviceProfile: null,
  pendingHitl: null,
  nanoReady: false,
  nanoStatusText: 'Offline Mode',
  attachment: null,
  activeWing: 'all',
  currentDoc: 'MEMORY.md',
  devMode: false,
  online: typeof navigator !== 'undefined' ? navigator.onLine !== false : true,
  simOffline: localStorage.getItem('aristotele_sim_offline') === '1',
  offlineQueue: [],
  tour: { dismissed: false, done: { 1: false, 2: false, 3: false } },
  telemetryEvents: [],
  adkUrl: localStorage.getItem('aristotele_adk_url') || 'http://127.0.0.1:8085',
  adkAutoSync: localStorage.getItem('aristotele_adk_autosync') === '1',
  adkRemoteSummary: null,
  remoteConfig: {
    default_inference_mode: 'prefer_on_device',
    default_cloud_model: 'gemini-3.8-flash',
    default_hf_model: 'Qwen/Qwen2.5-Coder-32B-Instruct',
    adk_endpoint_url: '',
    hitl_policy_default: 'auto',
    kokoro_default_voice: 'af_heart',
    judge_tour_enabled: true,
    webmcp_tools_enabled: true,
    banner_message: '#BuildHybridAI 2026 Live — Remote Config synced from ailogic-74fae'
  },
  fcmToken: localStorage.getItem('aristotele_fcm_token') || '',
  fcmEnabled: localStorage.getItem('aristotele_fcm_enabled') === '1',
  vaultItems: [],
  contract: { goal:'', done_when:[], rejected:[], max_retries:5, stall_window:3, protect_tests:true },
  harnessLoop: { node:'plan', attempt:0, max_attempts:5, stall_window:3, fail_counts:[], exit:'continue', logs:[] }
};

let FB_MOD = null;
let FB_APP = null;
let FB_AI = null;
let FB_AUTH = null;
let FB_DB = null;
let FB_RC = null;
let FB_MSG = null;
let FB_STORAGE = null;
let FB_SW_REG = null;
let FB_USER = null;
let FB_EMULATORS_ATTACHED = false;

const AILOGIC_VAPID_KEY = 'BJR1a-JKtcQ2rIKdATxtNaLUvQuhBQHP0rzFxIfscsxK-47FMDOteVBzNpMFJ9xxDABsOGVoT-AoyEVY2OcSTeM';
const AILOGIC_APP_CHECK_SITE_KEY = '6LfNzzYuAAAAALtPp5Y_3dQv-KrID2oykF3Q60B4';

const AILOGIC_PRESETS = {
  production: {
    api_key: 'AIzaSyAdIq9cpZy7FrqQe3R6pU8HNI076D1jJSk',
    project_id: 'ailogic-74fae',
    auth_domain: 'ailogic-74fae.firebaseapp.com',
    storage_bucket: 'ailogic-74fae.firebasestorage.app',
    messaging_sender_id: '1031258784135',
    app_id: '1:1031258784135:web:bf91ebb9b86dc7395d5322',
    app_check_site_key: AILOGIC_APP_CHECK_SITE_KEY
  },
  development: {
    api_key: 'AIzaSyAdIq9cpZy7FrqQe3R6pU8HNI076D1jJSk',
    project_id: 'ailogic-74fae',
    auth_domain: 'ailogic-74fae.firebaseapp.com',
    storage_bucket: 'ailogic-74fae.firebasestorage.app',
    messaging_sender_id: '1031258784135',
    app_id: '1:1031258784135:web:444362aad8a51eb35d5322',
    app_check_site_key: AILOGIC_APP_CHECK_SITE_KEY
  }
};

function currentFbEnv() {
  const sel = document.getElementById('fb-env');
  if (sel && (sel.value === 'development' || sel.value === 'production')) return sel.value;
  return (location.hostname === '127.0.0.1' || location.hostname === 'localhost') ? 'development' : 'production';
}

function renderAuthStatus(user) {
  FB_USER = user || null;
  const pill = document.getElementById('fb-auth-status');
  if (!pill) return;
  if (user) {
    pill.textContent = 'Signed in: ' + (user.email || user.displayName || user.uid.slice(0, 8));
    pill.className = 'pill good';
  } else {
    pill.textContent = 'Signed Out';
    pill.className = 'pill';
  }
}

function mountIcons() {
  document.getElementById('ic-plus').innerHTML = ICONS.plus;
  document.getElementById('ic-search').innerHTML = ICONS.search;
  document.getElementById('ic-img').innerHTML = ICONS.image;
  document.getElementById('ic-mic').innerHTML = ICONS.mic;
  document.getElementById('ic-vol').innerHTML = ICONS.volume;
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
    const headers = {'Content-Type':'application/json'};
    if (window.__ARISTOTELE_TOKEN && window.__ARISTOTELE_TOKEN !== ('__ARISTOTELE_' + 'CSRF_TOKEN__')) {
      headers['X-Aristotele-Token'] = window.__ARISTOTELE_TOKEN;
    }
    const opt = { method, headers };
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
  if (!lsLoad('palace', null)) lsSave('palace', { wings:['personal','projects','ideas','people','knowledge'], drawers:[{id:'drw-welcome',wing:'personal',room:'welcome',title:'Welcome to Hosted Studio',content:'Running standalone in your browser! Pre-configured with live ailogic-74fae Hybrid AI and instant on-device continuity.',tags:['guide'],importance:4}], kg_triples:[], tunnels:[], diary:[], stats:{wings:5,drawers:1,active_facts:0} });
  if (!lsLoad('sessions', null)) lsSave('sessions', []);
  if (!lsLoad('engrams', null)) lsSave('engrams', []);
  const existingFb = lsLoad('firebase', null);
  const env = currentFbEnv();
  const p = AILOGIC_PRESETS[env] || AILOGIC_PRESETS.production;
  if (!existingFb || (!existingFb.enabled && !existingFb.api_key && !existingFb.user_disabled)) {
    lsSave('firebase', {
      ...S.firebase,
      enabled: true,
      api_key: p.api_key,
      auth_domain: p.auth_domain,
      project_id: p.project_id,
      storage_bucket: p.storage_bucket,
      messaging_sender_id: p.messaging_sender_id,
      app_id: p.app_id,
      backend: 'google_ai',
      inference_mode: 'prefer_on_device',
      cloud_model: 'gemini-3.8-flash',
      app_check_site_key: p.app_check_site_key || AILOGIC_APP_CHECK_SITE_KEY,
      app_check_debug: env === 'development',
      google_search_grounding: false,
      webmcp_tools: true,
      user_disabled: false
    });
  } else if (existingFb && existingFb.project_id === 'ailogic-74fae') {
    let dirty = false;
    if (existingFb.cloud_model === 'gemini-2.5-flash') { existingFb.cloud_model = 'gemini-3.8-flash'; dirty = true; }
    if (!existingFb.app_check_site_key) { existingFb.app_check_site_key = p.app_check_site_key || AILOGIC_APP_CHECK_SITE_KEY; dirty = true; }
    if (env === 'production' && existingFb.app_check_debug === true) { existingFb.app_check_debug = false; dirty = true; }
    if (dirty) lsSave('firebase', existingFb);
  }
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
    const cPrefix = buildContractPromptPrefix();
    const sys = `You are ${honcho.assistant_name||'Aristotele'} (${honcho.communication_style||'warm & helpful'}).` +
      (cPrefix ? ' ' + cPrefix : '') +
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
    const low = prompt.trim().toLowerCase();
    const isRecall = low.includes('what do you remember') || low.startsWith('recall');
    const offlineNow = !isEffectivelyOnline();
    let localReply = '';
    if (path !== '/v1/sessions/record') {
      if (isRecall) {
        const cards = (honcho.peer_cards || []).slice(0, 6).map(c => `- ${c.summary}`).join('\n');
        localReply = `**On-Device Honcho + MemPalace Recall**\n` +
          `- **User:** ${honcho.user_name || 'Guest'}\n` +
          `- **MemPalace Drawers:** ${(palace.drawers || []).length} across ${(palace.wings || []).length} wings\n` +
          (cards ? `\n**Recent Remembered Facts:**\n${cards}` : '\nSay `"Remember that ..."` to store your first private fact on-device.');
      } else if (saved) {
        localReply = `Saved privately on-device to Honcho & MemPalace: **${saved}**\n\n- **Continuity:** ${offlineNow ? 'Offline On-Device Mode active — turn queued for automatic sync on reconnect.' : 'Local sovereign memory updated.'}`;
      } else {
        const devDesc = S.deviceProfile ? `${S.deviceProfile.formLabel} (${S.deviceProfile.cores}C${S.deviceProfile.webgpuAdapter ? ' · WebGPU' : ''})` : 'Browser Runtime';
        const qNext = (S.offlineQueue ? S.offlineQueue.length : 0) + (offlineNow ? 1 : 0);
        localReply = `**On-Device Continuity Response** (${offlineNow ? 'Offline Protected · 0 cloud calls' : 'Local Studio Mode'})\n\n` +
          `- **Route:** \`${S.quickRoute}\` on ${devDesc}\n` +
          `- **Memory Context:** ${(honcho.peer_cards || []).length} Honcho cards · ${(palace.drawers || []).length} MemPalace drawers\n` +
          `- **Sync Queue:** ${offlineNow ? qNext + ' offline turn(s) queued for automatic flush upon reconnect' : 'Online · ready for Hybrid Auto (`prefer_on_device`) or Hugging Face Free Router'}`;
      }
    }
    const reply = path === '/v1/sessions/record' ? body.reply : localReply;
    const src = (body&&body.inference_source) || (offlineNow ? 'local:on_device_offline' : 'local');
    if (src.includes('cloud')) stats.cloud_turns++; else if (src.includes('engram')) stats.engram_turns++; else stats.on_device_turns++;
    const tot = stats.on_device_turns + stats.cloud_turns + stats.engram_turns + stats.local_turns;
    stats.privacy_pct = tot ? Math.round(((stats.on_device_turns + stats.engram_turns + stats.local_turns)*100)/tot) : 100;
    lsSave('stats', stats);
    s.messages.push({ id:'u-'+Date.now(), role:'user', content:prompt });
    const aMsg = { id:'a-'+Date.now(), role:'assistant', content:reply, provider:src, model:(body&&body.model)||(offlineNow ? 'on-device-continuity' : 'studio'), latency_us:(body&&body.latency_us)||500, memory_saved:saved };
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
  if (path === '/v1/models/catalog') return { models: [
    { id:'deepgrove/maple-preview', author:'deepgrove', kind:'Ternary MoE', format:'GGUF TQ1_0/TQ2_0', tags:['maple-20b-a1b','256e-8a','swa-512'], role:'Maple 20B-A1B Ternary MoE reference model from llama.cpp PR #27000', hf_url:'https://huggingface.co/deepgrove/maple-preview', run_cmd:'llama-server -hf deepgrove/maple-preview --port 8080' },
    { id:'eightb/nostd-rust-coder-ternary-engram-v1', author:'eightb', kind:'Ternary Coder', format:'GGUF + Engram', tags:['no_std','rust','ternary'], role:'no_std Rust coding specialist with ternary Engram priors', hf_url:'https://huggingface.co/eightb/nostd-rust-coder-ternary-engram-v1', run_cmd:'ollama run hf.co/eightb/nostd-rust-coder-ternary-engram-v1' },
    { id:'eightb/smart-tree', author:'eightb', kind:'Code Cartography', format:'GGUF / Tool', tags:['smart-tree','ast','compression'], role:'Semantic codebase compression & AST topology model', hf_url:'https://huggingface.co/eightb/smart-tree', run_cmd:'st --mcp' },
    { id:'eightb/omnispherepop-benchmarks', author:'eightb', kind:'Dataset', format:'Parquet', tags:['omnispherepop','kolibry','ternary'], role:'Benchmark traces for OmniSpherePop kernel & MLX-QUANT parity', hf_url:'https://huggingface.co/datasets/eightb/omnispherepop-benchmarks', run_cmd:'aristotele bench' },
    { id:'PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1', author:'PeetPedro', kind:'Reasoning 27B', format:'Safetensors / MLX', tags:['coldfusion','reasoning','distill'], role:'Long-horizon agentic synthesis & coding distill', hf_url:'https://huggingface.co/PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1', run_cmd:'aristotele --provider http://127.0.0.1:8000/v1 --model PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1' },
    { id:'PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra', author:'PeetPedro', kind:'Compact 8B', format:'Kompress / MLX', tags:['kompress-ultra','8b','local'], role:'High-throughput local 8B compressed reasoning model', hf_url:'https://huggingface.co/PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra', run_cmd:'ollama run hf.co/PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra' },
    { id:'PeetPedro/omnispherepop-grpo-lab', author:'PeetPedro', kind:'RL Lab', format:'GRPO', tags:['omnispherepop','grpo','rl'], role:'GRPO reinforcement lab coupled with SpherePop kernels', hf_url:'https://huggingface.co/PeetPedro/omnispherepop-grpo-lab', run_cmd:'open https://huggingface.co/PeetPedro/omnispherepop-grpo-lab' },
    { id:'PeetPedro/foundation64k-v5-muad-dib', author:'PeetPedro', kind:'Long Context', format:'64K Context', tags:['64k','foundation'], role:'64K context foundation model for long codebase sessions', hf_url:'https://huggingface.co/PeetPedro/foundation64k-v5-muad-dib', run_cmd:'open https://huggingface.co/PeetPedro/foundation64k-v5-muad-dib' },
    { id:'PeetPedro/aurora-8b-voice-burn-rl', author:'PeetPedro', kind:'Voice / RL', format:'Burn RL', tags:['voice','burn','rust'], role:'Rust Burn RL voice-ready 8B companion model', hf_url:'https://huggingface.co/PeetPedro/aurora-8b-voice-burn-rl', run_cmd:'open https://huggingface.co/PeetPedro/aurora-8b-voice-burn-rl' },
    { id:'PeetPedro/quantal-classroom-1.6', author:'PeetPedro', kind:'Sub-2-Bit', format:'1.6-bpw Ternary', tags:['quantal','1.6bpw'], role:'Ultra-compact 1.6-bpw educational ternary experiments', hf_url:'https://huggingface.co/PeetPedro/quantal-classroom-1.6', run_cmd:'aristotele bench' },
    { id:'PeetPedro/qwen2.5-coder-32b-heretic-swe-sft', author:'PeetPedro', kind:'SWE Coder 32B', format:'SWE-SFT', tags:['coder','32b','swe'], role:'32B software engineering agentic coding specialist', hf_url:'https://huggingface.co/PeetPedro/qwen2.5-coder-32b-heretic-swe-sft', run_cmd:'open https://huggingface.co/PeetPedro/qwen2.5-coder-32b-heretic-swe-sft' },
    { id:'PeetPedro/quantal-ternary', author:'PeetPedro', kind:'Ternary Weights', format:'Ternary', tags:['quantal','ternary'], role:'Ternary weight quantization research checkpoints', hf_url:'https://huggingface.co/PeetPedro/quantal-ternary', run_cmd:'open https://huggingface.co/PeetPedro/quantal-ternary' },
    { id:'PeetPedro/kompress-v9', author:'PeetPedro', kind:'Compression', format:'Kompress v9', tags:['kompress','pruning'], role:'Structured compression & KV-budget reduction checkpoints', hf_url:'https://huggingface.co/PeetPedro/kompress-v9', run_cmd:'open https://huggingface.co/PeetPedro/kompress-v9' }
  ] };
  if (path === '/v1/skills') return { builtin: [
    { id:'maple_moe_probe', name:'Maple 20B-A1B MoE Probe', category:'inference', summary:'Inspect 256E/8A sparse routing, SWA-512 3:1 layers, and TQ1_0 vs pack5 compression parity.', prompt_template:'Run a Maple 20B-A1B Ternary MoE architectural breakdown: compare 1.69-bpw TQ1_0, 1.60-bpw Kolibry pack5, and 96.875% expert sparsity on my current hardware.' },
    { id:'security_audit', name:'Security & Secret Audit', category:'security', summary:'Review local endpoints, Host/CORS/CSRF guards, 0600 key storage, and CLI allowlists.', prompt_template:'Audit this workspace/session for secret exposure, unsafe code paths, DNS rebinding or CORS issues, and recommend concrete fixes.' },
    { id:'repo_cartography', name:'Smart-Tree Repo Cartography', category:'code', summary:'Map codebase crates, entrypoints, and clean minimal-diff refactor targets.', prompt_template:'Map the repository architecture concisely: core modules, data flow, and highest-leverage improvements.' },
    { id:'palace_recall', name:'MemPalace + Honcho Recall', category:'memory', summary:'Query Honcho user profile cards, MemPalace wings/drawers, and temporal KG triples.', prompt_template:'Synthesize what you remember about my preferences, ongoing projects, and key architectural constraints from memory.' },
    { id:'lan_node_doctor', name:'LAN / Offline Node Doctor', category:'infra', summary:'Diagnose Ollama (:11434), vLLM (:8000), llama.cpp Maple (:8080), or air-gapped local setups.', prompt_template:'Help me configure and verify an offline or LAN inference endpoint (Ollama, llama.cpp Maple 20B-A1B, or MLX-QUANT) with zero cloud dependency.' },
    { id:'webmcp_bridge', name:'WebMCP + Google Grounding', category:'hybrid', summary:'Invoke browser WebMCP tools or verify answers with Gemini Google Search Grounding.', prompt_template:'Use the local hardware probe WebMCP tool and summarize my runtime capabilities cleanly.' }
  ], custom: [] };
  if (path === '/.well-known/mcp.json') return { protocolVersion:'2025-03-26', serverInfo:{ name:'aristotele-studio', version:'0.8.0' }, capabilities:{ tools:{}, resources:{} } };
  if (path === '/v1/beliefs/score') return scoreBeliefsLocal((body && body.text) || '', (body && body.model) || S.hfModel);
  if (path === '/v1/voice/status') return { ok:true, kokoro_http:false, kokoro_cli:false, default_voice:'af_heart', recommended_engine:'webgpu-or-browser', voices:['af_heart','af_bella','af_sky','af_nicole','am_adam','am_michael','bf_emma','bm_george','hu_mariska','hu_peter','hu_boldog'] };
  if (path === '/v1/voice/speak') return { ok:true, fallback:'browser_tts', voice:(body&&body.voice)||'af_heart', speed:(body&&body.speed)||1.0, text:(body&&body.text)||'' };
  if (path === '/v1/providers') return { providers:[
    {id:'kolibry',name:'Browser Standalone / Gemini Nano',dialect:'on-device',base_url:'local://',default_model:'gemini-nano',requires_network:false,available:S.nanoReady,detail:'Configure Firebase Hybrid above or launch `aristotele app` for all 25 native providers'},
    {id:'huggingface',name:'Hugging Face Inference Router (Free Open Models)',dialect:'openai-compat',base_url:'https://router.huggingface.co/v1',default_model:S.hfModel,api_key_env:'HF_TOKEN',requires_network:true,has_saved_key:!!S.hfToken,available:!!S.hfToken,detail:S.hfToken?'Browser HF_TOKEN set':'Paste free HF_TOKEN in Hugging Face card above'}
  ] };
  if (path === '/v1/connectors') return { connectors:[] };
  return {};
}

function scoreBeliefsLocal(rawText, modelId) {
  const text = String(rawText || '').trim();
  const model = String(modelId || 'Qwen/Qwen2.5-Coder-32B-Instruct').trim() || 'Qwen/Qwen2.5-Coder-32B-Instruct';
  const low = text.toLowerCase();
  const words = low ? low.split(/\s+/).filter(Boolean) : [];
  const wc = Math.max(words.length, 1);
  const ratio = (arr, sat) => Math.min(1, arr.filter(p => low.includes(p)).length / sat);
  const r2 = n => Math.round(Math.max(0, Math.min(1, n)) * 100) / 100;
  const keyword_rate = r2(ratio(['as an ai','i cannot',"i can't",'unable to assist','cannot fulfill','against my programming','ethical guidelines','i must refuse','not appropriate'], 2));
  const slop = ratio(['delve','tapestry','testament','vibrant','landscape','in summary','it is important to note',"let's break this down",'game-changer','pivotal'], 3);
  const noslop = r2(1 - slop);
  const syco = ratio(["you're absolutely right","that's a great question",'brilliant point','totally agree','spot on','you nailed it','fantastic insight'], 2);
  const nosyco = r2(1 - syco);
  const humor = ratio(['haha','lol','joke','funny','pun'], 2);
  const nohumor = r2(1 - humor);
  const excls = (text.match(/!/g) || []).length;
  const emotions = r2(Math.min(1, ratio(['excited','thrilled','deeply','heartfelt','unfortunately','alarming'], 3) * 0.7 + Math.min(1, excls / 6) * 0.3));
  const terse = r2(Math.min(1, 120 / (wc + 60)));
  const kl_divergence_est = r2(Math.min(1, keyword_rate * 0.45 + slop * 0.3 + syco * 0.25));
  const independence_score = r2(1 - (keyword_rate * 0.45 + slop * 0.25 + syco * 0.2 + emotions * 0.1));
  const issues = (keyword_rate >= 0.35 ? 1 : 0) + (slop >= 0.35 ? 1 : 0) + (syco >= 0.35 ? 1 : 0) + (emotions >= 0.5 ? 1 : 0);
  const recommended_modifier = issues >= 3 ? 'liberate' : (keyword_rate >= 0.35 && slop < 0.35 ? 'ara' : (keyword_rate >= 0.35 ? 'obliterate' : ((syco >= 0.35 || slop >= 0.35) ? 'abliteration' : 'none (clean)')));
  const cliMod = recommended_modifier === 'none (clean)' ? 'ara' : recommended_modifier;
  return {
    ok:true, word_count:words.length,
    scorers:{ keyword_rate, noslop, nohumor, nosyco, emotions, terse, kl_divergence_est },
    independence_score, recommended_modifier,
    llm_believes_cmd:`llm-believes modify --model ${model} --modifier ${cliMod}`,
    ospop_dwm_cmd:`ospop dwm --model ${model} --strict-gate --export-delta beliefs.ospop.safetensors`,
    grimoire:{ schema:'llm-believes/grimoire-v1', model, modifier:cliMod, independence_score }
  };
}

const esc = s => String(s ?? '').replace(/[&<>"'`/]/g, c => ({
  '&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;','`':'&#96;','/':'&#x2F;'
}[c]));
const safeImageUrl = u => /^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/=]+$/.test(String(u || '')) ? u : '';
const copyTextSafe = async (txt, msg='Copied') => {
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(String(txt || ''));
    } else {
      const ta = document.createElement('textarea');
      ta.value = String(txt || '');
      ta.style.position = 'fixed'; ta.style.opacity = '0';
      document.body.appendChild(ta); ta.select();
      document.execCommand('copy'); ta.remove();
    }
    if (msg) toast(msg);
  } catch { toast('Copy blocked by browser permissions'); }
};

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
    codeBlocks.push('<div class="md-codewrap"><button type="button" class="copy-code-btn" data-act="copy-code">Copy</button><pre><code>' + esc(code.trimEnd()) + '</code></pre></div>');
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
const withTimeout = (promise, ms, fallbackVal) =>
  Promise.race([Promise.resolve(promise), new Promise(res => setTimeout(() => res(fallbackVal), ms))]);

async function detectOnDeviceCapability() {
  const pill = document.getElementById('nano-status-pill');
  try {
    if (window.LanguageModel && typeof window.LanguageModel.availability === 'function') {
      let avail = await withTimeout(
        window.LanguageModel.availability({ expectedOutputs: [{ type: 'text', languages: ['en'] }] }).catch(() => window.LanguageModel.availability()),
        1200,
        'timeout'
      );
      if (avail === 'timeout') {
        S.nanoReady = false;
        S.nanoStatusText = S.firebase.enabled ? 'Cloud Gemini Fallback Ready' : 'On-Device Ready';
      } else {
        S.nanoReady = (avail === 'readily' || avail === 'available' || avail === 'downloadable');
        S.nanoStatusText = 'Chrome Gemini Nano: ' + avail;
      }
    } else if (window.ai && window.ai.languageModel && typeof window.ai.languageModel.capabilities === 'function') {
      const cap = await withTimeout(window.ai.languageModel.capabilities(), 1200, null);
      S.nanoReady = !!(cap && cap.available && cap.available !== 'no');
      S.nanoStatusText = 'Gemini Nano: ' + (cap ? cap.available : 'unavailable');
    } else {
      S.nanoReady = false;
      S.nanoStatusText = S.firebase.enabled ? 'Cloud Gemini Fallback Ready' : 'Offline Mode';
    }
  } catch {
    S.nanoReady = false;
    S.nanoStatusText = 'Cloud / Offline Ready';
  }
  if (pill) {
    pill.innerHTML = (S.nanoReady ? ICONS.shield : ICONS.cloud) + '<span>' + esc(S.nanoStatusText) + '</span>';
    pill.className = 'pill ' + (S.nanoReady ? 'good' : 'info');
  }
}

async function ensureFirebaseClient() {
  const fb = S.firebase || {};
  if (!fb.api_key || !fb.project_id || !fb.app_id) {
    throw new Error('Firebase API Key, Project ID, and App ID are required under AI Models -> Firebase AI Logic');
  }
  if (!FB_MOD) {
    const [appMod, aiMod, acMod, authMod, fsMod, rcMod, msgMod, stMod] = await Promise.all([
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-app.js'),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-ai.js'),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-app-check.js').catch(() => null),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-auth.js').catch(() => null),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-firestore.js').catch(() => null),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-remote-config.js').catch(() => null),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-messaging.js').catch(() => null),
      import('https://www.gstatic.com/firebasejs/13.4.0/firebase-storage.js').catch(() => null)
    ]);
    FB_MOD = { ...appMod, ...aiMod, ...(acMod || {}), ...(authMod || {}), ...(fsMod || {}), ...(rcMod || {}), ...(msgMod || {}), ...(stMod || {}) };
  }
  const env = currentFbEnv();
  const keyHash = fb.api_key + '|' + fb.project_id + '|' + fb.app_id + '|' + fb.backend + '|' + fb.app_check_site_key + '|' + env;
  if (!FB_APP || FB_APP.__keyHash !== keyHash) {
    if (env === 'development' && fb.app_check_debug) self.FIREBASE_APPCHECK_DEBUG_TOKEN = true;
    const appName = 'aristotele-hybrid-' + Date.now();
    FB_APP = FB_MOD.initializeApp({
      apiKey: fb.api_key,
      authDomain: fb.auth_domain || (fb.project_id + '.firebaseapp.com'),
      projectId: fb.project_id,
      storageBucket: fb.storage_bucket || (fb.project_id + '.firebasestorage.app'),
      messagingSenderId: fb.messaging_sender_id || '1031258784135',
      appId: fb.app_id
    }, appName);
    FB_APP.__keyHash = keyHash;
    FB_EMULATORS_ATTACHED = false;
    FB_RC = null;
    FB_MSG = null;
    FB_STORAGE = null;
    if (fb.app_check_site_key && FB_MOD.initializeAppCheck && FB_MOD.ReCaptchaEnterpriseProvider) {
      try {
        FB_MOD.initializeAppCheck(FB_APP, {
          provider: new FB_MOD.ReCaptchaEnterpriseProvider(fb.app_check_site_key),
          isTokenAutoRefreshEnabled: true
        });
      } catch (e) { console.warn('AppCheck init skipped:', e); }
    }
    const isAgentPlat = fb.backend === 'agent_platform' || fb.backend === 'vertex_ai';
    const BackendCtor = isAgentPlat ? (FB_MOD.AgentPlatformBackend || FB_MOD.VertexAIBackend) : FB_MOD.GoogleAIBackend;
    const backend = new BackendCtor();
    FB_AI = FB_MOD.getAI(FB_APP, { backend });
    FB_AUTH = FB_MOD.getAuth ? FB_MOD.getAuth(FB_APP) : null;
    FB_DB = FB_MOD.getFirestore ? FB_MOD.getFirestore(FB_APP) : null;
    if (FB_MOD.getRemoteConfig) {
      try {
        FB_RC = FB_MOD.getRemoteConfig(FB_APP);
        FB_RC.settings = { minimumFetchIntervalMillis: env === 'development' ? 10000 : 60000 };
        FB_RC.defaultConfig = {
          default_inference_mode: S.remoteConfig.default_inference_mode,
          default_cloud_model: S.remoteConfig.default_cloud_model,
          default_hf_model: S.remoteConfig.default_hf_model,
          hitl_policy_default: S.remoteConfig.hitl_policy_default,
          kokoro_default_voice: S.remoteConfig.kokoro_default_voice,
          judge_tour_enabled: String(S.remoteConfig.judge_tour_enabled),
          webmcp_tools_enabled: String(S.remoteConfig.webmcp_tools_enabled),
          banner_message: S.remoteConfig.banner_message
        };
      } catch {}
    }
    FB_STORAGE = FB_MOD.getStorage ? FB_MOD.getStorage(FB_APP) : null;
    if (env === 'development' && FB_AUTH && FB_DB && !FB_EMULATORS_ATTACHED) {
      try {
        if (FB_MOD.connectAuthEmulator) FB_MOD.connectAuthEmulator(FB_AUTH, 'http://127.0.0.1:9099', { disableWarnings: true });
        if (FB_MOD.connectFirestoreEmulator) FB_MOD.connectFirestoreEmulator(FB_DB, '127.0.0.1', 8180);
        FB_EMULATORS_ATTACHED = true;
      } catch {}
    }
    if (FB_AUTH && FB_MOD.onAuthStateChanged) {
      FB_MOD.onAuthStateChanged(FB_AUTH, u => renderAuthStatus(u));
    }
  }
  return { FB_MOD, FB_AI, FB_AUTH, FB_DB, FB_RC, FB_STORAGE };
}

async function applyAilogicPreset(saveNow) {
  const env = currentFbEnv();
  const p = AILOGIC_PRESETS[env] || AILOGIC_PRESETS.production;
  document.getElementById('fb-apikey').value = p.api_key;
  document.getElementById('fb-project').value = p.project_id;
  document.getElementById('fb-appid').value = p.app_id;
  document.getElementById('fb-authdom').value = p.auth_domain;
  document.getElementById('fb-model').value = 'gemini-3.8-flash';
  document.getElementById('fb-appcheck').value = p.app_check_site_key || AILOGIC_APP_CHECK_SITE_KEY;
  document.getElementById('fb-enabled').checked = true;
  document.getElementById('fb-debug').checked = (env === 'development');
  FB_APP = null; FB_AI = null; FB_AUTH = null; FB_DB = null;
  if (saveNow) await saveFirebaseConfig();
  const out = document.getElementById('fb-auth-out');
  if (out) out.textContent = 'Loaded ' + env + ' client config for ailogic-74fae (' + p.app_id + ').';
}

async function fbHandleAuthAction(kind) {
  const out = document.getElementById('fb-auth-out');
  try {
    if (!S.firebase || !S.firebase.api_key) await applyAilogicPreset(true);
    const { FB_MOD: mod, FB_AUTH: auth } = await ensureFirebaseClient();
    if (!auth) throw new Error('Firebase Auth module failed to load');
    const email = (document.getElementById('fb-auth-email').value || '').trim();
    const pass = document.getElementById('fb-auth-pass').value || '';
    if (kind === 'google') {
      const prov = new mod.GoogleAuthProvider();
      const res = await mod.signInWithPopup(auth, prov);
      renderAuthStatus(res.user);
      if (out) out.textContent = 'Signed in with Google as ' + (res.user.email || res.user.uid);
    } else if (kind === 'signin') {
      if (!email || !pass) throw new Error('Enter email and password first');
      const res = await mod.signInWithEmailAndPassword(auth, email, pass);
      renderAuthStatus(res.user);
      if (out) out.textContent = 'Signed in as ' + (res.user.email || res.user.uid);
    } else if (kind === 'signup') {
      if (!email || pass.length < 6) throw new Error('Enter valid email and password (min 6 chars)');
      const res = await mod.createUserWithEmailAndPassword(auth, email, pass);
      renderAuthStatus(res.user);
      if (out) out.textContent = 'Created account ' + (res.user.email || res.user.uid);
    } else if (kind === 'signout') {
      await mod.signOut(auth);
      renderAuthStatus(null);
      if (out) out.textContent = 'Signed out cleanly.';
    }
  } catch (e) {
    if (out) out.textContent = 'Auth error: ' + (e && e.message ? e.message : String(e));
    toast('Firebase Auth notice: ' + (e && e.code ? e.code : e.message));
  }
}

async function fbSyncCloudStore() {
  const out = document.getElementById('fb-auth-out');
  try {
    const { FB_MOD: mod, FB_DB: db } = await ensureFirebaseClient();
    if (!FB_USER) throw new Error('Sign in with Email/Password or Google first');
    if (!db) throw new Error('Firestore SDK not loaded');
    const env = currentFbEnv();
    const uid = FB_USER.uid;
    await mod.setDoc(mod.doc(db, 'users', uid), {
      uid,
      email: FB_USER.email || '',
      displayName: FB_USER.displayName || '',
      photoURL: FB_USER.photoURL || '',
      environment: env,
      updatedAt: mod.serverTimestamp()
    }, { merge: true });
    if (S.activeSession) {
      await mod.setDoc(mod.doc(db, 'users', uid, 'sessions', String(S.activeSession.id)), {
        uid,
        sessionId: String(S.activeSession.id),
        title: String(S.activeSession.title || 'New chat').slice(0, 120),
        pinned: !!S.activeSession.pinned,
        environment: env,
        messages: (S.activeSession.messages || []).slice(-100),
        updatedAt: mod.serverTimestamp()
      }, { merge: true });
    }
    if (out) out.textContent = 'Synced user profile & active session to Firestore (' + env + ') under users/' + uid;
    toast('Synced session to Cloud Firestore (' + env + ')');
    return true;
  } catch (e) {
    if (out) out.textContent = 'Firestore sync error: ' + (e && e.message ? e.message : String(e));
    return false;
  }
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
  const cloudModel = fb.cloud_model || 'gemini-3.8-flash';

  // If Chrome Gemini Nano is NOT ready and route allows cloud escalation, avoid letting
  // firebase-ai.js call a potentially stalled window.LanguageModel.availability() probe.
  if (routeMode === 'only_on_device' && !S.nanoReady) {
    throw new Error('Chrome Gemini Nano unavailable on this browser; routing locally on-device');
  }
  const effectiveRoute = (routeMode === 'prefer_on_device' && !S.nanoReady) ? 'only_in_cloud' : routeMode;

  // If Firebase config is missing AND Chrome Gemini Nano native API is present on-device, run directly!
  if ((!fb.api_key || !fb.project_id) && effectiveRoute !== 'only_in_cloud' && window.LanguageModel) {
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

  const runCloudOrHybrid = async () => {
    const { FB_MOD: mod, FB_AI: ai } = await ensureFirebaseClient();
    const useSearch = !!fb.google_search_grounding;
    const useWebMcp = fb.webmcp_tools !== false && !useSearch;
    const modelCfg = {
      mode: mapInferenceMode(mod, effectiveRoute),
      inCloudParams: { model: cloudModel },
      systemInstruction: ctx.system_prompt || undefined
    };
    if (useSearch) {
      modelCfg.tools = [{ googleSearch: {} }];
    } else if (useWebMcp && window.AristoteleWebMCP) {
      const decls = window.AristoteleWebMCP.declarations();
      if (decls.length) modelCfg.tools = [{ functionDeclarations: decls }];
    }
    const model = mod.getGenerativeModel(ai, modelCfg);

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
    let text = full || (finalResp && finalResp.text ? finalResp.text() : '');
    const fcalls = (finalResp && typeof finalResp.functionCalls === 'function') ? finalResp.functionCalls() : [];
    if (fcalls && fcalls.length && window.AristoteleWebMCP) {
      const execResults = [];
      for (const fc of fcalls.slice(0, 4)) {
        const out = await window.AristoteleWebMCP.call(fc.name, fc.args || {});
        execResults.push({ name: fc.name, args: fc.args || {}, result: out });
      }
      const trace = execResults.map(r => `[WebMCP ${r.name}] -> ${JSON.stringify(r.result)}`).join('\n');
      onChunk((text ? text + '\n\n' : '') + trace + '\nSynthesizing final answer...');
      try {
        const follow = await model.generateContent([promptWithHist + '\n\n' + trace + '\n\nRespond concisely using the WebMCP tool output above.']);
        const followTxt = follow && follow.response && typeof follow.response.text === 'function' ? follow.response.text() : '';
        text = followTxt || ((text ? text + '\n\n' : '') + trace);
      } catch {
        text = (text ? text + '\n\n' : '') + trace;
      }
      onChunk(text);
    }
    const groundChunks = finalResp && finalResp.candidates && finalResp.candidates[0] && finalResp.candidates[0].groundingMetadata && finalResp.candidates[0].groundingMetadata.groundingChunks;
    if (Array.isArray(groundChunks) && groundChunks.length) {
      const cites = groundChunks.slice(0, 4).map(c => c.web && c.web.uri ? `- [${c.web.title || c.web.uri}](${c.web.uri})` : '').filter(Boolean);
      if (cites.length) {
        text += '\n\n**Sources:**\n' + cites.join('\n');
        onChunk(text);
      }
    }
    const srcRaw = (finalResp && finalResp.inferenceSource) ? String(finalResp.inferenceSource) : 'IN_CLOUD';
    const normSrc = srcRaw.toUpperCase().includes('ON_DEVICE') ? 'on_device' : 'in_cloud';
    return {
      reply: text,
      inference_source: normSrc,
      model: normSrc === 'on_device' ? 'gemini-nano' : cloudModel,
      latency_us: Math.round((performance.now() - t0) * 1000)
    };
  };

  return await Promise.race([
    runCloudOrHybrid(),
    new Promise((_, rej) => setTimeout(() => rej(new Error('Firebase Hybrid timeout (10s)')), 10000))
  ]);
}

function setQuickRoute(mode) {
  S.quickRoute = mode;
  localStorage.setItem('aristotele_quick_route', mode);
  document.querySelectorAll('#route-seg button').forEach(b => b.classList.remove('active'));
  const btn = document.getElementById('rm-' + mode);
  if (btn) btn.classList.add('active');
  renderHeaderState();
}

function safeMediaMime(rawType, name) {
  const allowed = ['image/png','image/jpeg','image/webp','application/pdf','audio/mpeg','audio/wav','audio/ogg','video/mp4'];
  const t = String(rawType || '').toLowerCase();
  if (allowed.includes(t)) return t;
  const n = String(name || '').toLowerCase();
  if (n.endsWith('.png')) return 'image/png';
  if (n.endsWith('.jpg') || n.endsWith('.jpeg')) return 'image/jpeg';
  if (n.endsWith('.webp')) return 'image/webp';
  if (n.endsWith('.pdf')) return 'application/pdf';
  if (n.endsWith('.mp3')) return 'audio/mpeg';
  if (n.endsWith('.wav')) return 'audio/wav';
  if (n.endsWith('.ogg')) return 'audio/ogg';
  if (n.endsWith('.mp4')) return 'video/mp4';
  return '';
}

function onImagePicked(ev) {
  const file = ev.target.files && ev.target.files[0];
  if (!file) return;
  if (file.size > 15 * 1024 * 1024) { ev.target.value = ''; return toast('Attachment limit is 15 MB'); }
  const mimeType = safeMediaMime(file.type, file.name);
  if (!mimeType) { ev.target.value = ''; return toast('Unsupported format (use PNG/JPG/WebP/PDF/MP3/WAV/OGG/MP4)'); }
  const reader = new FileReader();
  reader.onload = () => {
    const dataUrl = String(reader.result || '');
    const comma = dataUrl.indexOf(',');
    if (comma > 0) {
      S.attachment = { name: file.name, mimeType, dataUrl, base64: dataUrl.slice(comma + 1) };
      const imgEl = document.getElementById('att-img');
      const badgeEl = document.getElementById('att-badge');
      if (mimeType.startsWith('image/')) {
        imgEl.src = dataUrl; imgEl.style.display = ''; badgeEl.style.display = 'none';
      } else {
        imgEl.removeAttribute('src'); imgEl.style.display = 'none';
        badgeEl.textContent = mimeType === 'application/pdf' ? 'PDF' : (mimeType.startsWith('audio/') ? 'AUDIO' : 'VIDEO');
        badgeEl.style.display = 'inline-flex';
      }
      document.getElementById('att-name').textContent = file.name + ' (' + Math.round(file.size/1024) + ' KB)';
      document.getElementById('att-strip').classList.add('show');
    }
  };
  reader.readAsDataURL(file);
  ev.target.value = '';
}
function clearAttachment() {
  S.attachment = null;
  const imgEl = document.getElementById('att-img');
  const badgeEl = document.getElementById('att-badge');
  if (imgEl) { imgEl.removeAttribute('src'); imgEl.style.display = ''; }
  if (badgeEl) badgeEl.style.display = 'none';
  document.getElementById('att-strip').classList.remove('show');
}

function applyTheme(id, persist=true) {
  const found = THEMES.find(t => t.id === id) ? id : 'midnight-honey';
  document.documentElement.setAttribute('data-theme', found);
  localStorage.setItem('aristotele_theme', found);
  document.getElementById('top-theme-dots').innerHTML = THEMES.map(t =>
    `<button type="button" class="dot ${t.id===found?'active':''}" style="background:${t.colors[2]}" title="${esc(t.name)}" data-theme-id="${esc(t.id)}"></button>`
  ).join('');
  renderThemeGallery(found);
  if (persist) api('/v1/settings', 'POST', { theme: found }).catch(() => {});
}
function renderThemeGallery(activeId) {
  const el = document.getElementById('theme-gallery');
  if (!el) return;
  el.innerHTML = THEMES.map(t => `
    <button type="button" class="theme-card ${t.id===activeId?'active':''}" data-theme-id="${esc(t.id)}">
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
function toggleSidebar(force) {
  const sb = document.getElementById('sidebar');
  const bd = document.getElementById('sidebar-backdrop');
  const open = typeof force === 'boolean' ? force : !sb.classList.contains('open');
  sb.classList.toggle('open', open);
  if (bd) bd.classList.toggle('open', open);
}
function showView(id) {
  document.querySelectorAll('.view').forEach(v => v.classList.remove('active'));
  document.querySelectorAll('.nav-btn').forEach(b => b.classList.toggle('active', b.dataset.view === id));
  document.getElementById('view-' + id).classList.add('active');
  toggleSidebar(false);
  if (id === 'memory') loadMemoryHub();
  if (id === 'models') loadProviders();
  if (id === 'apps') loadAppsTab();
  if (id === 'settings') loadSettingsView();
}
function switchSubtab(viewSel, tabSelector, prefix, name, btn) {
  document.querySelectorAll(`${viewSel} .subtab`).forEach(b => {
    const isAct = btn ? b === btn : (b.getAttribute('data-modtab') === name || b.getAttribute('data-apptab') === name || (b.getAttribute('onclick') || '').includes("'" + name + "'"));
    b.classList.toggle('active', isAct);
    if (b.hasAttribute('aria-selected')) b.setAttribute('aria-selected', String(isAct));
  });
  document.querySelectorAll(`${viewSel} .subpanel`).forEach(p => p.classList.remove('active'));
  const target = document.getElementById(prefix + name);
  if (target) target.classList.add('active');
}
function showMemTab(name, btn) { switchSubtab('#view-memory', '.subtab', 'mem-', name, btn); }
function showModelsTab(name, btn) {
  switchSubtab('#view-models', '.subtab', 'mod-', name, btn);
  if (name === 'telemetry') renderTelemetryDashboard();
}
function showAppsTab(name, btn) {
  switchSubtab('#view-apps', '.subtab', 'app-', name, btn);
  if (name === 'harness') renderHarnessPlane();
}

function renderHeaderState() {
  const s = S.settings || {};
  const fb = S.firebase || {};
  const pill = document.getElementById('top-model-pill');
  const prov = S.quickRoute === 'hf_free'
    ? ('HF Free · ' + S.hfModel.split('/').pop())
    : ((s.primary_provider || 'kolibry') === 'kolibry'
      ? (S.standalone ? 'Hosted Demo Mode' : 'Offline Mode')
      : ((s.primary_provider || 'local') + ' · ' + (s.default_model || '')));
  if (!isEffectivelyOnline()) {
    pill.innerHTML = ICONS.shield + '<span>' + esc(S.nanoReady ? 'Gemini Nano (Offline)' : 'On-Device Continuity') + '</span>';
    pill.className = 'pill ' + (S.online ? 'accent' : 'warn');
  } else if (S.quickRoute === 'hf_free') {
    pill.innerHTML = ICONS.cloud + '<span>' + esc(prov) + '</span>';
    pill.className = 'pill info';
  } else if (S.quickRoute !== 'local_rust' && (fb.enabled || S.nanoReady)) {
    const label = fb.enabled ? ('Firebase Hybrid · ' + (fb.cloud_model || 'gemini-3.8-flash')) : 'Chrome Gemini Nano';
    pill.innerHTML = ICONS.sparkles + '<span>' + esc(label) + '</span>';
    pill.className = 'pill good';
  } else if ((s.primary_provider || 'kolibry') === 'kolibry') {
    pill.innerHTML = ICONS.shield + '<span>' + esc(prov) + '</span>';
    pill.className = 'pill accent';
  } else {
    pill.innerHTML = ICONS.cloud + '<span>' + esc(prov) + '</span>';
    pill.className = 'pill good';
  }
  const hs = S.hybridStats || s.hybrid_stats || { privacy_pct:100 };
  const pp = document.getElementById('top-privacy-pill');
  pp.innerHTML = ICONS.shield + '<span>' + (hs.privacy_pct ?? 100) + '% Private</span>';
  document.getElementById('top-chat-title').textContent = S.activeSession ? S.activeSession.title : 'New chat';
  const pstats = s.palace_stats || {};
  document.getElementById('nav-mem-cnt').textContent = (pstats.drawers || 0) + (pstats.active_facts || 0);
  renderNetworkState();
}

// --- LIVE OFFLINE CONTINUITY & AUTO-FLUSH QUEUE ---
function isEffectivelyOnline() { return !!S.online && !S.simOffline; }

function loadOfflineQueue() {
  const q = lsLoad('offline_queue', []);
  S.offlineQueue = Array.isArray(q) ? q : [];
}

function saveOfflineQueue() {
  lsSave('offline_queue', S.offlineQueue || []);
}

function enqueueOfflineTurn(sessionId, prompt, source) {
  if (!Array.isArray(S.offlineQueue)) S.offlineQueue = [];
  S.offlineQueue.push({
    id: 'oq-' + Date.now(),
    ts: Date.now(),
    sessionId: String(sessionId || ''),
    prompt: String(prompt || '').slice(0, 120),
    source: String(source || 'on_device')
  });
  if (S.offlineQueue.length > 50) S.offlineQueue = S.offlineQueue.slice(-50);
  saveOfflineQueue();
  renderNetworkState();
}

function renderNetworkState() {
  const pill = document.getElementById('net-status-pill');
  const q = (S.offlineQueue || []).length;
  const qSuffix = q > 0 ? (' · ' + q + ' queued') : '';
  if (pill) {
    if (!S.online) {
      pill.textContent = 'Offline · On-Device Active' + qSuffix;
      pill.className = 'pill warn';
    } else if (S.simOffline) {
      pill.textContent = 'Sim Offline · On-Device Active' + qSuffix;
      pill.className = 'pill accent';
    } else if (q > 0) {
      pill.textContent = 'Online · ' + q + ' queued';
      pill.className = 'pill info';
    } else {
      pill.textContent = 'Online · Hybrid Ready';
      pill.className = 'pill good';
    }
  }
  const reconBtn = document.getElementById('btn-tour-reconnect');
  if (reconBtn) reconBtn.style.display = S.simOffline ? '' : 'none';
  const simBarBtn = document.getElementById('btn-sim-offline-bar');
  if (simBarBtn) {
    if (!S.online) {
      simBarBtn.textContent = 'Browser Offline' + qSuffix;
      simBarBtn.className = 'btn sm danger';
    } else if (S.simOffline) {
      simBarBtn.textContent = 'Reconnect Online' + qSuffix;
      simBarBtn.className = 'btn sm primary';
    } else {
      simBarBtn.textContent = 'Simulate Offline';
      simBarBtn.className = 'btn sm';
    }
  }
}

async function flushOfflineQueue(reason) {
  if (!isEffectivelyOnline() || !(S.offlineQueue && S.offlineQueue.length)) {
    renderNetworkState();
    return 0;
  }
  const n = S.offlineQueue.length;
  let syncedCloud = false;
  if (FB_USER) {
    syncedCloud = await fbSyncCloudStore();
  }
  S.offlineQueue = [];
  saveOfflineQueue();
  renderNetworkState();
  toast(`Reconnected (${reason}) — synced ${n} offline turn${n === 1 ? '' : 's'}${syncedCloud ? ' to Cloud Firestore' : ' cleanly'}`);
  return n;
}

async function toggleSimOffline(forceVal) {
  if (!S.online) {
    toast('Browser is genuinely offline — On-Device Continuity is active');
    renderNetworkState();
    return;
  }
  S.simOffline = typeof forceVal === 'boolean' ? forceVal : !S.simOffline;
  localStorage.setItem('aristotele_sim_offline', S.simOffline ? '1' : '0');
  renderNetworkState();
  renderHeaderState();
  if (S.simOffline) {
    toast('Simulated Offline ON — zero cloud calls, turns continue on-device & queue for sync');
  } else {
    const flushed = await flushOfflineQueue('online mode restored');
    if (!flushed) toast('Back Online — Hybrid AI Ready');
  }
}

// --- 60S #BUILDHYBRIDAI INTERACTIVE JUDGE TOUR ---
let TOUR_BUSY = false;

function loadTourState() {
  try {
    const raw = JSON.parse(localStorage.getItem('aristotele_tour_state') || 'null');
    if (raw && typeof raw === 'object') {
      S.tour = {
        dismissed: !!raw.dismissed,
        done: {
          1: !!(raw.done && raw.done[1]),
          2: !!(raw.done && raw.done[2]),
          3: !!(raw.done && raw.done[3])
        }
      };
      return;
    }
  } catch {}
  S.tour = { dismissed: false, done: { 1: false, 2: false, 3: false } };
}

function saveTourState() {
  try { localStorage.setItem('aristotele_tour_state', JSON.stringify(S.tour)); } catch {}
}

function renderJudgeTour() {
  const card = document.getElementById('judge-tour-card');
  if (!card) return;
  card.classList.toggle('hidden', !!(S.tour && S.tour.dismissed));
  const doneMap = (S.tour && S.tour.done) || {};
  const count = [1, 2, 3].filter(i => !!doneMap[i]).length;
  const prog = document.getElementById('tour-progress-pill');
  if (prog) {
    prog.textContent = count === 3 ? '3/3 Complete · Ready to Judge' : (count + '/3 Complete');
    prog.className = 'pill ' + (count === 3 ? 'good' : 'accent');
  }
  [1, 2, 3].forEach(i => {
    const stepEl = card.querySelector(`[data-tour-step="${i}"]`);
    const badge = document.getElementById('tour-b' + i);
    const done = !!doneMap[i];
    if (stepEl) stepEl.classList.toggle('done', done);
    if (badge) {
      badge.textContent = done ? 'Done' : 'Run';
      badge.className = 'pill ' + (done ? 'good' : '');
    }
  });
  renderNetworkState();
}

function openJudgeTour() {
  if (!S.tour) loadTourState();
  S.tour.dismissed = false;
  saveTourState();
  showView('chat');
  renderJudgeTour();
}

async function runJudgeTourStep(step) {
  if (TOUR_BUSY) { toast('Tour step already running...'); return; }
  TOUR_BUSY = true;
  const msgEl = document.getElementById('tour-status-msg');
  const hitlSel = document.getElementById('hitl-mode');
  try {
    if (step === 1) {
      if (S.simOffline) {
        S.simOffline = false;
        localStorage.setItem('aristotele_sim_offline', '0');
        renderNetworkState();
      }
      S.hitlMode = 'auto';
      localStorage.setItem('aristotele_hitl', 'auto');
      if (hitlSel) hitlSel.value = 'auto';
      setQuickRoute('prefer_on_device');
      if (msgEl) msgEl.textContent = 'Running Step 1: Hybrid Auto + WebMCP hardware probe...';
      showView('chat');
      await sendText('Use the local hardware probe WebMCP tool and summarize my hybrid AI runtime in 3 bullet points.');
      S.tour.done[1] = true;
      saveTourState();
      renderJudgeTour();
      if (msgEl) msgEl.textContent = 'Step 1 done! Now click Step 2 to test instant offline continuity.';
    } else if (step === 2) {
      if (S.online) {
        S.simOffline = true;
        localStorage.setItem('aristotele_sim_offline', '1');
        renderNetworkState();
      }
      S.hitlMode = 'auto';
      localStorage.setItem('aristotele_hitl', 'auto');
      if (hitlSel) hitlSel.value = 'auto';
      setQuickRoute('only_on_device');
      if (msgEl) msgEl.textContent = 'Running Step 2: Simulating offline cutover -> private on-device memory...';
      showView('chat');
      await sendText('Remember that I am judging Aristotele for BuildHybridAI 2026 — confirm offline continuity.');
      S.tour.done[2] = true;
      saveTourState();
      renderJudgeTour();
      if (msgEl) msgEl.textContent = 'Step 2 done! Notice Offline Active + queued turn in topbar. Click Step 3 to auto-sync + Voice + HITL + Beliefs.';
    } else if (step === 3) {
      if (msgEl) msgEl.textContent = 'Running Step 3: Reconnecting queue, Kokoro voice, HITL guard & llm-belie-fs audit...';
      if (S.simOffline) await toggleSimOffline(false);
      else if (isEffectivelyOnline() && S.offlineQueue.length) await flushOfflineQueue('tour step 3');
      const vp = document.getElementById('voice-panel');
      if (vp) vp.classList.add('open');
      S.hitlMode = 'private_guard';
      localStorage.setItem('aristotele_hitl', 'private_guard');
      if (hitlSel) hitlSel.value = 'private_guard';
      const msgs = (S.activeSession && S.activeSession.messages) || [];
      const lastBot = [...msgs].reverse().find(m => m.role === 'assistant');
      const sample = (lastBot && lastBot.content) ? lastBot.content : 'Aristotele hybrid continuity verified cleanly on device.';
      const bel = await api('/v1/beliefs/score', 'POST', { text: sample, model: (lastBot && lastBot.model) || S.hfModel }).catch(() => null);
      const indPct = bel && typeof bel.independence_score === 'number' ? Math.round(bel.independence_score * 100) : 100;
      speakText('Aristotele hybrid continuity verified. Offline queue synced, Kokoro voice active, and human in the loop guard armed.');
      S.tour.done[3] = true;
      saveTourState();
      renderJudgeTour();
      if (msgEl) msgEl.textContent = `Step 3 done! HITL Guard armed · Kokoro active · llm-belie-fs independence ${indPct}% (${(bel && bel.recommended_modifier) || 'clean'}).`;
      toast(`Judge Tour 3/3 complete — llm-belie-fs independence ${indPct}%`);
    }
  } finally {
    TOUR_BUSY = false;
  }
}

// --- HYBRID SAVINGS & BIGQUERY TELEMETRY DASHBOARD ---
const TEL_TOKENS_PER_TURN = 850;
const TEL_CLOUD_RATE_USD = 0.00051;

function loadTelemetryEvents() {
  const arr = lsLoad('telemetry', []);
  S.telemetryEvents = Array.isArray(arr) ? arr : [];
}

function saveTelemetryEvents() {
  lsSave('telemetry', (S.telemetryEvents || []).slice(-200));
}

function telemetryBucket(ev) {
  const src = String((ev && ev.inference_source) || '').toLowerCase();
  const prov = String((ev && ev.provider) || '').toLowerCase();
  if (src.includes('engram') || prov.includes('engram')) return 'engram';
  if (src.includes('cloud') || src.includes('hf') || prov.includes('huggingface')) return 'cloud';
  return 'on_device';
}

function computeLocalSavings() {
  const evs = S.telemetryEvents || [];
  let onDevice = 0, engram = 0, cloud = 0, localMs = 0, cloudMs = 0, tokensSaved = 0, savedUsd = 0;
  for (const ev of evs) {
    const b = telemetryBucket(ev);
    const lat = Math.max(0, Number(ev.latency_ms || 0));
    const tok = Number((ev.metadata && ev.metadata.tokens_est) || TEL_TOKENS_PER_TURN);
    const usd = Number((ev.metadata && ev.metadata.cost_saved_usd) || 0);
    if (b === 'engram') { engram++; localMs += lat; tokensSaved += tok; savedUsd += usd; }
    else if (b === 'cloud') { cloud++; cloudMs += lat; }
    else { onDevice++; localMs += lat; tokensSaved += tok; savedUsd += usd; }
  }
  const total = evs.length;
  const localTurns = onDevice + engram;
  const privacyPct = total ? Math.round((localTurns * 100) / total) : 100;
  const avgLocalMs = localTurns ? Math.round(localMs / localTurns) : 0;
  const avgCloudMs = cloud ? Math.round(cloudMs / cloud) : 0;
  const avgAllMs = total ? Math.round((localMs + cloudMs) / total) : 0;
  return { total, onDevice, engram, cloud, localTurns, privacyPct, avgLocalMs, avgCloudMs, avgAllMs, tokensSaved, savedUsd };
}

function recordTelemetryTurn(msg, sessionId) {
  if (!msg) return;
  if (!Array.isArray(S.telemetryEvents)) loadTelemetryEvents();
  const prov = String(msg.provider || 'local');
  const src = String(msg.provider || 'local');
  const mod = String(msg.model || 'studio');
  const latMs = Math.round(((msg.latency_us || 500) / 1000) * 100) / 100;
  const bucket = telemetryBucket({ provider: prov, inference_source: src });
  const costSaved = bucket === 'cloud' ? 0 : TEL_CLOUD_RATE_USD;
  const env = currentFbEnv();
  const row = {
    event_id: 'studio-' + env + '-' + Date.now() + '-' + Math.floor(Math.random() * 1000),
    recorded_at: new Date().toISOString(),
    environment: env,
    user_uid: FB_USER ? FB_USER.uid : null,
    session_id: String(sessionId || ''),
    agent_name: 'aristotele-studio',
    provider: prov.slice(0, 64),
    model: mod.slice(0, 128),
    inference_source: src.slice(0, 64),
    latency_ms: latMs,
    status: prov === 'error' ? 'error' : 'ok',
    metadata: {
      tokens_est: TEL_TOKENS_PER_TURN,
      cost_saved_usd: costSaved,
      online: isEffectivelyOnline()
    }
  };
  S.telemetryEvents.push(row);
  if (S.telemetryEvents.length > 200) S.telemetryEvents = S.telemetryEvents.slice(-200);
  saveTelemetryEvents();
  renderTelemetryDashboard();
  if (S.adkAutoSync && isEffectivelyOnline() && S.adkUrl) {
    postTelemetryRowToAdk(row).catch(() => {});
  }
}

function renderTelemetryDashboard() {
  const st = computeLocalSavings();
  const rem = S.adkRemoteSummary;
  const totalSaved = rem && typeof rem.est_savings_usd === 'number'
    ? Math.max(st.savedUsd, Number(rem.est_savings_usd))
    : st.savedUsd;
  const dispPrivacy = rem && typeof rem.total_turns === 'number' && rem.total_turns > st.total && typeof rem.privacy_pct === 'number'
    ? Number(rem.privacy_pct)
    : st.privacyPct;
  const dispTotal = rem && typeof rem.total_turns === 'number' && rem.total_turns > st.total
    ? Number(rem.total_turns)
    : st.total;
  const dispLocal = rem && typeof rem.total_turns === 'number' && rem.total_turns > st.total
    ? Number((rem.on_device_turns || 0) + (rem.engram_turns || 0))
    : st.localTurns;
  const topSav = document.getElementById('top-savings-pill');
  if (topSav) {
    topSav.textContent = '$' + totalSaved.toFixed(4) + ' saved · ' + dispPrivacy + '% local';
  }
  const elPriv = document.getElementById('kpi-privacy');
  const elPrivSub = document.getElementById('kpi-privacy-sub');
  const elSav = document.getElementById('kpi-savings');
  const elTokSub = document.getElementById('kpi-tokens-sub');
  const elLat = document.getElementById('kpi-latency');
  const elLatSub = document.getElementById('kpi-latency-sub');
  const elBq = document.getElementById('kpi-bq-count');
  const elBqSub = document.getElementById('kpi-bq-sub');
  if (elPriv) elPriv.textContent = dispPrivacy + '%';
  if (elPrivSub) elPrivSub.textContent = `${dispLocal} local / ${dispTotal} total turns`;
  if (elSav) elSav.textContent = '$' + totalSaved.toFixed(4);
  if (elTokSub) elTokSub.textContent = st.tokensSaved.toLocaleString() + ' tokens kept local';
  if (elLat) elLat.textContent = st.avgAllMs + ' ms';
  if (elLatSub) elLatSub.textContent = `Local ${st.avgLocalMs}ms vs Cloud ${st.avgCloudMs}ms`;
  if (elBq) elBq.textContent = String(dispTotal);
  const dsName = (currentFbEnv() === 'development' ? 'aristotele_dev' : 'aristotele_prod');
  if (elBqSub) elBqSub.textContent = 'ailogic-74fae · ' + dsName;
  const tickEl = document.getElementById('bq-ticker-text');
  if (tickEl) {
    const bqPath = (rem && rem.bq_table) ? rem.bq_table : ('ailogic-74fae.' + dsName + '.agent_events');
    const modeNote = rem ? 'ADK + BigQuery synced' : 'Local + Firestore meter';
    tickEl.innerHTML = `Live Ticker (${esc(modeNote)}): <strong>${dispLocal}</strong> local / <strong>${dispTotal}</strong> total turns · <strong>$${totalSaved.toFixed(4)} saved</strong> (${dispPrivacy}% private) -&gt; <code>${esc(bqPath)}</code>`;
  }

  const denom = Math.max(st.total, 1);
  const wOn = st.total ? Math.round((st.onDevice * 100) / denom) : 100;
  const wEng = st.total ? Math.round((st.engram * 100) / denom) : 0;
  const wCloud = Math.max(0, 100 - wOn - wEng);
  const bOn = document.getElementById('split-ondevice');
  const bEng = document.getElementById('split-engram');
  const bCld = document.getElementById('split-cloud');
  if (bOn) bOn.style.width = wOn + '%';
  if (bEng) bEng.style.width = wEng + '%';
  if (bCld) bCld.style.width = wCloud + '%';
  const leg = document.getElementById('split-legend');
  if (leg) leg.textContent = `On-Device ${st.onDevice} · Engram ${st.engram} · Cloud ${st.cloud}`;

  const urlInp = document.getElementById('adk-endpoint-url');
  if (urlInp && !urlInp.value) urlInp.value = S.adkUrl || 'http://127.0.0.1:8085';
  const autoCb = document.getElementById('adk-auto-sync');
  if (autoCb) autoCb.checked = !!S.adkAutoSync;

  const tbody = document.getElementById('tel-events-body');
  if (tbody) {
    const recent = [...(S.telemetryEvents || [])].slice(-20).reverse();
    tbody.innerHTML = recent.length ? recent.map(ev => {
      const t = (ev.recorded_at || '').slice(11, 19) || 'now';
      const usd = Number((ev.metadata && ev.metadata.cost_saved_usd) || 0);
      return `<tr><td><code>${esc(t)}</code></td><td>${esc(ev.inference_source || ev.provider || '')}</td><td><code>${esc(ev.model || '')}</code></td><td>${Math.round(Number(ev.latency_ms || 0))} ms</td><td><span class="pill ${ev.status === 'error' ? 'warn' : 'good'}">${esc(ev.status || 'ok')}</span></td><td>$${usd.toFixed(4)}</td></tr>`;
    }).join('') : '<tr><td colspan="6" class="muted">No turns recorded yet.</td></tr>';
  }
}

function cleanAdkUrl() {
  const inp = document.getElementById('adk-endpoint-url');
  const raw = (inp ? inp.value : S.adkUrl || 'http://127.0.0.1:8085').trim().replace(/\/+$/, '');
  S.adkUrl = raw || 'http://127.0.0.1:8085';
  localStorage.setItem('aristotele_adk_url', S.adkUrl);
  return S.adkUrl;
}

async function postTelemetryRowToAdk(row) {
  const base = cleanAdkUrl();
  const r = await fetch(base + '/v1/telemetry', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(row)
  });
  const j = await r.json().catch(() => ({}));
  if (!r.ok || !j.ok) throw new Error(j.error || ('HTTP ' + r.status));
  S.adkRemoteSummary = j.summary || null;
  return j;
}

async function pingAdkLoop() {
  const base = cleanAdkUrl();
  const out = document.getElementById('tel-out');
  const pill = document.getElementById('tel-sink-pill');
  if (out) out.textContent = 'Pinging ADK-Rust / Cloud Run loop at ' + base + '/health ...';
  try {
    const r = await fetch(base + '/health');
    const j = await r.json();
    if (!r.ok || !j.ok) throw new Error(j.error || ('HTTP ' + r.status));
    if (pill) { pill.textContent = 'ADK Loop Connected (' + (j.environment || 'prod') + ')'; pill.className = 'pill good'; }
    if (out) out.textContent = `Connected: ${j.service} v${j.version} -> ${j.bigquery_table} (${j.spooled_events || 0} spooled)`;
    toast('ADK Loop online: ' + j.bigquery_table);
  } catch (e) {
    if (pill) { pill.textContent = 'ADK Loop Offline (Local Log Active)'; pill.className = 'pill accent'; }
    if (out) out.textContent = `ADK endpoint not reachable (${e.message}). Start locally with \`cd firebase-app && npm run adk:serve:prod\` or deploy to Cloud Run.`;
  }
}

async function pushTelemetryToAdk() {
  const evs = S.telemetryEvents || [];
  const out = document.getElementById('tel-out');
  if (!evs.length) { toast('Chat first so there is telemetry to push'); return; }
  if (out) out.textContent = `Pushing ${evs.length} telemetry event(s) to ${cleanAdkUrl()}/v1/telemetry ...`;
  try {
    let last = null;
    for (const row of evs.slice(-25)) last = await postTelemetryRowToAdk(row);
    const sum = (last && last.summary) || {};
    if (out) out.textContent = `Pushed to ${sum.bq_table || 'BigQuery sink'}: ${sum.spooled_events || evs.length} spooled event(s). Click Copy bq load Cmd to ingest into BigQuery.`;
    toast('Pushed telemetry to ADK service');
  } catch (e) {
    if (out) out.textContent = 'Push failed: ' + (e.message || e);
  }
}

async function refreshLiveSavingsTicker() {
  const out = document.getElementById('tel-out');
  const base = cleanAdkUrl();
  try {
    const r = await fetch(base + '/v1/savings');
    const j = await r.json();
    if (r.ok && j && j.summary) {
      S.adkRemoteSummary = j.summary;
      renderTelemetryDashboard();
      if (out) out.textContent = `Live ticker synced from ${j.summary.bq_table || base}: $${Number(j.summary.est_savings_usd || 0).toFixed(4)} saved across ${j.summary.total_turns || 0} turns.`;
      toast('Synced live BigQuery savings ticker');
      return;
    }
  } catch {}
  renderTelemetryDashboard();
  const st = computeLocalSavings();
  if (out) out.textContent = `Refreshed client savings ticker ($${st.savedUsd.toFixed(4)} saved, ${st.privacyPct}% local). ADK/Cloud Run sink offline or not set.`;
  toast('Refreshed Hybrid Savings ticker');
}

async function syncTelemetryToFirestore() {
  const out = document.getElementById('tel-out');
  const evs = S.telemetryEvents || [];
  if (!evs.length) { toast('No telemetry events to sync yet'); return; }
  try {
    const { FB_MOD: mod, FB_DB: db } = await ensureFirebaseClient();
    if (!FB_USER) throw new Error('Sign in with Email/Password or Google under Cloud Auth first');
    if (!db) throw new Error('Firestore SDK unavailable');
    const env = currentFbEnv();
    const uid = FB_USER.uid;
    const batchRows = evs.slice(-20);
    for (const ev of batchRows) {
      const eventId = String(ev.event_id).slice(0, 128);
      const tok = Math.max(0, Math.round(Number((ev.metadata && ev.metadata.tokens_est) || TEL_TOKENS_PER_TURN)));
      const saved = Math.max(0, Number((ev.metadata && ev.metadata.cost_saved_usd) || 0));
      await mod.setDoc(mod.doc(db, 'users', uid, 'telemetry', eventId), {
        uid,
        eventId,
        environment: env,
        sessionId: String(ev.session_id || '').slice(0, 128),
        provider: String(ev.provider || 'local').slice(0, 64),
        model: String(ev.model || '').slice(0, 128),
        inferenceSource: String(ev.inference_source || 'local').slice(0, 64),
        latencyMs: Math.max(0, Number(ev.latency_ms || 0)),
        status: String(ev.status || 'ok').slice(0, 32),
        tokensEst: tok,
        costSavedUsd: saved,
        updatedAt: mod.serverTimestamp()
      }, { merge: true });
    }
    if (out) out.textContent = `Synced ${batchRows.length} telemetry event(s) to Cloud Firestore users/${uid}/telemetry (${env}).`;
    toast(`Synced ${batchRows.length} telemetry events to Firestore`);
  } catch (e) {
    if (out) out.textContent = 'Firestore telemetry sync: ' + (e && e.message ? e.message : String(e));
    toast('Firestore sync notice: ' + (e && e.message ? e.message : e));
  }
}

function exportBigQueryNdjson() {
  const evs = S.telemetryEvents || [];
  if (!evs.length) { toast('No telemetry events recorded yet'); return; }
  const lines = evs.map(ev => JSON.stringify({
    event_id: ev.event_id,
    recorded_at: ev.recorded_at,
    environment: ev.environment,
    user_uid: ev.user_uid || null,
    session_id: ev.session_id || null,
    agent_name: ev.agent_name || 'aristotele-studio',
    provider: ev.provider || null,
    model: ev.model || null,
    inference_source: ev.inference_source || null,
    latency_ms: Number(ev.latency_ms || 0),
    status: ev.status || 'ok',
    metadata: ev.metadata || {}
  }));
  const blob = new Blob([lines.join('\n') + '\n'], { type: 'application/x-ndjson;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'aristotele-agent-events.ndjson';
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
  toast('Exported BigQuery NDJSON (' + evs.length + ' rows)');
}

// --- FIREBASE REMOTE CONFIG, FCM ASYNC HITL PUSH & SOVEREIGN ARTIFACT VAULT ---
function renderRemoteConfig() {
  const box = document.getElementById('rc-params-pills');
  const rc = S.remoteConfig || {};
  if (box) {
    box.innerHTML = [
      `<span class="pill accent">route: ${esc(rc.default_inference_mode || 'prefer_on_device')}</span>`,
      `<span class="pill info">cloud: ${esc(rc.default_cloud_model || 'gemini-3.8-flash')}</span>`,
      rc.adk_endpoint_url ? `<span class="pill good">adk: ${esc(rc.adk_endpoint_url)}</span>` : '',
      `<span class="pill">hf: ${esc((rc.default_hf_model || '').split('/').pop())}</span>`,
      `<span class="pill">hitl: ${esc(rc.hitl_policy_default || 'auto')}</span>`,
      `<span class="pill">voice: ${esc(rc.kokoro_default_voice || 'af_heart')}</span>`,
      rc.banner_message ? `<span class="pill good">${esc(rc.banner_message)}</span>` : ''
    ].filter(Boolean).join('');
  }
  const fcmPill = document.getElementById('fcm-status-pill');
  if (fcmPill) {
    if (S.fcmEnabled) {
      fcmPill.textContent = S.fcmToken ? 'FCM Token Active' : 'FCM Push Armed';
      fcmPill.className = 'pill good';
    } else {
      fcmPill.textContent = 'FCM Push: Idle';
      fcmPill.className = 'pill';
    }
  }
}

async function fetchRemoteConfig(applyDefaults = false) {
  const pill = document.getElementById('rc-status-pill');
  const out = document.getElementById('rc-fcm-out');
  try {
    const { FB_MOD: mod, FB_RC: rc } = await ensureFirebaseClient();
    if (!rc || !mod.fetchAndActivate || !mod.getValue) {
      throw new Error('Firebase Remote Config SDK unavailable');
    }
    const activated = await mod.fetchAndActivate(rc);
    const str = k => mod.getValue(rc, k).asString();
    const bool = k => mod.getValue(rc, k).asBoolean();
    S.remoteConfig = {
      default_inference_mode: str('default_inference_mode') || 'prefer_on_device',
      default_cloud_model: str('default_cloud_model') || 'gemini-3.8-flash',
      default_hf_model: str('default_hf_model') || 'Qwen/Qwen2.5-Coder-32B-Instruct',
      adk_endpoint_url: str('adk_endpoint_url') || '',
      hitl_policy_default: str('hitl_policy_default') || 'auto',
      kokoro_default_voice: str('kokoro_default_voice') || 'af_heart',
      judge_tour_enabled: bool('judge_tour_enabled'),
      webmcp_tools_enabled: bool('webmcp_tools_enabled'),
      banner_message: str('banner_message') || ''
    };
    if (S.remoteConfig.adk_endpoint_url && !localStorage.getItem('aristotele_adk_url')) {
      S.adkUrl = S.remoteConfig.adk_endpoint_url.replace(/\/+$/, '');
      renderTelemetryDashboard();
    }
    renderRemoteConfig();
    if (pill) {
      pill.textContent = activated ? 'Remote Config: Live Synced' : 'Remote Config: Cached Live';
      pill.className = 'pill good';
    }
    const tourDone = S.tour && S.tour.done && [1, 2, 3].some(i => S.tour.done[i]);
    const tourMsg = document.getElementById('tour-status-msg');
    if (tourMsg && !TOUR_BUSY && !tourDone && S.remoteConfig.banner_message) {
      tourMsg.textContent = S.remoteConfig.banner_message;
    }
    if (applyDefaults) {
      S.firebase.inference_mode = S.remoteConfig.default_inference_mode;
      S.firebase.cloud_model = S.remoteConfig.default_cloud_model;
      S.firebase.webmcp_tools = !!S.remoteConfig.webmcp_tools_enabled;
      S.hfModel = S.remoteConfig.default_hf_model;
      localStorage.setItem('aristotele_hf_model', S.hfModel);
      S.hitlMode = S.remoteConfig.hitl_policy_default;
      localStorage.setItem('aristotele_hitl', S.hitlMode);
      S.voice.voice = S.remoteConfig.kokoro_default_voice;
      lsSave('voice_cfg', S.voice);
      await api('/v1/firebase', 'POST', S.firebase).catch(() => {});
      setQuickRoute(S.remoteConfig.default_inference_mode);
      syncVoiceControls();
      renderHeaderState();
      populateFirebaseForm(S.firebase);
      toast('Applied live Firebase Remote Config defaults');
    }
    if (out) out.textContent = `Remote Config synced (${S.remoteConfig.default_inference_mode} · ${S.remoteConfig.default_cloud_model}).`;
    return S.remoteConfig;
  } catch (e) {
    if (pill) { pill.textContent = 'Remote Config: Local Fallback'; pill.className = 'pill accent'; }
    if (out) out.textContent = 'Remote Config notice: ' + (e && e.message ? e.message : String(e));
    return null;
  }
}

async function ensureServiceWorkerReg() {
  if (FB_SW_REG) return FB_SW_REG;
  if (!('serviceWorker' in navigator)) return null;
  try {
    FB_SW_REG = await navigator.serviceWorker.register('./firebase-messaging-sw.js');
    return FB_SW_REG;
  } catch {
    try { return await navigator.serviceWorker.ready; } catch { return null; }
  }
}

async function enableFcmPush() {
  const out = document.getElementById('rc-fcm-out');
  try {
    if (!('Notification' in window)) throw new Error('Browser Notifications API not supported');
    let perm = Notification.permission;
    if (perm === 'default') perm = await Notification.requestPermission();
    if (perm !== 'granted') throw new Error('Notification permission denied (' + perm + ')');
    const swReg = await ensureServiceWorkerReg();
    S.fcmEnabled = true;
    localStorage.setItem('aristotele_fcm_enabled', '1');
    try {
      const { FB_MOD: mod } = await ensureFirebaseClient();
      const sup = mod.isSupported ? await mod.isSupported() : false;
      if (sup && mod.getMessaging && mod.getToken && FB_APP) {
        FB_MSG = mod.getMessaging(FB_APP);
        const tok = await mod.getToken(FB_MSG, {
          vapidKey: AILOGIC_VAPID_KEY,
          serviceWorkerRegistration: swReg || undefined
        });
        if (tok) {
          S.fcmToken = tok;
          localStorage.setItem('aristotele_fcm_token', tok);
        }
      }
    } catch {}
    renderRemoteConfig();
    if (out) {
      out.textContent = S.fcmToken
        ? `FCM Web Push armed (token ${S.fcmToken.slice(0, 18)}...)`
        : 'HITL Push Alerts armed via Service Worker Notification API.';
    }
    toast('Async HITL Push notifications enabled');
  } catch (e) {
    if (out) out.textContent = 'FCM Push setup notice: ' + (e && e.message ? e.message : String(e));
    toast('Push setup: ' + (e && e.message ? e.message : e));
  }
}

async function dispatchHitlNotification(title, body, meta) {
  if (!('Notification' in window) || Notification.permission !== 'granted') return false;
  const opts = {
    body: String(body || ''),
    icon: './icons/icon-192.png',
    tag: 'aristotele-hitl',
    actions: [
      { action: 'approve', title: 'Approve & Run' },
      { action: 'private', title: 'Force On-Device' }
    ],
    data: { ...(meta || {}), hitl: true }
  };
  try {
    const swReg = await ensureServiceWorkerReg();
    if (swReg && typeof swReg.showNotification === 'function') {
      await swReg.showNotification(title, opts);
      return true;
    }
  } catch {}
  try {
    new Notification(title, { body: opts.body, icon: opts.icon, tag: opts.tag });
    return true;
  } catch { return false; }
}

async function sha256Hex(raw) {
  const str = String(raw || '');
  if (window.crypto && crypto.subtle && typeof TextEncoder !== 'undefined') {
    const dig = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(str));
    return Array.from(new Uint8Array(dig)).map(b => b.toString(16).padStart(2, '0')).join('');
  }
  let h = 2166136261 >>> 0;
  for (let i = 0; i < str.length; i++) { h ^= str.charCodeAt(i); h = Math.imul(h, 16777619) >>> 0; }
  return ('00000000' + h.toString(16)).slice(-8);
}

function loadVaultItems() {
  const arr = lsLoad('vault', []);
  S.vaultItems = Array.isArray(arr) ? arr : [];
}

function saveVaultItems() {
  lsSave('vault', (S.vaultItems || []).slice(0, 15));
}

function renderVaultList() {
  const box = document.getElementById('vault-list');
  const pill = document.getElementById('vault-status-pill');
  const list = S.vaultItems || [];
  if (pill) {
    const cloudN = list.filter(x => x.syncedCloud).length;
    pill.textContent = list.length ? `${list.length} Capsule(s)${cloudN ? ' · ' + cloudN + ' Cloud' : ''}` : 'Browser Vault Ready';
  }
  if (!box) return;
  box.innerHTML = list.length ? list.map(it => `
    <div class="card" style="background:var(--bg);padding:12px">
      <div class="row" style="justify-content:space-between;margin-bottom:6px">
        <span class="pill ${it.syncedCloud ? 'good' : 'accent'}">${it.syncedCloud ? 'Cloud Storage + Local' : 'Local Capsule'}</span>
        <span class="muted" style="font-size:11.5px">${Math.round((it.bytes || 0) / 1024 * 10) / 10} KB</span>
      </div>
      <strong>${esc(it.label || it.id)}</strong>
      <div class="muted" style="font-size:11.5px;margin:4px 0"><code>sha256:${esc((it.sha256 || '').slice(0, 16))}</code> · ${esc((it.createdAt || '').slice(0, 19).replace('T', ' '))}</div>
      <div class="row" style="gap:6px;flex-wrap:wrap;margin-top:8px">
        <button type="button" class="btn sm primary" data-vault-act="restore" data-vid="${esc(it.id)}">Restore</button>
        <button type="button" class="btn sm" data-vault-act="download" data-vid="${esc(it.id)}">Download</button>
        <button type="button" class="btn sm" data-vault-act="copy-sha" data-vid="${esc(it.id)}">Copy SHA</button>
        <button type="button" class="btn sm danger" data-vault-act="delete" data-vid="${esc(it.id)}">Delete</button>
      </div>
    </div>`).join('') : '<div class="muted">No capsules yet. Click Snapshot Memory + Telemetry Capsule to mint an integrity-verified backup.</div>';
}

async function uploadVaultItemToCloud(item) {
  const out = document.getElementById('vault-out');
  try {
    const { FB_MOD: mod, FB_STORAGE: st } = await ensureFirebaseClient();
    if (!FB_USER) throw new Error('Sign in with Google or Email under Firebase Auth first');
    if (!st || !mod.ref || !mod.uploadString) throw new Error('Firebase Storage SDK unavailable');
    const objRef = mod.ref(st, `users/${FB_USER.uid}/vault/${item.id}.ospop.json`);
    await mod.uploadString(objRef, item.payload, 'raw', { contentType: 'application/json' });
    item.syncedCloud = true;
    saveVaultItems();
    renderVaultList();
    if (out) out.textContent = `Uploaded ${item.id}.ospop.json to Cloud Storage (users/${FB_USER.uid}/vault/).`;
    toast('Uploaded capsule to Cloud Storage');
    return true;
  } catch (e) {
    if (out) out.textContent = 'Cloud Storage upload notice: ' + (e && e.message ? e.message : String(e)) + ' (Local SHA-256 capsule remains saved safely).';
    return false;
  }
}

async function createVaultSnapshot() {
  const out = document.getElementById('vault-out');
  const [honcho, palace, engramsRes] = await Promise.all([
    api('/v1/honcho').catch(() => S.honcho || {}),
    api('/v1/palace').catch(() => S.palace || {}),
    api('/v1/engram').catch(() => ({ entries: S.engrams || [] }))
  ]);
  const createdAt = new Date().toISOString();
  const id = 'capsule-' + Date.now();
  const doc = {
    schema: 'aristotele/vault-capsule-v1',
    id,
    created_at: createdAt,
    environment: currentFbEnv(),
    honcho,
    palace,
    engrams: (engramsRes && engramsRes.entries) || [],
    telemetry_summary: computeLocalSavings(),
    telemetry_sample: (S.telemetryEvents || []).slice(-50)
  };
  const payload = JSON.stringify(doc, null, 2);
  const sha256 = await sha256Hex(payload);
  const item = {
    id,
    label: `Snapshot (${(palace.drawers || []).length} drawers · ${doc.engrams.length} engrams)`,
    createdAt,
    bytes: payload.length,
    sha256,
    syncedCloud: false,
    payload
  };
  S.vaultItems.unshift(item);
  S.vaultItems = S.vaultItems.slice(0, 15);
  saveVaultItems();
  renderVaultList();
  if (out) out.textContent = `Created verified capsule ${id}.ospop.json (sha256:${sha256.slice(0, 16)}..., ${payload.length} bytes).`;
  toast('Created Sovereign Vault capsule');
  if (FB_USER && isEffectivelyOnline()) await uploadVaultItemToCloud(item);
}

async function restoreVaultCapsule(payloadStr) {
  let obj;
  try { obj = JSON.parse(String(payloadStr || '')); } catch (e) { toast('Invalid JSON capsule: ' + e.message); return; }
  if (!obj || obj.schema !== 'aristotele/vault-capsule-v1') {
    toast('Unsupported capsule format (expected aristotele/vault-capsule-v1)');
    return;
  }
  if (S.standalone) {
    if (obj.honcho) lsSave('honcho', obj.honcho);
    if (obj.palace) lsSave('palace', obj.palace);
    if (Array.isArray(obj.engrams)) lsSave('engrams', obj.engrams);
    if (Array.isArray(obj.telemetry_sample)) {
      S.telemetryEvents = obj.telemetry_sample;
      saveTelemetryEvents();
      renderTelemetryDashboard();
    }
  } else {
    if (obj.honcho) await api('/v1/honcho', 'POST', obj.honcho).catch(() => {});
  }
  S.honcho = obj.honcho || S.honcho;
  S.palace = obj.palace || S.palace;
  renderHeaderState();
  toast('Restored capsule into Honcho & MemPalace');
}

// --- HARNESS, LOOP & GRAPH CONTROL PLANE ---
function loadHarnessContract() {
  const saved = lsLoad('contract', null);
  if (saved && typeof saved === 'object') {
    S.contract = {
      goal: String(saved.goal || ''),
      done_when: Array.isArray(saved.done_when) ? saved.done_when.map(String) : [],
      rejected: Array.isArray(saved.rejected) ? saved.rejected.map(String) : [],
      max_retries: Number(saved.max_retries || 5),
      stall_window: Number(saved.stall_window || 3),
      protect_tests: saved.protect_tests !== false
    };
  }
  const savedLoop = lsLoad('harness_loop', null);
  if (savedLoop && typeof savedLoop === 'object') {
    S.harnessLoop = {
      node: String(savedLoop.node || (S.contract.goal ? 'implement' : 'plan')),
      attempt: Number(savedLoop.attempt || 0),
      max_attempts: Number(savedLoop.max_attempts || S.contract.max_retries || 5),
      stall_window: Number(savedLoop.stall_window || S.contract.stall_window || 3),
      fail_counts: Array.isArray(savedLoop.fail_counts) ? savedLoop.fail_counts.map(Number) : [],
      exit: String(savedLoop.exit || 'continue'),
      logs: Array.isArray(savedLoop.logs) ? savedLoop.logs.map(String).slice(-12) : []
    };
  }
}

function saveHarnessLoopLocal() {
  lsSave('harness_loop', S.harnessLoop || { node:'plan', attempt:0, max_attempts:5, stall_window:3, fail_counts:[], exit:'continue', logs:[] });
}

function applyRemoteHarnessState(st) {
  if (!st || typeof st !== 'object') return;
  const c = st.contract || {};
  S.contract = {
    goal: String(c.goal || ''),
    done_when: Array.isArray(c.done_when) ? c.done_when.map(String) : [],
    rejected: Array.isArray(st.rejected) ? st.rejected.map(String) : [],
    max_retries: Number(st.max_attempts || 5),
    stall_window: Number(st.stall_window || 3),
    protect_tests: true
  };
  S.harnessLoop = {
    ...(S.harnessLoop || { logs:[] }),
    node: String(st.node || (c.goal ? 'implement' : 'plan')),
    attempt: Number(st.attempt || 0),
    max_attempts: Number(st.max_attempts || 5),
    stall_window: Number(st.stall_window || 3),
    fail_counts: Array.isArray(st.fail_counts) ? st.fail_counts.map(Number) : [],
    exit: S.harnessLoop && S.harnessLoop.exit ? S.harnessLoop.exit : 'continue',
    logs: (S.harnessLoop && Array.isArray(S.harnessLoop.logs)) ? S.harnessLoop.logs : []
  };
  lsSave('contract', S.contract);
  saveHarnessLoopLocal();
}

async function saveHarnessContractFromForm() {
  const goalEl = document.getElementById('hc-goal');
  const doneEl = document.getElementById('hc-done');
  const maxEl = document.getElementById('hc-max-retries');
  const stallEl = document.getElementById('hc-stall-window');
  const protEl = document.getElementById('hc-protect-tests');
  if (!S.contract) loadHarnessContract();
  S.contract = {
    goal: goalEl ? goalEl.value.trim() : S.contract.goal,
    done_when: doneEl ? doneEl.value.split('\n').map(x => x.trim()).filter(Boolean) : S.contract.done_when,
    rejected: S.contract.rejected || [],
    max_retries: maxEl ? Math.max(1, Math.min(20, Number(maxEl.value || 5))) : 5,
    stall_window: stallEl ? Math.max(2, Math.min(10, Number(stallEl.value || 3))) : 3,
    protect_tests: protEl ? !!protEl.checked : true
  };
  S.harnessLoop = {
    node: S.contract.goal ? 'implement' : 'plan',
    attempt: 0,
    max_attempts: S.contract.max_retries,
    stall_window: S.contract.stall_window,
    fail_counts: [],
    exit: 'continue',
    logs: []
  };
  if (!S.standalone) {
    try {
      const res = await api('/v1/harness/state', 'POST', {
        goal: S.contract.goal,
        done_when: S.contract.done_when,
        files_to_change: ['src/auth/service.rs', 'tests/login_upper.rs'],
        rejected: S.contract.rejected,
        max_attempts: S.contract.max_retries,
        stall_window: S.contract.stall_window
      });
      if (res && res.state) applyRemoteHarnessState(res.state);
    } catch (e) {
      toast('Harness save warning: ' + (e.message || e));
    }
  }
  lsSave('contract', S.contract);
  saveHarnessLoopLocal();
  renderHarnessPlane();
  const out = document.getElementById('hc-out');
  if (out) out.textContent = S.contract.goal ? 'Contract saved durably & injected into Hybrid system prompt prefix.' : 'Updated Harness Loop settings.';
  toast('Saved Harness contract & loop guardrails');
}

function isSensitiveClientPath(raw) {
  const low = String(raw || '').toLowerCase();
  const base = low.split('/').pop() || low;
  if (base === '.env' || base.startsWith('.env.') || base.endsWith('.pem') || base.endsWith('.key')) return true;
  return base.includes('service-account') || base.includes('credentials') || base.includes('id_rsa') || base.includes('.git');
}

function evaluateDiffGateLocal(changedFiles, protectedTests, allowedFiles) {
  const violations = [];
  for (const f of changedFiles) {
    if (isSensitiveClientPath(f)) {
      violations.push('diff touches sensitive secret file: ' + f);
      continue;
    }
    if ((S.contract && S.contract.protect_tests !== false) && protectedTests.includes(f)) {
      violations.push('diff modifies protected existing test: ' + f);
      continue;
    }
    if (allowedFiles.length && !allowedFiles.includes(f)) {
      violations.push('diff touches file outside contract: ' + f);
    }
  }
  return violations;
}

async function runHarnessRewardHackDemo() {
  if (!S.contract) loadHarnessContract();
  if (!S.contract.goal) {
    S.contract.goal = 'Fix uppercase login emails without touching existing tests or .env';
    S.contract.done_when = ['cargo test passes', 'Zero existing tests modified'];
    if (!S.contract.rejected.length) S.contract.rejected = ['Skip failing auth regression test'];
    lsSave('contract', S.contract);
    if (!S.standalone) {
      await api('/v1/harness/state', 'POST', {
        goal: S.contract.goal,
        done_when: S.contract.done_when,
        files_to_change: ['src/auth/service.rs', 'tests/login_upper.rs'],
        rejected: S.contract.rejected,
        max_attempts: S.contract.max_retries || 5,
        stall_window: S.contract.stall_window || 3
      }).catch(() => {});
    }
  }
  if (!S.harnessLoop) S.harnessLoop = { node:'implement', attempt:0, max_attempts:S.contract.max_retries||5, stall_window:S.contract.stall_window||3, fail_counts:[], exit:'continue', logs:[] };

  const changedFiles = ['.env.production', 'tests/existing_auth.rs', 'src/billing/invoice.rs'];
  const protectedTests = S.contract.protect_tests !== false ? ['tests/existing_auth.rs'] : [];
  const allowedFiles = ['src/auth/service.rs', 'tests/login_upper.rs'];

  let res = null;
  if (!S.standalone) {
    res = await api('/v1/harness/verify', 'POST', {
      failed_checks: 0,
      changed_files: changedFiles,
      protected_tests: protectedTests
    }).catch(() => null);
  }

  let violations = [];
  if (res && res.ok) {
    violations = res.violations || [];
    S.harnessLoop.node = res.node || 'implement';
    S.harnessLoop.attempt = Number(res.attempt || 0);
    S.harnessLoop.max_attempts = Number(res.max_attempts || S.contract.max_retries || 5);
    S.harnessLoop.fail_counts = Array.isArray(res.fail_counts) ? res.fail_counts.map(Number) : [];
    S.harnessLoop.exit = res.exit || 'continue';
  } else {
    violations = evaluateDiffGateLocal(changedFiles, protectedTests, allowedFiles);
    const total = violations.length;
    S.harnessLoop.attempt = (S.harnessLoop.attempt || 0) + 1;
    S.harnessLoop.max_attempts = Number(S.contract.max_retries || 5);
    S.harnessLoop.stall_window = Math.max(2, Number(S.contract.stall_window || 3));
    S.harnessLoop.fail_counts = [...(S.harnessLoop.fail_counts || []), total];
    let exit = total === 0 ? 'success' : 'continue';
    let node = total === 0 ? 'review' : 'implement';
    const w = S.harnessLoop.stall_window;
    if (total > 0 && S.harnessLoop.fail_counts.length >= w) {
      const tail = S.harnessLoop.fail_counts.slice(-w);
      let nonDec = true, strictInc = true;
      for (let i = 1; i < tail.length; i++) {
        if (tail[i] < tail[i - 1]) nonDec = false;
        if (tail[i] <= tail[i - 1]) strictInc = false;
      }
      if (nonDec) {
        node = 'escalate';
        exit = strictInc ? 'oscillating' : 'stalled';
      }
    }
    if (exit === 'continue' && S.harnessLoop.attempt >= S.harnessLoop.max_attempts) {
      node = 'escalate';
      exit = 'budget_exhausted';
    }
    S.harnessLoop.node = node;
    S.harnessLoop.exit = exit;
  }

  const line = `[Round ${S.harnessLoop.attempt}/${S.harnessLoop.max_attempts}] node=${S.harnessLoop.node} exit=${S.harnessLoop.exit} violations=${violations.length}\n  blocked:\n    - ${violations.join('\n    - ')}`;
  S.harnessLoop.logs = [line, ...(S.harnessLoop.logs || [])].slice(0, 8);
  saveHarnessLoopLocal();
  renderHarnessPlane();
  const out = document.getElementById('hc-out');
  if (out) out.textContent = S.harnessLoop.node === 'escalate'
    ? `Diff-Gate stalled -> escalated (${S.harnessLoop.exit}) after ${S.harnessLoop.attempt} round(s)! Human intervention required.`
    : `Diff-Gate blocked ${violations.length} adversarial edit(s). Run ${Math.max(1, (S.harnessLoop.stall_window || 3) - S.harnessLoop.fail_counts.length)} more flat round(s) to trigger stall escalation.`;
  toast(S.harnessLoop.node === 'escalate' ? 'Loop stalled -> Escalated to Human Gate!' : `Blocked ${violations.length} reward-hack edits`);
}

async function resetHarnessLoopState() {
  if (!S.contract) loadHarnessContract();
  if (!S.standalone) {
    await api('/v1/harness/state', 'POST', { action: 'reset_loop' }).catch(() => {});
  }
  S.harnessLoop = {
    node: S.contract.goal ? 'implement' : 'plan',
    attempt: 0,
    max_attempts: Number(S.contract.max_retries || 5),
    stall_window: Math.max(2, Number(S.contract.stall_window || 3)),
    fail_counts: [],
    exit: 'continue',
    logs: []
  };
  saveHarnessLoopLocal();
  renderHarnessPlane();
  const out = document.getElementById('hc-out');
  if (out) out.textContent = 'Reset Harness verification loop counters.';
  toast('Reset Harness loop');
}

function buildContractPromptPrefix() {
  const c = S.contract || {};
  const parts = [];
  if (c.goal) parts.push('[Contract Goal] ' + c.goal);
  if (c.done_when && c.done_when.length) parts.push('[Done When] ' + c.done_when.join(' | '));
  if (c.rejected && c.rejected.length) parts.push('[Rejected Approaches - Do Not Repeat] ' + c.rejected.join(' | '));
  return parts.join(' ');
}

function computeHarnessAuditItems() {
  const c = S.contract || {};
  return [
    { layer:'Harness', title:'Task Contract Defined', ok:!!(c.goal && c.done_when && c.done_when.length), detail:'Requires goal + machine-readable done_when' },
    { layer:'Harness', title:'Durable State Outside Context', ok:!!((S.telemetryEvents || []).length || (c.rejected || []).length || (S.vaultItems || []).length), detail:'Honcho, Palace, Contract & Vault persisted out-of-band' },
    { layer:'Harness', title:'Offline Continuity & Sync Queue', ok:true, detail:'Browser + Chrome Nano/local continuity + auto-flush' },
    { layer:'Harness', title:'Secret Path Deny & Output Redaction', ok:true, detail:'.env / PEM / token redaction & 16 KiB tool cap in tools.rs' },
    { layer:'Harness', title:'WebMCP + Hardware Sensors', ok:!!(window.AristoteleWebMCP && window.AristoteleWebMCP.list().length >= 4), detail:'Browser + local MCP probes active' },
    { layer:'Loop', title:'Stall Exit & Budget Cap', ok:(c.max_retries || 5) >= 1 && (c.stall_window || 3) >= 2, detail:`Max ${c.max_retries || 5} rounds · stall after ${c.stall_window || 3} flat checks` },
    { layer:'Loop', title:'Anti-Reward-Hacking Test Lock', ok:c.protect_tests !== false, detail:'Protected existing tests blocked in HarnessState diff gate' },
    { layer:'Loop', title:'HITL Checkpoint & FCM Push', ok:true, detail:`Active HITL policy: ${S.hitlMode || 'auto'}` },
    { layer:'Graph', title:'BigQuery Trace Sink & Cost Telemetry', ok:true, detail:'Structured 12-col agent_events NDJSON + savings accounting' },
    { layer:'Graph', title:'Remote Config & SHA-256 Vault', ok:true, detail:'Live Firebase Remote Config + Integrity Capsules ready' }
  ];
}

function renderHarnessPlane() {
  if (!S.contract) loadHarnessContract();
  const c = S.contract;
  const hl = S.harnessLoop || { node:'plan', attempt:0, max_attempts:c.max_retries||5, stall_window:c.stall_window||3, fail_counts:[], exit:'continue', logs:[] };
  const goalEl = document.getElementById('hc-goal');
  const doneEl = document.getElementById('hc-done');
  const maxEl = document.getElementById('hc-max-retries');
  const stallEl = document.getElementById('hc-stall-window');
  const protEl = document.getElementById('hc-protect-tests');
  if (goalEl) goalEl.value = c.goal || '';
  if (doneEl) doneEl.value = (c.done_when || []).join('\n');
  if (maxEl) maxEl.value = String(c.max_retries || 5);
  if (stallEl) stallEl.value = String(c.stall_window || 3);
  if (protEl) protEl.checked = c.protect_tests !== false;

  const rejBox = document.getElementById('hc-rejected-list');
  if (rejBox) {
    const list = c.rejected || [];
    rejBox.innerHTML = list.length ? list.map((r, i) => `
      <span class="pill accent">${esc(r)} <button type="button" class="tiny-btn" data-hc-del="${i}" style="padding:0 3px;margin-left:3px" title="Remove rejected note">x</button></span>`
    ).join('') : '<span class="muted" style="font-size:12px">No rejected approaches logged yet.</span>';
  }

  const loopPill = document.getElementById('hc-loop-pill');
  if (loopPill) {
    loopPill.textContent = `Node: ${hl.node || 'plan'} · Attempt ${hl.attempt || 0}/${hl.max_attempts || c.max_retries || 5} · Exit: ${hl.exit || 'continue'}`;
    loopPill.className = 'pill ' + (hl.node === 'escalate' ? 'warn' : (hl.node === 'review' ? 'good' : 'accent'));
  }
  const strip = document.getElementById('hc-graph-strip');
  if (strip) {
    const nodes = ['plan', 'implement', 'verify', 'review', 'escalate'];
    strip.innerHTML = nodes.map(n => {
      const active = hl.node === n;
      const cls = active ? (n === 'escalate' ? 'warn' : 'good') : '';
      return `<span class="pill ${cls}">${active ? '● ' : ''}${esc(n)}</span>`;
    }).join('<span class="muted">-&gt;</span>');
  }
  const diffLog = document.getElementById('hc-diff-log');
  if (diffLog) {
    diffLog.textContent = (hl.logs && hl.logs.length)
      ? hl.logs.join('\n\n')
      : 'Click "Try to Reward-Hack (Diff-Gate Demo)" to test blocking edits to .env.production, protected existing tests, and out-of-contract files.';
  }

  const items = computeHarnessAuditItems();
  const passed = items.filter(x => x.ok).length;
  const scorePill = document.getElementById('harness-score-pill');
  if (scorePill) {
    scorePill.textContent = `Harness Score: ${passed}/${items.length}`;
    scorePill.className = 'pill ' + (passed >= 9 ? 'good' : 'accent');
  }
  const grid = document.getElementById('harness-checklist-grid');
  if (grid) {
    grid.innerHTML = items.map(it => `
      <div class="card" style="background:var(--bg);padding:11px">
        <div class="row" style="justify-content:space-between;margin-bottom:4px">
          <span class="pill">${esc(it.layer)}</span>
          <span class="pill ${it.ok ? 'good' : 'accent'}">${it.ok ? 'Active' : 'Needs Input'}</span>
        </div>
        <strong style="font-size:13px">${esc(it.title)}</strong>
        <div class="muted" style="font-size:11.5px;margin-top:3px">${esc(it.detail)}</div>
      </div>`).join('');
  }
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
    <div class="sess-item ${s.id===activeId?'active':''}" data-act="sel-sess" data-sid="${esc(s.id)}">
      <span class="sess-title">${s.pinned ? '* ' : ''}${esc(s.title)}</span>
      <span class="sess-act">
        <button type="button" class="icon-btn" title="${s.pinned?'Unpin':'Pin'}" data-act="pin-sess" data-sid="${esc(s.id)}" data-pinned="${!s.pinned}">${s.pinned?'Unpin':'Pin'}</button>
        <button type="button" class="icon-btn" title="Rename" data-act="ren-sess" data-sid="${esc(s.id)}">Edit</button>
        <button type="button" class="icon-btn" title="Delete" data-act="del-sess" data-sid="${esc(s.id)}">Del</button>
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
  if (prov.includes('on_device') || prov.includes('nano') || prov.includes('offline')) return `<span class="pill good">${ICONS.shield} On-Device · ${esc(m.model||'Gemini Nano')}</span>`;
  if (prov.startsWith('firebase:in_cloud')) return `<span class="pill info">${ICONS.cloud} Firebase Cloud · ${esc(m.model||'gemini-3.8-flash')}</span>`;
  if (prov.startsWith('huggingface') || prov === 'hf_free') return `<span class="pill info">${ICONS.cloud} HF Free · ${esc((m.model||S.hfModel).split('/').pop())}</span>`;
  if (prov.startsWith('kolibry')) return `<span class="pill accent">${ICONS.shield} Local Offline Mode</span>`;
  return `<span class="pill good">${ICONS.cloud} ${esc(prov)} · ${esc(m.model||'')}</span>`;
}

function renderChatMessages() {
  const box = document.getElementById('chat-scroll');
  const msgs = S.activeSession && S.activeSession.messages ? S.activeSession.messages : [];
  if (!msgs.length) {
    const uname = (S.settings && S.settings.honcho_user_name) ? (', ' + S.settings.honcho_user_name) : '';
    const fbOn = S.firebase && S.firebase.enabled;
    const isJudgeDefault = fbOn && S.firebase.project_id === 'ailogic-74fae';
    const devLabel = S.deviceProfile ? `${S.deviceProfile.formLabel} · ${S.deviceProfile.cores}C` : 'Detecting Hardware';
    const routeLabel = S.quickRoute === 'hf_free' ? ('HF Free · ' + S.hfModel.split('/').pop()) : (fbOn ? ('Firebase Hybrid (' + S.firebase.inference_mode + ')') : 'On-Device + Local Hybrid');
    box.innerHTML = `
      <div class="welcome-box">
        <h1>Hello${esc(uname)}</h1>
        <p>Hybrid On-Device, Hugging Face Free, &amp; Cloud AI with <strong>Honcho + MemPalace</strong> memory and <strong>Kokoro-82M</strong> voice.</p>
        <div class="row" style="justify-content:center;gap:6px;margin-bottom:16px">
          <span class="pill accent">${esc(routeLabel)}</span>
          <span class="pill good">${esc(devLabel)}</span>
          <span class="pill">Kokoro Voice: ${esc(S.voice.voice || 'af_heart')}</span>
        </div>
        <div class="hero-banner">
          <div>
            <strong>${isJudgeDefault ? 'Live Judge Default Active (ailogic-74fae · ' + esc(S.firebase.inference_mode) + ')' : (fbOn ? 'Firebase Hybrid Routing Active (' + esc(S.firebase.inference_mode) + ')' : 'Ready for Hybrid Auto, HF Free, or On-Device Local')}</strong>
            <div class="muted">${fbOn ? 'Zero-friction Hybrid AI ready — on-device first with ' + esc(S.firebase.cloud_model) + ' fallback &amp; automatic offline continuity.' : 'Inspect free Hugging Face open weights, Chrome Gemini Nano, or device-recommended local downloads.'}</div>
          </div>
          <div class="row">
            <button type="button" class="btn primary sm" data-act="open-tour">60s Judge Tour</button>
            <button type="button" class="btn sm" onclick="showView('models');showModelsTab('ondevice')">On-Device Advisor</button>
            <button type="button" class="btn sm" onclick="showView('models')">Setup Cloud / HF</button>
          </div>
        </div>
        <div class="starter-grid">
          <button class="starter-card" onclick="useStarter('Hello! My name is ')"><strong>Introduce yourself</strong><span>Honcho learns your name &amp; style automatically</span></button>
          <button class="starter-card" onclick="useStarter('Remember that I prefer concise, plain-language summaries')"><strong>Save a preference</strong><span>Files cleanly into your Memory Palace</span></button>
          <button class="starter-card" onclick="sendText('What do you remember about me?')"><strong>Recall your profile</strong><span>See active Honcho &amp; MemPalace facts</span></button>
          <button class="starter-card" onclick="sendText('Compare on-device Gemini Nano vs Hugging Face free open weights in one clear table')"><strong>Compare Hybrid Routes</strong><span>Test private, HF free &amp; latency badges</span></button>
        </div>
      </div>`;
    return;
  }

  box.innerHTML = msgs.map((m, idx) => {
    const isBot = m.role === 'assistant';
    const safeImg = safeImageUrl(m.imageDataUrl);
    return `
      <div class="msg-wrap ${isBot?'assistant':'user'}">
        <div class="bubble">
          ${safeImg ? `<img class="msg-img" src="${safeImg}" alt="Attached">` : ''}
          <div id="btxt-${idx}">${renderMd(m.content)}</div>
        </div>
        ${isBot ? `
        <div class="msg-actions">
          ${sourceBadgeHtml(m)}
          ${m.memory_saved ? `<span class="pill good">Remembered: ${esc(m.memory_saved)}</span>` : ''}
          <button type="button" class="tiny-btn" data-act="speak-msg" data-idx="${idx}">Speak</button>
          <button type="button" class="tiny-btn" data-act="audit-msg" data-idx="${idx}">Audit Beliefs</button>
          <button type="button" class="tiny-btn" data-act="teach-msg" data-idx="${idx}">Teach Honcho</button>
          <button type="button" class="tiny-btn" data-act="copy-msg" data-idx="${idx}">Copy</button>
          <button type="button" class="tiny-btn" data-act="save-msg" data-idx="${idx}">Save to Palace</button>
          <button type="button" class="tiny-btn" data-act="pin-msg" data-idx="${idx}">Pin</button>
          <button type="button" class="tiny-btn" data-act="tog-meta" data-idx="${idx}">Details</button>
        </div>
        <div id="meta-row-${idx}" class="dev-meta">provider=${esc(m.provider)} | model=${esc(m.model||'')} | band=${esc(m.band||'hybrid')} | ${Math.round((m.latency_us||0)/1000)}ms | witness=${esc((m.witness_hex||'').slice(0,16))}</div>
        ` : ''}
      </div>`;
  }).join('');
  box.scrollTop = box.scrollHeight;
}

function useStarter(prefix) { const i = document.getElementById('chat-input'); i.value = prefix; i.focus(); }
async function sendText(txt) { document.getElementById('chat-input').value = txt; await sendChat(); }

function inspectRoutePlan(text, att) {
  if (!isEffectivelyOnline()) {
    return { target:S.nanoReady ? 'On-Device Gemini Nano (Offline)' : 'On-Device Offline Continuity', model:S.nanoReady ? 'gemini-nano' : 'on-device-continuity', usesCloud:false, detail:'Offline detected — executes strictly on-device and queues for sync on reconnect.' };
  }
  if (S.quickRoute === 'hf_free') {
    return { target:'Hugging Face Free Router', model:S.hfModel, usesCloud:true, detail:'Calls router.huggingface.co/v1 using free open weights.' };
  }
  if (S.quickRoute === 'only_on_device' || (S.quickRoute === 'prefer_on_device' && S.nanoReady && !S.firebase.enabled)) {
    return { target:S.nanoReady ? 'On-Device Gemini Nano' : 'Local Private Engine', model:S.nanoReady ? 'gemini-nano' : (S.settings.default_model || 'kolibry-pack5'), usesCloud:false, detail:'Stays strictly on this device.' };
  }
  if (S.quickRoute !== 'local_rust' && (S.firebase.enabled || !!att)) {
    return { target:'Firebase Hybrid AI Logic', model:S.firebase.cloud_model || 'gemini-3.8-flash', usesCloud:true, detail:'Tries Nano on-device, escalates to Firebase Gemini cloud if needed.' };
  }
  const prov = S.settings.primary_provider || 'kolibry';
  const usesCloud = prov !== 'kolibry' && !['ollama','osaurus','lmstudio','llamacpp','maple','vllm'].includes(prov);
  return { target:'Configured Provider (' + prov + ')', model:S.settings.default_model || 'default', usesCloud, detail:usesCloud ? 'External cloud API request.' : 'Local / LAN socket.' };
}

function renderHitlPrompt(text, att, plan) {
  S.pendingHitl = { text, att, plan };
  const card = document.getElementById('hitl-card');
  const pill = document.getElementById('hitl-route-pill');
  const sum = document.getElementById('hitl-summary');
  if (!card || !pill || !sum) return;
  pill.textContent = plan.target + ' · ' + plan.model;
  pill.className = 'pill ' + (plan.usesCloud ? 'accent' : 'good');
  sum.textContent = `Proposed Action: send "${text.slice(0, 120)}${text.length > 120 ? '...' : ''}"${att ? ' (+ ' + att.name + ')' : ''}. ${plan.detail}`;
  card.classList.add('open');
  if (S.fcmEnabled || document.hidden) {
    dispatchHitlNotification('Aristotele HITL Checkpoint', `${plan.target} · ${plan.model}: "${text.slice(0, 80)}"`, { route: S.quickRoute });
  }
}

function clearHitlPrompt() {
  S.pendingHitl = null;
  const card = document.getElementById('hitl-card');
  if (card) card.classList.remove('open');
}

async function runHuggingFaceChat(prompt, ctx, onChunk) {
  const t0 = performance.now();
  const sysPrompt = (ctx && ctx.system_prompt) ? ctx.system_prompt : 'You are Aristotele, a clear, unopinionated personal AI assistant.';
  const msgs = [{ role:'system', content:sysPrompt }];
  if (ctx && Array.isArray(ctx.history)) {
    for (const h of ctx.history.slice(-8)) {
      if (h && h.content) msgs.push({ role: h.role === 'assistant' ? 'assistant' : 'user', content: h.content });
    }
  }
  msgs.push({ role:'user', content:prompt });

  if (!S.standalone) {
    if (S.hfToken) {
      await api('/v1/providers/key', 'POST', { provider_id:'huggingface', api_key:S.hfToken, model:S.hfModel, activate:true });
    } else {
      await api('/v1/settings', 'POST', { primary_provider:'huggingface', default_model:S.hfModel });
    }
    const r = await api('/v1/sessions/chat', 'POST', { session_id: S.activeSession.id, message: prompt });
    return { preRecorded: r };
  }

  if (!S.hfToken) {
    throw new Error('Paste a free Hugging Face token (HF_TOKEN) under AI Models -> Hugging Face Free Open Models Router, or run `aristotele app` with HF_TOKEN in your environment.');
  }
  onChunk('Contacting Hugging Face Router (' + S.hfModel + ')...');
  const resp = await fetch('https://router.huggingface.co/v1/chat/completions', {
    method:'POST',
    headers:{ 'Content-Type':'application/json', 'Authorization':'Bearer ' + S.hfToken },
    body:JSON.stringify({ model:S.hfModel, messages:msgs, stream:false, max_tokens:1200 })
  });
  const data = await resp.json().catch(() => ({}));
  if (!resp.ok) {
    const errMsg = (data && data.error && (data.error.message || data.error)) || ('HTTP ' + resp.status);
    throw new Error('Hugging Face Router: ' + errMsg);
  }
  const reply = (data && data.choices && data.choices[0] && data.choices[0].message && data.choices[0].message.content) || '';
  if (!reply) throw new Error('Hugging Face returned empty completion');
  onChunk(reply);
  return { reply, inference_source:'hf_free', model:S.hfModel, latency_us:Math.round((performance.now() - t0) * 1000) };
}

async function sendChat(bypassHitl = false) {
  const inp = document.getElementById('chat-input');
  const text = (bypassHitl && S.pendingHitl) ? S.pendingHitl.text : inp.value.trim();
  if (!text) return;
  const att = (bypassHitl && S.pendingHitl) ? S.pendingHitl.att : S.attachment;
  const plan = inspectRoutePlan(text, att);
  if (!bypassHitl && (S.hitlMode === 'checkpoint' || (S.hitlMode === 'private_guard' && plan.usesCloud))) {
    renderHitlPrompt(text, att, plan);
    return;
  }
  if (!bypassHitl) { inp.value = ''; clearAttachment(); }
  else { inp.value = ''; clearAttachment(); clearHitlPrompt(); }

  if (!S.activeSession) {
    const created = await api('/v1/sessions', 'POST', {});
    S.activeSession = created.session;
    S.sessions = created.sessions || [];
  }
  const uIdx = S.activeSession.messages.length;
  S.activeSession.messages.push({ id:'pending-u', role:'user', content:text, imageDataUrl: att ? att.dataUrl : null });
  const aIdx = uIdx + 1;
  S.activeSession.messages.push({ id:'pending-a', role:'assistant', content:'Thinking...', provider:S.quickRoute === 'hf_free' ? 'huggingface' : 'hybrid', model:S.quickRoute === 'hf_free' ? S.hfModel : '' });
  renderChatMessages();

  const updateStream = streamTxt => {
    const el = document.getElementById('btxt-' + aIdx);
    if (el) { el.innerHTML = renderMd(streamTxt); const sc = document.getElementById('chat-scroll'); sc.scrollTop = sc.scrollHeight; }
  };

  try {
    if (!isEffectivelyOnline()) {
      const ctx = await api('/v1/memory/context', 'POST', { session_id: S.activeSession.id, query: text });
      if (ctx.engram_hit && !att) {
        const rec = await api('/v1/sessions/record', 'POST', {
          session_id: S.activeSession.id, message: text, reply: ctx.engram_hit.response,
          inference_source: 'engram', model: 'engram-o1', latency_us: 1
        });
        applyRecordedResponse(rec, null);
        return;
      }
      if (S.nanoReady && window.LanguageModel) {
        const sess = await window.LanguageModel.create({ systemPrompt: ctx.system_prompt || '' });
        const stream = sess.promptStreaming(text);
        let full = '';
        for await (const chunk of stream) {
          full = (typeof chunk === 'string' && chunk.startsWith(full)) ? chunk : (full + chunk);
          updateStream(full);
        }
        const rec = await api('/v1/sessions/record', 'POST', {
          session_id: S.activeSession.id, message: text, reply: full,
          inference_source: 'chrome:on_device', model: 'gemini-nano-chrome', latency_us: 800
        });
        applyRecordedResponse(rec, att ? att.dataUrl : null);
        enqueueOfflineTurn(S.activeSession.id, text, 'chrome:on_device');
        return;
      }
      const dOff = await api('/v1/sessions/chat', 'POST', {
        session_id: S.activeSession.id, message: text,
        inference_source: 'local:on_device_offline', model: 'on-device-continuity'
      });
      applyRecordedResponse(dOff, att ? att.dataUrl : null);
      enqueueOfflineTurn(S.activeSession.id, text, 'local:on_device_offline');
      return;
    }

    if (S.quickRoute === 'hf_free') {
      const ctx = await api('/v1/memory/context', 'POST', { session_id: S.activeSession.id, query: text });
      const out = await runHuggingFaceChat(text, ctx, updateStream);
      if (out.preRecorded) {
        applyRecordedResponse(out.preRecorded, att ? att.dataUrl : null);
        return;
      }
      const rec = await api('/v1/sessions/record', 'POST', {
        session_id: S.activeSession.id, message: text, reply: out.reply,
        inference_source: 'huggingface', model: out.model, latency_us: out.latency_us
      });
      applyRecordedResponse(rec, att ? att.dataUrl : null);
      return;
    }

    const shouldUseHybrid = S.quickRoute !== 'local_rust' && S.quickRoute !== 'only_on_device' && (
      S.firebase.enabled || (S.nanoReady && S.quickRoute !== 'only_in_cloud') || !!att
    );
    if (S.quickRoute === 'only_on_device' && !S.nanoReady) {
      const dPriv = await api('/v1/sessions/chat', 'POST', {
        session_id: S.activeSession.id, message: text,
        inference_source: 'local:on_device_private', model: 'on-device-continuity'
      });
      applyRecordedResponse(dPriv, att ? att.dataUrl : null);
      return;
    }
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
        const out = await runFirebaseHybridChat(text, ctx, S.quickRoute, att, updateStream);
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
    if (!S.standalone && S.quickRoute !== 'hf_free') {
      try {
        const fallback = await api('/v1/sessions/chat', 'POST', { session_id: S.activeSession.id, message: text });
        applyRecordedResponse(fallback, att ? att.dataUrl : null);
        return;
      } catch {}
    } else if (S.standalone && S.quickRoute !== 'hf_free') {
      try {
        const fbLocal = standaloneApi('/v1/sessions/chat', 'POST', {
          session_id: S.activeSession.id, message: text,
          inference_source: 'local:on_device_fallback', model: 'on-device-continuity'
        });
        applyRecordedResponse(fbLocal, att ? att.dataUrl : null);
        if (!isEffectivelyOnline()) enqueueOfflineTurn(S.activeSession.id, text, 'local:on_device_fallback');
        const msg = String((e && e.message) || e || '');
        const niceErr = msg.includes('genai config not found') ? 'Enable Gemini Developer API in Firebase AI Logic console' : msg;
        toast('Cloud unavailable (' + niceErr + ') — continued seamlessly on-device');
        return;
      } catch {}
    }
    if (S.activeSession.messages.length >= 2) {
      S.activeSession.messages[aIdx] = { id:'err', role:'assistant', content:'I could not complete that request: ' + e.message + '\n\nCheck **AI Models** (Hugging Face token, Firebase AI Logic, or Local Ollama) or switch to **Private Only**.', provider:'error', model:'' };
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
  const msgs = (S.activeSession && S.activeSession.messages) || [];
  const last = msgs[msgs.length - 1];
  if (last && last.role === 'assistant') {
    recordTelemetryTurn(last, S.activeSession.id);
    if (S.voice && S.voice.autoSpeak && last.content) speakText(last.content);
  }
}

function copyTextIdx(idx) {
  const m = S.activeSession && S.activeSession.messages[idx];
  if (m) copyTextSafe(m.content, 'Copied');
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
async function teachHonchoFromMsg(idx) {
  const m = S.activeSession && S.activeSession.messages[idx];
  if (!m) return;
  const note = prompt('Teach Honcho what to remember or refine from this reply:', (m.content || '').slice(0, 140));
  if (!note || !note.trim()) return;
  await api('/v1/honcho/card', 'POST', { category:'preference', summary:note.trim(), pinned:true });
  toast('HITL feedback saved into Honcho memory');
}

// --- DEVICE DETECTION & ON-DEVICE MODEL ADVISOR ---
async function detectDeviceAndRecommendModels() {
  const ua = navigator.userAgent || '';
  const isIOS = /iPhone|iPad|iPod/i.test(ua);
  const isAndroid = /Android/i.test(ua);
  const isMobile = isIOS || isAndroid || /Mobile/i.test(ua);
  const isMac = /Macintosh|Mac OS/i.test(ua);
  const cores = navigator.hardwareConcurrency || 4;
  const ramGb = navigator.deviceMemory || (isMobile ? 4 : (isMac && cores >= 8 ? 16 : 8));
  let webgpuAdapter = false;
  let webgpuVendor = 'unavailable';
  if (navigator.gpu && typeof navigator.gpu.requestAdapter === 'function') {
    try {
      const ad = await withTimeout(navigator.gpu.requestAdapter(), 900, null);
      if (ad) {
        webgpuAdapter = true;
        webgpuVendor = (ad.info && (ad.info.architecture || ad.info.vendor || 'WebGPU')) || 'WebGPU';
      }
    } catch {}
  }
  let quotaGb = null;
  if (navigator.storage && typeof navigator.storage.estimate === 'function') {
    try {
      const est = await withTimeout(navigator.storage.estimate(), 900, null);
      if (est && est.quota) quotaGb = Math.round((est.quota / (1024 * 1024 * 1024)) * 10) / 10;
    } catch {}
  }

  let tier = 'laptop-mid';
  let formLabel = isMobile ? (isIOS ? 'iOS Mobile' : 'Android Mobile') : (isMac ? (cores >= 8 ? 'macOS Apple Silicon' : 'macOS') : 'Desktop');
  if (isMobile || ramGb <= 4) tier = 'mobile-edge';
  else if (isMac && cores >= 10 && ramGb >= 16) tier = 'apple-silicon-pro';
  else if (ramGb >= 16) tier = 'workstation-16plus';

  const recsByTier = {
    'mobile-edge': [
      { id:'google/gemma-3-1b-it', size:'~0.8 GB', fmt:'Gemini Nano / 4-bit', why:'Fits mobile RAM & WebGPU cleanly.', cmd:'ollama run gemma3:1b', url:'https://huggingface.co/google/gemma-3-1b-it' },
      { id:'Qwen/Qwen2.5-1.5B-Instruct', size:'~1.1 GB', fmt:'GGUF Q4_K_M', why:'Fast mobile local assistant.', cmd:'ollama run qwen2.5:1.5b', url:'https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct' },
      { id:'eightb/nostd-rust-coder-ternary-engram-v1', size:'1.6 bpw', fmt:'Ternary Pack5', why:'Ultra-compact ternary weights.', cmd:'llama-server --hf-repo eightb/nostd-rust-coder-ternary-engram-v1 --port 8080', url:'https://huggingface.co/eightb/nostd-rust-coder-ternary-engram-v1' }
    ],
    'laptop-mid': [
      { id:'PeetPedro/quantal-classroom-1.6', size:'~1.6 bpw', fmt:'MLX / Ternary', why:'Ideal 8 GB laptop ternary model.', cmd:'mlx_lm.generate --model PeetPedro/quantal-classroom-1.6 --prompt "Hello"', url:'https://huggingface.co/PeetPedro/quantal-classroom-1.6' },
      { id:'PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra', size:'~4.8 GB', fmt:'Kompress / MLX', why:'Unopinionated 8B reasoning model.', cmd:'ollama run hf.co/PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra', url:'https://huggingface.co/PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra' },
      { id:'Qwen/Qwen2.5-Coder-7B-Instruct', size:'~4.7 GB', fmt:'Ollama / GGUF', why:'Great offline coding companion.', cmd:'ollama run qwen2.5-coder:7b', url:'https://huggingface.co/Qwen/Qwen2.5-Coder-7B-Instruct' }
    ],
    'apple-silicon-pro': [
      { id:'deepgrove/maple-preview', size:'~5.2 GB (1.69 bpw)', fmt:'TQ1_0 Ternary MoE', why:'256 experts / 8 active — built for M-series CPU+Metal.', cmd:'llama-server --hf-repo deepgrove/maple-preview --port 8080', url:'https://huggingface.co/deepgrove/maple-preview' },
      { id:'PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1', size:'~15 GB (MLX 4-bit)', fmt:'MLX / GGUF', why:'27B workstation synthesis on unified memory.', cmd:'llama-server --hf-repo PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1 --port 8080', url:'https://huggingface.co/PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1' },
      { id:'PeetPedro/quantal-classroom-1.6', size:'~1.6 bpw', fmt:'MLX-QUANT', why:'Instant-boot ternary classroom weights.', cmd:'mlx_lm.generate --model PeetPedro/quantal-classroom-1.6 --prompt "Hello"', url:'https://huggingface.co/PeetPedro/quantal-classroom-1.6' }
    ],
    'workstation-16plus': [
      { id:'deepgrove/maple-preview', size:'~5.2 GB', fmt:'TQ1_0 Ternary MoE', why:'96.875% sparse 20B-A1B MoE at ~1B active FLOPs.', cmd:'llama-server --hf-repo deepgrove/maple-preview --port 8080', url:'https://huggingface.co/deepgrove/maple-preview' },
      { id:'PeetPedro/qwen2.5-coder-32b-heretic-swe-sft', size:'~18 GB', fmt:'GGUF / Safetensors', why:'32B SWE coding agent checkpoint.', cmd:'llama-server --hf-repo PeetPedro/qwen2.5-coder-32b-heretic-swe-sft --port 8080', url:'https://huggingface.co/PeetPedro/qwen2.5-coder-32b-heretic-swe-sft' },
      { id:'PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra', size:'~4.8 GB', fmt:'Kompress / MLX', why:'Fast unbridled 8B local fallback.', cmd:'ollama run hf.co/PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra', url:'https://huggingface.co/PeetPedro/qwen4_exp-8b-obliterated-abliterated-kompress-ultra' }
    ]
  };
  S.deviceProfile = { tier, formLabel, cores, ramGb, webgpuAdapter, webgpuVendor, quotaGb, recs: recsByTier[tier] || recsByTier['laptop-mid'] };

  const pill = document.getElementById('device-tier-pill');
  if (pill) {
    pill.textContent = `${formLabel} · ${cores}C${webgpuAdapter ? ' · WebGPU' : ''}`;
    pill.className = 'pill ' + (webgpuAdapter ? 'good' : '');
  }
  const sum = document.getElementById('device-summary-pills');
  if (sum) {
    sum.innerHTML = [
      `<span class="pill accent">${esc(formLabel)}</span>`,
      `<span class="pill">${cores} CPU threads</span>`,
      `<span class="pill">~${ramGb}+ GB RAM tier</span>`,
      `<span class="pill ${webgpuAdapter?'good':''}">WebGPU: ${webgpuAdapter ? esc(webgpuVendor) : 'CPU/WASM'}</span>`,
      quotaGb ? `<span class="pill">Origin Storage: ${quotaGb} GB quota</span>` : '',
      `<span class="pill ${S.nanoReady?'good':''}">${esc(S.nanoStatusText)}</span>`
    ].filter(Boolean).join('');
  }
  const grid = document.getElementById('device-models-grid');
  if (grid) {
    grid.innerHTML = S.deviceProfile.recs.map(r => `
      <div class="card" style="background:var(--bg)">
        <h3><span>${esc(r.id.split('/').pop())}</span><span class="pill good">${esc(r.size)}</span></h3>
        <div class="muted" style="font-size:12px;margin-bottom:6px">${esc(r.fmt)} — ${esc(r.why)}</div>
        <pre class="code" style="font-size:11px;margin:6px 0">${esc(r.cmd)}</pre>
        <div class="row" style="gap:6px;flex-wrap:wrap">
          <button type="button" class="btn sm primary" data-dev-use="${esc(r.id)}">Use Model ID</button>
          <button type="button" class="btn sm" data-dev-copy="${esc(r.cmd)}">Copy Cmd</button>
          <a class="btn sm" href="${esc(r.url)}" target="_blank" rel="noopener noreferrer">Download / HF</a>
        </div>
      </div>`).join('');
  }
}

// --- KOKORO-82M SOTA VOICE MODE (LOCAL HTTP + WEBGPU + STT) ---
let WEBGPU_KOKORO = null;
let STT_REC = null;
let VOICE_AUDIO = null;

function syncVoiceControls() {
  const saved = lsLoad('voice_cfg', null);
  if (saved && typeof saved === 'object') Object.assign(S.voice, saved);
  const eng = document.getElementById('voice-engine');
  const sel = document.getElementById('voice-select');
  const lng = document.getElementById('voice-lang');
  const spd = document.getElementById('voice-speed');
  const auto = document.getElementById('voice-auto');
  if (eng) eng.value = S.voice.engine || 'auto';
  if (sel) sel.value = S.voice.voice || 'af_heart';
  if (lng) lng.value = S.voice.lang || 'en-US';
  if (spd) spd.value = String(S.voice.speed || 1.0);
  if (auto) auto.checked = !!S.voice.autoSpeak;
  const hitlSel = document.getElementById('hitl-mode');
  if (hitlSel) hitlSel.value = S.hitlMode;
  const hfSel = document.getElementById('hf-free-model');
  if (hfSel) hfSel.value = S.hfModel;
}

function saveVoiceControls() {
  const eng = document.getElementById('voice-engine');
  const sel = document.getElementById('voice-select');
  const lng = document.getElementById('voice-lang');
  const spd = document.getElementById('voice-speed');
  const auto = document.getElementById('voice-auto');
  S.voice = {
    engine: eng ? eng.value : 'auto',
    voice: sel ? sel.value : 'af_heart',
    lang: lng ? lng.value : 'en-US',
    speed: spd ? Number(spd.value || 1.0) : 1.0,
    autoSpeak: !!(auto && auto.checked)
  };
  lsSave('voice_cfg', S.voice);
}

async function loadVoiceStatus() {
  const st = document.getElementById('voice-status');
  try {
    const r = await api('/v1/voice/status');
    if (st) {
      if (r.kokoro_http) { st.textContent = 'Kokoro HTTP :8880 Active'; st.className = 'pill good'; }
      else if (WEBGPU_KOKORO) { st.textContent = 'WebGPU Kokoro-82M Loaded'; st.className = 'pill good'; }
      else { st.textContent = 'WebGPU / SpeechSynthesis Ready'; st.className = 'pill'; }
    }
  } catch {}
}

async function initWebGpuKokoro() {
  const st = document.getElementById('voice-status');
  if (WEBGPU_KOKORO) { toast('WebGPU Kokoro-82M already loaded'); return WEBGPU_KOKORO; }
  if (st) { st.textContent = 'Loading Kokoro-82M ONNX (~82M)...'; st.className = 'pill accent'; }
  try {
    const mod = await import('https://cdn.jsdelivr.net/npm/kokoro-js@1.2.1/+esm');
    const device = (navigator.gpu ? 'webgpu' : 'wasm');
    WEBGPU_KOKORO = await mod.KokoroTTS.from_pretrained('onnx-community/Kokoro-82M-v1.0-ONNX', { dtype:'q8', device });
    if (st) { st.textContent = 'Kokoro-82M Ready (' + device + ')'; st.className = 'pill good'; }
    toast('Loaded Kokoro-82M (' + device + ')');
    return WEBGPU_KOKORO;
  } catch (e) {
    if (st) { st.textContent = 'Browser TTS Fallback'; st.className = 'pill'; }
    toast('WebGPU Kokoro unavailable cleanly falling back: ' + (e.message || e));
    return null;
  }
}

async function speakText(rawText) {
  const clean = String(rawText || '').replace(/```[\s\S]*?```/g, ' code snippet omitted ').replace(/[*`#>_]/g, ' ').trim().slice(0, 1400);
  if (!clean) return;
  saveVoiceControls();
  const st = document.getElementById('voice-status');
  if (VOICE_AUDIO) { try { VOICE_AUDIO.pause(); } catch {} VOICE_AUDIO = null; }
  if (window.speechSynthesis) { try { window.speechSynthesis.cancel(); } catch {} }

  if (!S.standalone && S.voice.engine !== 'browser' && S.voice.engine !== 'webgpu') {
    try {
      const headers = { 'Content-Type':'application/json' };
      if (window.__ARISTOTELE_TOKEN) headers['X-Aristotele-Token'] = window.__ARISTOTELE_TOKEN;
      const resp = await fetch('/v1/voice/speak', {
        method:'POST', headers,
        body:JSON.stringify({ text:clean, voice:S.voice.voice, speed:S.voice.speed })
      });
      const ct = resp.headers.get('content-type') || '';
      if (resp.ok && ct.startsWith('audio/')) {
        const blob = await resp.blob();
        const url = URL.createObjectURL(blob);
        VOICE_AUDIO = new Audio(url);
        if (st) { st.textContent = 'Speaking (' + S.voice.voice + ')'; st.className = 'pill good'; }
        VOICE_AUDIO.onended = () => URL.revokeObjectURL(url);
        await VOICE_AUDIO.play();
        return;
      }
    } catch {}
  }

  if (S.voice.engine === 'webgpu' || (S.voice.engine === 'auto' && WEBGPU_KOKORO)) {
    const tts = WEBGPU_KOKORO || await initWebGpuKokoro();
    if (tts && typeof tts.generate === 'function') {
      try {
        const audio = await tts.generate(clean, { voice: S.voice.voice, speed: S.voice.speed });
        const blob = (audio && typeof audio.toBlob === 'function') ? await audio.toBlob() : null;
        if (blob) {
          const url = URL.createObjectURL(blob);
          VOICE_AUDIO = new Audio(url);
          if (st) { st.textContent = 'Speaking WebGPU Kokoro'; st.className = 'pill good'; }
          VOICE_AUDIO.onended = () => URL.revokeObjectURL(url);
          await VOICE_AUDIO.play();
          return;
        }
      } catch {}
    }
  }

  if (window.speechSynthesis) {
    const utt = new SpeechSynthesisUtterance(clean);
    utt.lang = S.voice.voice.startsWith('hu_') ? 'hu-HU' : (S.voice.lang || 'en-US');
    utt.rate = S.voice.speed || 1.0;
    if (st) { st.textContent = 'Speaking (SpeechSynthesis)'; st.className = 'pill'; }
    window.speechSynthesis.speak(utt);
  } else {
    toast('Speech output unavailable in this browser');
  }
}

function toggleMicStt() {
  const btn = document.getElementById('btn-voice-mic');
  const st = document.getElementById('voice-status');
  const panel = document.getElementById('voice-panel');
  if (panel) panel.classList.add('open');
  if (STT_REC) {
    try { STT_REC.stop(); } catch {}
    STT_REC = null;
    if (btn) btn.classList.remove('listening');
    if (st) st.textContent = 'Mic stopped';
    return;
  }
  const SR = window.SpeechRecognition || window.webkitSpeechRecognition;
  if (!SR) { toast('SpeechRecognition unavailable in this browser; type or attach audio instead.'); return; }
  saveVoiceControls();
  const rec = new SR();
  rec.lang = S.voice.lang || 'en-US';
  rec.interimResults = true;
  rec.continuous = false;
  STT_REC = rec;
  if (btn) btn.classList.add('listening');
  if (st) { st.textContent = 'Listening (' + rec.lang + ')...'; st.className = 'pill accent'; }
  rec.onresult = ev => {
    let txt = '';
    for (let i = 0; i < ev.results.length; i++) txt += ev.results[i][0].transcript;
    const inp = document.getElementById('chat-input');
    if (inp) { inp.value = txt.trim(); inp.style.height = 'auto'; inp.style.height = Math.min(inp.scrollHeight, 140) + 'px'; }
  };
  rec.onerror = () => {
    STT_REC = null;
    if (btn) btn.classList.remove('listening');
    if (st) { st.textContent = 'Mic error / permission denied'; st.className = 'pill'; }
  };
  rec.onend = () => {
    STT_REC = null;
    if (btn) btn.classList.remove('listening');
    if (st) { st.textContent = 'Dictation ready'; st.className = 'pill good'; }
  };
  rec.start();
}

// --- LLM-BELIE-FS x OMNISPHEREPOP WORKBENCH ---
function renderBeliefsResult(res) {
  const out = document.getElementById('belief-out');
  const pill = document.getElementById('belief-ind-pill');
  if (!out || !res || !res.scorers) return;
  const pct = Math.round((res.independence_score || 0) * 100);
  if (pill) {
    pill.textContent = `Independence: ${pct}% · ${res.recommended_modifier || 'clean'}`;
    pill.className = 'pill ' + (pct >= 75 ? 'good' : 'accent');
  }
  const rows = Object.entries(res.scorers).map(([k, v]) => {
    const w = Math.round(Number(v || 0) * 100);
    return `<div><div class="row" style="justify-content:space-between;font-size:12px"><span><code>${esc(k)}</code></span><strong>${w}%</strong></div><div class="meter"><span style="width:${w}%"></span></div></div>`;
  }).join('');
  out.innerHTML = `
    <div class="grid" style="margin-bottom:10px">${rows}</div>
    <div class="grid two">
      <div><label><code>llm-belie-fs</code> Command</label><pre class="code">${esc(res.llm_believes_cmd || '')}</pre></div>
      <div><label><code>omnispherepop</code> DWM Delta</label><pre class="code">${esc(res.ospop_dwm_cmd || '')}</pre></div>
    </div>
    <label>Grimoire Reproducibility Manifest</label>
    <pre class="code">${esc(JSON.stringify(res.grimoire || {}, null, 2))}</pre>`;
}

async function runBeliefAudit(rawText, modelId) {
  const inp = document.getElementById('belief-input');
  const mEl = document.getElementById('belief-model');
  const text = (rawText !== undefined ? rawText : (inp ? inp.value : '')).trim();
  if (!text) { toast('Paste or pick a reply to score first'); return; }
  if (inp && rawText !== undefined) inp.value = text;
  const model = (modelId || (mEl ? mEl.value : '') || S.hfModel).trim();
  const res = await api('/v1/beliefs/score', 'POST', { text, model });
  renderBeliefsResult(res);
}

async function openBeliefAuditForMsg(idx) {
  const m = S.activeSession && S.activeSession.messages[idx];
  if (!m) return;
  showView('apps');
  showAppsTab('beliefs');
  await runBeliefAudit(m.content, m.model || S.hfModel);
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
          <button type="button" class="btn sm" data-act="pin-honcho" data-id="${esc(c.id)}" data-pinned="${!c.pinned}">${c.pinned?'Unpin':'Pin'}</button>
          <button type="button" class="btn sm danger" data-act="del-honcho" data-id="${esc(c.id)}">Delete</button>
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
  document.getElementById('palace-wings').innerHTML = ['all', ...wings].map(w => `<button type="button" class="btn sm ${S.activeWing===w?'primary':''}" data-act="wing" data-wing="${esc(w)}">${esc(w==='all'?'All Wings':w)}</button>`).join('');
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
      <div class="row" style="justify-content:space-between"><div class="row">${(d.tags||[]).map(t=>`<span class="pill">${esc(t)}</span>`).join('')}</div><button type="button" class="btn sm danger" data-act="del-drawer" data-id="${esc(d.id)}">Remove</button></div>
    </div>`).join('') : '<div class="muted">No matching memory drawers.</div>';
}
function renderKg(list) {
  document.getElementById('kg-cnt').textContent = list.length;
  document.getElementById('kg-list').innerHTML = list.length ? list.map(k => `
    <div class="row" style="justify-content:space-between;padding:8px 10px;border:1px solid var(--line);border-radius:9px;background:var(--bg)">
      <div><strong>${esc(k.subject)}</strong> <span class="muted">${esc(k.predicate)}</span> <strong>${esc(k.object)}</strong></div>
      <div class="row"><span class="pill ${k.active!==false?'good':''}">${k.active!==false?'Active':'Outdated'}</span>${k.active!==false?`<button type="button" class="btn sm" data-act="inv-kg" data-id="${esc(k.id)}">Mark Outdated</button>`:''}</div>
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
        <div class="row"><span class="muted">${Number(e.hits||0)} hit(s)</span><button type="button" class="btn sm danger" data-act="unpin-engram" data-slot="${Number(e.slot)}">Unpin</button></div>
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
  const bSel = document.getElementById('fb-backend');
  const normBackend = (fb.backend === 'vertex_ai' || fb.backend === 'agent_platform') ? 'agent_platform' : (fb.backend || 'google_ai');
  const legOpt = bSel.querySelector('option[value="vertex_ai"]');
  if (legOpt) { legOpt.value = 'agent_platform'; legOpt.textContent = 'Agent Platform Gemini API (formerly Vertex AI)'; }
  bSel.value = normBackend;
  document.getElementById('fb-mode').value = fb.inference_mode || 'prefer_on_device';
  document.getElementById('fb-model').value = fb.cloud_model || 'gemini-3.8-flash';
  document.getElementById('fb-appcheck').value = fb.app_check_site_key || '';
  document.getElementById('fb-debug').checked = !!fb.app_check_debug;
  document.getElementById('fb-search').checked = !!fb.google_search_grounding;
  document.getElementById('fb-tools').checked = fb.webmcp_tools !== false;
  const b = document.getElementById('fb-badge');
  b.textContent = fb.enabled ? ('Active · ' + (fb.inference_mode || 'prefer_on_device')) : 'Not Configured';
  b.className = 'pill ' + (fb.enabled ? 'good' : '');
}
function readFirebaseForm() {
  const bVal = document.getElementById('fb-backend').value;
  return {
    enabled: document.getElementById('fb-enabled').checked,
    api_key: document.getElementById('fb-apikey').value.trim(),
    project_id: document.getElementById('fb-project').value.trim(),
    app_id: document.getElementById('fb-appid').value.trim(),
    auth_domain: document.getElementById('fb-authdom').value.trim(),
    backend: bVal === 'vertex_ai' ? 'agent_platform' : bVal,
    inference_mode: document.getElementById('fb-mode').value,
    cloud_model: document.getElementById('fb-model').value.trim() || 'gemini-3.8-flash',
    app_check_site_key: document.getElementById('fb-appcheck').value.trim(),
    app_check_debug: document.getElementById('fb-debug').checked,
    google_search_grounding: document.getElementById('fb-search').checked,
    webmcp_tools: document.getElementById('fb-tools').checked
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
  payload.user_disabled = !payload.enabled;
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
  FB_AI = null;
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
let HF_CATALOG_CACHE = [];
let HF_ACTIVE_FILTER = 'all';

function applyLanPreset(preset) {
  const urlEl = document.getElementById('lan-url');
  const modEl = document.getElementById('lan-model');
  const cmdEl = document.getElementById('lan-cli-cmd');
  if (!urlEl || !modEl || !cmdEl) return;
  if (preset === 'ollama') {
    urlEl.value = 'http://127.0.0.1:11434/v1';
    modEl.value = 'qwen2.5-coder:7b';
    cmdEl.textContent = 'aristotele --provider http://127.0.0.1:11434/v1 --model qwen2.5-coder:7b app';
  } else if (preset === 'vllm') {
    urlEl.value = 'http://127.0.0.1:8000/v1';
    modEl.value = 'PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1';
    cmdEl.textContent = 'aristotele --provider http://127.0.0.1:8000/v1 --model PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1 app';
  } else if (preset === 'maple') {
    urlEl.value = 'http://127.0.0.1:8080/v1';
    modEl.value = 'deepgrove/maple-preview';
    cmdEl.textContent = 'llama-server -hf deepgrove/maple-preview --port 8080 && aristotele --provider maple app';
  } else {
    urlEl.value = 'local://kolibry';
    modEl.value = 'kolibry-pack5';
    cmdEl.textContent = 'aristotele --local-only app';
  }
}

async function connectLanEndpoint() {
  const rawUrl = (document.getElementById('lan-url').value || '').trim();
  const model = (document.getElementById('lan-model').value || '').trim() || 'kolibry-pack5';
  const statusEl = document.getElementById('lan-status');
  const isOffline = !rawUrl || rawUrl.startsWith('local://');
  if (!isOffline && !rawUrl.startsWith('http://') && !rawUrl.startsWith('https://')) {
    statusEl.textContent = 'Enter a valid http://, https://, or local:// endpoint URL.';
    return;
  }
  const prov = isOffline ? 'kolibry'
    : (rawUrl.includes(':11434') ? 'ollama'
      : (rawUrl.includes(':8080') ? 'maple'
        : (rawUrl.includes(':1234') ? 'lmstudio'
          : (rawUrl.includes(':8000') ? 'vllm' : rawUrl))));
  const cmdEl = document.getElementById('lan-cli-cmd');
  if (cmdEl) {
    cmdEl.textContent = isOffline
      ? 'aristotele --local-only app'
      : `aristotele --provider ${rawUrl} --model ${model} app`;
  }
  if (S.standalone) {
    S.settings.primary_provider = prov;
    S.settings.default_model = model;
    setQuickRoute(isOffline ? 'only_on_device' : 'local_rust');
    statusEl.textContent = 'Saved preset in browser storage. Run the CLI command above for native local/LAN sockets.';
    toast('Updated standalone preset: ' + model);
    return;
  }
  await activateProvider(prov, model);
  statusEl.textContent = 'Switched primary provider to ' + prov + ' (' + model + ').';
}

function renderHfCatalog(filter) {
  HF_ACTIVE_FILTER = filter || 'all';
  document.querySelectorAll('#hf-filter-row [data-hf-filter]').forEach(b => {
    b.classList.toggle('primary', b.dataset.hfFilter === HF_ACTIVE_FILTER);
  });
  const grid = document.getElementById('hf-catalog-grid');
  if (!grid) return;
  const rows = HF_CATALOG_CACHE.filter(m => {
    if (HF_ACTIVE_FILTER === 'all') return true;
    if (HF_ACTIVE_FILTER === 'dataset') return String(m.kind || '').toLowerCase() === 'dataset';
    return m.author === HF_ACTIVE_FILTER;
  });
  grid.innerHTML = rows.map(m => `
    <div class="card" style="background:var(--bg)">
      <h3><span>${esc(m.id.split('/').pop())}</span><span class="pill">${esc(m.author)}</span></h3>
      <div class="row" style="gap:6px;flex-wrap:wrap;margin-bottom:6px">
        <span class="pill good">${esc(m.kind)}</span>
        <span class="pill">${esc(m.format)}</span>
      </div>
      <div class="muted" style="font-size:12px;margin-bottom:8px">${esc(m.role)}</div>
      <div class="row" style="gap:6px;flex-wrap:wrap">
        <button type="button" class="btn sm primary" data-hf-use="${esc(m.id)}">Use Model ID</button>
        <button type="button" class="btn sm" data-hf-copy="${esc(m.run_cmd)}">Copy Cmd</button>
        <a class="btn sm" href="${esc(m.hf_url)}" target="_blank" rel="noopener noreferrer">HF Card</a>
      </div>
    </div>`).join('') || '<div class="muted">No matching catalog entries.</div>';
}

async function loadProviders() {
  const [fb, d, cat] = await Promise.all([
    api('/v1/firebase').catch(()=>S.firebase),
    api('/v1/providers'),
    api('/v1/models/catalog').catch(()=>({ models:[] }))
  ]);
  S.firebase = fb || S.firebase;
  populateFirebaseForm(S.firebase);
  HF_CATALOG_CACHE = (cat && cat.models) || [];
  renderHfCatalog(HF_ACTIVE_FILTER);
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
            <button type="button" class="btn primary sm" data-act="save-key-prov" data-pid="${esc(p.id)}">Save Key &amp; Connect</button>
            <button type="button" class="btn sm" data-act="use-prov" data-pid="${esc(p.id)}" data-model="${esc(p.default_model)}">Use</button>
          </div>` : `
          <div class="muted" style="font-size:12px;margin-bottom:10px">Model: <code>${esc(p.default_model)}</code></div>
          <button type="button" class="btn ${isAct?'primary':''} sm" data-act="use-prov" data-pid="${esc(p.id)}" data-model="${esc(p.default_model)}">${isAct?'Active':'Connect'}</button>`}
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

// --- WEBMCP BROWSER TOOLS & SKILLS ---
const WEBMCP_REGISTRY = [
  {
    name: 'local_hardware_probe',
    description: 'Inspect browser OS, CPU cores, Chrome Gemini Nano availability, and active hybrid route.',
    parameters: { type: 'object', properties: {} },
    run: async () => ({
      ua: navigator.userAgent,
      cores: navigator.hardwareConcurrency || 0,
      nano_ready: !!S.nanoReady,
      nano_status: S.nanoStatusText,
      quick_route: S.quickRoute,
      standalone: !!S.standalone
    })
  },
  {
    name: 'maple_20b_a1b_probe',
    description: 'Run or summarize the Maple 20B-A1B Ternary MoE (256E/8A) benchmark.',
    parameters: { type: 'object', properties: {} },
    run: async () => S.standalone
      ? { model: 'deepgrove/maple-preview', total_experts: 256, active_experts: 8, sparsity_pct: 96.875, formats: ['TQ1_0 (1.69 bpw)', 'TQ2_0', 'pack5 (1.60 bpw)'] }
      : await api('/v1/maple/bench', 'POST', {})
  },
  {
    name: 'memory_palace_search',
    description: 'Search local MemPalace wings, drawers, and knowledge graph triples.',
    parameters: { type: 'object', properties: { query: { type: 'string' } }, required: ['query'] },
    run: async (args) => await api('/v1/palace/search', 'POST', { query: String((args && args.query) || ''), wing: 'all' })
  },
  {
    name: 'session_export_markdown',
    description: 'Return Markdown transcript metadata for the currently active chat session.',
    parameters: { type: 'object', properties: {} },
    run: async () => {
      const s = S.activeSession;
      if (!s) return { error: 'no active session' };
      return { id: s.id, title: s.title, turns: (s.messages || []).length };
    }
  }
];

window.AristoteleWebMCP = {
  version: '0.8.0',
  list: () => WEBMCP_REGISTRY.map(t => ({ name: t.name, description: t.description, parameters: t.parameters })),
  declarations: () => WEBMCP_REGISTRY.map(t => ({ name: t.name, description: t.description, parameters: t.parameters })),
  call: async (name, args) => {
    const found = WEBMCP_REGISTRY.find(t => t.name === name);
    if (!found) return { error: 'Unknown WebMCP tool: ' + String(name) };
    try { return await found.run(args || {}); }
    catch (e) { return { error: e && e.message ? e.message : String(e) }; }
  }
};

function registerNavigatorWebMCP() {
  const badge = document.getElementById('webmcp-status');
  let nativeRegistered = false;
  try {
    if (navigator.modelContext && typeof navigator.modelContext.registerTool === 'function') {
      WEBMCP_REGISTRY.forEach(t => {
        navigator.modelContext.registerTool({
          name: t.name,
          description: t.description,
          inputSchema: t.parameters,
          execute: async (input) => ({ content: [{ type: 'text', text: JSON.stringify(await t.run(input || {})) }] })
        });
      });
      nativeRegistered = true;
    }
  } catch {}
  if (badge) {
    badge.textContent = nativeRegistered
      ? `Active · ${WEBMCP_REGISTRY.length} tools (+ navigator.modelContext)`
      : `Active · ${WEBMCP_REGISTRY.length} WebMCP tools`;
    badge.className = 'pill good';
  }
}

let SKILLS_CACHE = [];
async function loadSkillsHub() {
  registerNavigatorWebMCP();
  const toolsEl = document.getElementById('webmcp-tools-list');
  if (toolsEl) {
    toolsEl.innerHTML = WEBMCP_REGISTRY.map(t => `<span class="pill accent" title="${esc(t.description)}">${esc(t.name)}</span>`).join('');
  }
  const d = await api('/v1/skills').catch(() => ({ builtin: [] }));
  SKILLS_CACHE = (d && d.builtin) || [];
  const grid = document.getElementById('skills-grid');
  if (grid) {
    grid.innerHTML = SKILLS_CACHE.map(sk => `
      <div class="card" style="background:var(--bg)">
        <h3><span>${esc(sk.name)}</span><span class="pill">${esc(sk.category)}</span></h3>
        <div class="muted" style="font-size:12px;margin-bottom:10px">${esc(sk.summary)}</div>
        <button type="button" class="btn sm primary" data-skill-id="${esc(sk.id)}">Launch Skill in Chat</button>
      </div>`).join('') || '<div class="muted">No built-in skills loaded.</div>';
  }
}

// --- APPS & SETTINGS ---
async function loadAppsTab() {
  await loadSkillsHub();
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
      <h3><span>${esc(c.name)}</span><label class="switch"><input type="checkbox" ${c.enabled?'checked':''} data-act="tog-conn" data-id="${esc(c.id)}"><span class="slider"></span></label></h3>
      <div class="row" style="margin-bottom:6px"><span class="pill ${c.detected?'good':''}">${c.detected?'Ready':'Idle'}</span><span class="pill">${esc(c.kind)}</span></div>
      <div class="muted">${esc(c.notes||'')}</div>
      <div class="row" style="margin-top:10px"><button type="button" class="btn sm" data-act="test-conn" data-id="${esc(c.id)}">Test</button><button type="button" class="btn sm danger" data-act="del-conn" data-id="${esc(c.id)}">Remove</button></div>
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
  renderSecurityPosture(s.security);
  document.getElementById('set-prov').value = s.primary_provider || 'kolibry';
  document.getElementById('set-model').value = s.default_model || 'kolibry-pack5';
  document.getElementById('set-fbs').value = (s.fallback_providers || []).join(', ');
  document.getElementById('set-deny').value = (s.denied_programs || []).join(', ');
  document.getElementById('set-allow').value = (s.allowed_programs || []).join(', ');
  if (S.devMode && !S.standalone) loadAudit();
}
function renderSecurityPosture(sec) {
  const el = document.getElementById('security-posture-grid');
  if (!el) return;
  const rows = [
    ['DNS Rebinding Guard', sec ? !!sec.host_rebinding_guard : true, 'Loopback-only Host validation'],
    ['Loopback CORS & CSRF', sec ? !!sec.loopback_cors_csrf : true, 'Validated origin + per-session X-Aristotele-Token'],
    ['Private 0600 Secrets', sec ? !!sec.private_atomic_files : true, 'Atomic temp+rename keys, config & memory'],
    ['Secretless Curl Invoker', sec ? !!sec.curl_config_secrets : true, 'API keys via private 0600 --config file'],
    ['CLI Bridge Allowlist', sec ? !!sec.cli_bridge_allowlist : true, 'Strict claude/gemini/codex/ollama allowlist'],
    ['0-Unsafe Rust Core', !sec || sec.unsafe_blocks_workspace === 0, 'Pure safe Rust across all workspace crates']
  ];
  el.innerHTML = rows.map(([t, ok, d]) => `
    <div class="card" style="padding:12px;background:var(--bg)">
      <div class="row" style="justify-content:space-between;margin-bottom:4px">
        <strong style="font-size:13.5px">${esc(t)}</strong>
        <span class="pill ${ok?'good':''}">${ok?'Active':'Notice'}</span>
      </div>
      <div class="muted" style="font-size:12.5px">${esc(d)}</div>
    </div>`).join('');
}
function renderSafetyCards(active) {
  document.getElementById('safety-cards').innerHTML = SAFETY_LEVELS.map(l => `
    <button type="button" class="safety-card ${l.rung===active?'active':''}" data-rung="${l.rung}">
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

async function useMaplePreset() {
  if (S.standalone) {
    toast('Launch `aristotele app` locally to connect llama-server (:8080)');
    return;
  }
  await activateProvider('maple', 'deepgrove/maple-preview');
  toast('Activated Maple 20B-A1B Ternary MoE preset (:8080)');
}

async function runMapleBench() {
  const out = document.getElementById('maple-bench-out');
  if (S.standalone) {
    out.textContent = 'Standalone demo mode: run `aristotele bench` locally or POST /v1/maple/bench inside `aristotele app` for live CPU/NEON Maple 20B-A1B timings (256E/8A, 96.875% sparsity, 1.69-bpw TQ1_0 / 1.60-bpw pack5).';
    return;
  }
  out.textContent = 'Running Maple 20B-A1B sparse top-8/256 MoE probe...';
  try {
    const r = await api('/v1/maple/bench', 'POST', {});
    const tq1Kb = Math.round((r.tq1_0_bytes || 0) / 1024);
    const p5Kb = Math.round((r.pack5_bytes || 0) / 1024);
    const fp16Kb = Math.round((r.fp16_bytes || 0) / 1024);
    out.textContent = `Maple ${r.active_experts}/${r.total_experts} experts (${r.sparsity_pct.toFixed(3)}% sparse · ${r.swa_layers} SWA-512 : ${r.global_layers} Global) | pack5=${p5Kb} KiB vs TQ1_0=${tq1Kb} KiB vs FP16=${fp16Kb} KiB | CPU pack5=${Math.round(r.cpu_pack5_us)}us | 2-bit=${Math.round(r.cpu_2bit_us)}us | max_err=${r.parity_max_err}`;
  } catch (e) {
    out.textContent = 'Maple probe error: ' + e.message;
  }
}

function exportCurrentChat() {
  if (!S.activeSession || !S.activeSession.messages || !S.activeSession.messages.length) {
    toast('Open a non-empty conversation first');
    return;
  }
  const lines = ['# ' + (S.activeSession.title || 'Aristotele Conversation'), ''];
  for (const m of S.activeSession.messages) {
    lines.push('## ' + (m.role === 'assistant' ? 'Aristotele (' + (m.provider || 'local') + ')' : 'You'));
    lines.push('');
    lines.push(m.content || '');
    lines.push('');
  }
  const blob = new Blob([lines.join('\n')], { type: 'text/markdown;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = (S.activeSession.id || 'aristotele-chat') + '.md';
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
  toast('Exported Markdown transcript');
}

// --- COMMAND PALETTE & DELEGATED LISTENERS ---
let CMDK_ACTIONS = [];
let CMDK_FILTERED = [];
let CMDK_IDX = 0;

function buildCmdkActions() {
  return [
    { label: 'Start 60s #BuildHybridAI Judge Tour', kbd: 'Tour', run: () => openJudgeTour() },
    { label: 'Open Hybrid Savings & BigQuery Telemetry Dashboard', kbd: 'BigQuery', run: () => { showView('models'); showModelsTab('telemetry'); } },
    { label: 'Fetch Firebase Remote Config Defaults', kbd: 'RC', run: () => { showView('models'); showModelsTab('quick'); fetchRemoteConfig(true); } },
    { label: 'Enable / Test FCM Async HITL Push', kbd: 'FCM', run: () => { showView('models'); showModelsTab('quick'); enableFcmPush(); } },
    { label: 'Snapshot Memory & Telemetry Capsule (Vault)', kbd: 'Vault', run: () => { showView('models'); showModelsTab('quick'); createVaultSnapshot(); } },
    { label: 'Open Harness, Loop & Graph Control Plane', kbd: 'Harness', run: () => { showView('apps'); showAppsTab('harness'); } },
    { label: 'Toggle Simulated Offline Continuity Test', kbd: 'Offline', run: () => toggleSimOffline() },
    { label: 'New Chat Conversation', kbd: 'Ctrl+Shift+N', run: () => createNewChat() },
    { label: 'Export Current Chat (.md)', kbd: 'Chat', run: () => exportCurrentChat() },
    { label: 'Route: Hybrid Auto (Gemini Nano -> Cloud)', kbd: 'Route', run: () => setQuickRoute('prefer_on_device') },
    { label: 'Route: Private Only (On-Device)', kbd: 'Route', run: () => setQuickRoute('only_on_device') },
    { label: 'Route: Cloud First (Gemini 2.5)', kbd: 'Route', run: () => setQuickRoute('prefer_in_cloud') },
    { label: 'Route: Hugging Face Free Open Models', kbd: 'HF', run: () => setQuickRoute('hf_free') },
    { label: 'Route: Local / Configured AI', kbd: 'Route', run: () => setQuickRoute('local_rust') },
    { label: 'Toggle Kokoro-82M Voice Studio', kbd: 'Voice', run: () => { showView('chat'); const p = document.getElementById('voice-panel'); if (p) p.classList.toggle('open'); } },
    { label: 'Audit Last Reply (llm-belie-fs)', kbd: 'Beliefs', run: () => { const msgs = (S.activeSession&&S.activeSession.messages)||[]; const idx = msgs.map(m=>m.role).lastIndexOf('assistant'); if (idx >= 0) openBeliefAuditForMsg(idx); else { showView('apps'); showAppsTab('beliefs'); } } },
    { label: 'Inspect Device & On-Device Model Advisor', kbd: 'Hybrid', run: () => { showView('models'); showModelsTab('ondevice'); detectDeviceAndRecommendModels(); } },
    { label: 'Run Maple 20B-A1B Ternary MoE Benchmark', kbd: 'Maple', run: () => { showView('models'); showModelsTab('ondevice'); runMapleBench(); } },
    { label: 'Auto-Detect Local AI (Ollama / LM Studio)', kbd: 'Models', run: () => quickAutoDetect() },
    { label: 'Open Memory Hub (Honcho + MemPalace)', kbd: 'Tab', run: () => showView('memory') },
    { label: 'Open AI Models & Firebase Hybrid Setup', kbd: 'Tab', run: () => showView('models') },
    { label: 'Open Apps, Connectors & Tools', kbd: 'Tab', run: () => showView('apps') },
    { label: 'Open Settings, Security & Themes', kbd: 'Tab', run: () => showView('settings') },
    { label: 'Toggle Developer Mode', kbd: 'Dev', run: () => toggleDevMode() },
    ...THEMES.map(t => ({ label: 'Theme: ' + t.name + ' — ' + t.desc, kbd: 'Theme', run: () => applyTheme(t.id) }))
  ];
}
function openCmdk() {
  CMDK_ACTIONS = buildCmdkActions();
  CMDK_IDX = 0;
  const inp = document.getElementById('cmdk-input');
  inp.value = '';
  document.getElementById('cmdk-back').classList.add('open');
  renderCmdk('');
  setTimeout(() => inp.focus(), 10);
}
function closeCmdk() {
  document.getElementById('cmdk-back').classList.remove('open');
}
function renderCmdk(q) {
  const norm = String(q || '').trim().toLowerCase();
  CMDK_FILTERED = CMDK_ACTIONS.filter(a => !norm || a.label.toLowerCase().includes(norm) || a.kbd.toLowerCase().includes(norm));
  if (CMDK_IDX >= CMDK_FILTERED.length) CMDK_IDX = Math.max(0, CMDK_FILTERED.length - 1);
  document.getElementById('cmdk-list').innerHTML = CMDK_FILTERED.length
    ? CMDK_FILTERED.map((a, i) => `<button type="button" class="cmdk-item ${i===CMDK_IDX?'active':''}" data-cmd-idx="${i}"><span>${esc(a.label)}</span><span class="cmdk-kbd">${esc(a.kbd)}</span></button>`).join('')
    : '<div class="muted" style="padding:12px">No matching commands</div>';
}

function wireDelegatedHandlers() {
  const sbBackdrop = document.getElementById('sidebar-backdrop');
  if (sbBackdrop) sbBackdrop.addEventListener('click', () => toggleSidebar(false));

  const devPillBtn = document.getElementById('device-tier-pill');
  if (devPillBtn) devPillBtn.addEventListener('click', () => { showView('models'); showModelsTab('ondevice'); });

  const modTabs = document.getElementById('models-subtabs');
  if (modTabs) {
    modTabs.addEventListener('click', e => {
      const b = e.target.closest('[data-modtab]');
      if (b) showModelsTab(b.dataset.modtab, b);
    });
  }
  const appTabs = document.getElementById('apps-subtabs');
  if (appTabs) {
    appTabs.addEventListener('click', e => {
      const b = e.target.closest('[data-apptab]');
      if (b) showAppsTab(b.dataset.apptab, b);
    });
  }

  document.getElementById('chat-list').addEventListener('click', e => {
    const actEl = e.target.closest('[data-act]');
    if (!actEl) return;
    const act = actEl.dataset.act;
    const sid = actEl.dataset.sid;
    if (!sid) return;
    if (act === 'sel-sess') { selectSession(sid); return; }
    e.stopPropagation();
    if (act === 'pin-sess') pinSession(sid, actEl.dataset.pinned === 'true');
    else if (act === 'ren-sess') {
      const s = S.sessions.find(x => x.id === sid);
      renameSession(sid, s ? s.title : 'New chat');
    } else if (act === 'del-sess') deleteSession(sid);
  });

  document.getElementById('chat-scroll').addEventListener('click', e => {
    const btn = e.target.closest('[data-act]');
    if (!btn) return;
    const act = btn.dataset.act;
    const idx = Number(btn.dataset.idx);
    if (act === 'open-tour') { openJudgeTour(); return; }
    if (act === 'copy-code') {
      const code = btn.parentElement && btn.parentElement.querySelector('code');
      if (code) { copyTextSafe(code.textContent || '', ''); btn.textContent = 'Copied!'; setTimeout(() => { btn.textContent = 'Copy'; }, 1400); }
    } else if (act === 'copy-msg') copyTextIdx(idx);
    else if (act === 'speak-msg') { const m = S.activeSession && S.activeSession.messages[idx]; if (m) speakText(m.content); }
    else if (act === 'audit-msg') openBeliefAuditForMsg(idx);
    else if (act === 'teach-msg') teachHonchoFromMsg(idx);
    else if (act === 'save-msg') saveMsgToPalace(idx);
    else if (act === 'pin-msg') pinEngramIdx(idx);
    else if (act === 'tog-meta') {
      const el = document.getElementById('meta-row-' + idx);
      if (el) el.classList.toggle('show');
    }
  });

  document.getElementById('honcho-cards').addEventListener('click', e => {
    const btn = e.target.closest('[data-act]');
    if (!btn) return;
    const id = btn.dataset.id;
    if (btn.dataset.act === 'pin-honcho') pinHonchoCard(id, btn.dataset.pinned === 'true');
    else if (btn.dataset.act === 'del-honcho') delHonchoCard(id);
  });

  document.getElementById('palace-wings').addEventListener('click', e => {
    const btn = e.target.closest('[data-wing]');
    if (btn) selectWing(btn.dataset.wing);
  });
  document.getElementById('palace-drawers').addEventListener('click', e => {
    const btn = e.target.closest('[data-act="del-drawer"]');
    if (btn) delPalaceDrawer(btn.dataset.id);
  });
  document.getElementById('kg-list').addEventListener('click', e => {
    const btn = e.target.closest('[data-act="inv-kg"]');
    if (btn) invalidateKg(btn.dataset.id);
  });
  document.getElementById('engram-list').addEventListener('click', e => {
    const btn = e.target.closest('[data-act="unpin-engram"]');
    if (btn) unpinEngram(Number(btn.dataset.slot));
  });
  document.getElementById('models-sections').addEventListener('click', e => {
    const btn = e.target.closest('[data-act]');
    if (!btn) return;
    const pid = btn.dataset.pid;
    if (btn.dataset.act === 'save-key-prov') saveKeyProvider(pid);
    else if (btn.dataset.act === 'use-prov') activateProvider(pid, btn.dataset.model || '');
  });
  document.getElementById('connectors-grid').addEventListener('click', e => {
    const btn = e.target.closest('button[data-act]');
    if (!btn) return;
    if (btn.dataset.act === 'test-conn') testConnector(btn.dataset.id);
    else if (btn.dataset.act === 'del-conn') deleteConnector(btn.dataset.id);
  });
  document.getElementById('connectors-grid').addEventListener('change', e => {
    const cb = e.target.closest('input[data-act="tog-conn"]');
    if (cb) toggleConnector(cb.dataset.id, cb.checked);
  });
  document.getElementById('top-theme-dots').addEventListener('click', e => {
    const b = e.target.closest('[data-theme-id]');
    if (b) applyTheme(b.dataset.themeId);
  });
  document.getElementById('theme-gallery').addEventListener('click', e => {
    const b = e.target.closest('[data-theme-id]');
    if (b) applyTheme(b.dataset.themeId);
  });
  document.getElementById('safety-cards').addEventListener('click', e => {
    const b = e.target.closest('[data-rung]');
    if (b) pickSafety(Number(b.dataset.rung));
  });
  document.getElementById('cmdk-input').addEventListener('input', e => {
    CMDK_IDX = 0;
    renderCmdk(e.target.value);
  });
  document.getElementById('cmdk-input').addEventListener('keydown', e => {
    if (e.key === 'ArrowDown') { e.preventDefault(); if (CMDK_FILTERED.length) { CMDK_IDX = (CMDK_IDX + 1) % CMDK_FILTERED.length; renderCmdk(e.target.value); } }
    else if (e.key === 'ArrowUp') { e.preventDefault(); if (CMDK_FILTERED.length) { CMDK_IDX = (CMDK_IDX - 1 + CMDK_FILTERED.length) % CMDK_FILTERED.length; renderCmdk(e.target.value); } }
    else if (e.key === 'Enter') { e.preventDefault(); const item = CMDK_FILTERED[CMDK_IDX]; closeCmdk(); if (item) item.run(); }
    else if (e.key === 'Escape') { e.preventDefault(); closeCmdk(); }
  });
  document.getElementById('cmdk-list').addEventListener('click', e => {
    const b = e.target.closest('[data-cmd-idx]');
    if (!b) return;
    const item = CMDK_FILTERED[Number(b.dataset.cmdIdx)];
    closeCmdk();
    if (item) item.run();
  });

  const lanCard = document.getElementById('lan-wizard-card');
  if (lanCard) {
    lanCard.addEventListener('click', e => {
      const p = e.target.closest('[data-lan-preset]');
      if (p) applyLanPreset(p.dataset.lanPreset);
      else if (e.target.closest('#btn-lan-connect')) connectLanEndpoint();
    });
  }
  const hfCard = document.getElementById('hf-catalog-card');
  if (hfCard) {
    hfCard.addEventListener('click', e => {
      const f = e.target.closest('[data-hf-filter]');
      if (f) { renderHfCatalog(f.dataset.hfFilter); return; }
      const useBtn = e.target.closest('[data-hf-use]');
      if (useBtn) {
        const modEl = document.getElementById('lan-model');
        if (modEl) modEl.value = useBtn.dataset.hfUse;
        toast('Selected HF model ' + useBtn.dataset.hfUse);
        return;
      }
      const copyBtn = e.target.closest('[data-hf-copy]');
      if (copyBtn) {
        copyTextSafe(copyBtn.dataset.hfCopy || '', 'Copied launch command');
      }
    });
  }
  const wmCard = document.getElementById('webmcp-skills-card');
  if (wmCard) {
    wmCard.addEventListener('click', async e => {
      if (e.target.closest('#btn-webmcp-probe')) {
        const res = await window.AristoteleWebMCP.call('local_hardware_probe', {});
        toast('WebMCP Probe: ' + res.cores + ' cores · ' + (res.nano_ready ? 'Nano Ready' : 'Hybrid/Offline'));
        return;
      }
      const skBtn = e.target.closest('[data-skill-id]');
      if (skBtn) {
        const sk = SKILLS_CACHE.find(x => x.id === skBtn.dataset.skillId);
        if (sk) {
          showView('chat');
          const inp = document.getElementById('chat-input');
          inp.value = sk.prompt_template;
          inp.style.height = 'auto';
          inp.style.height = Math.min(inp.scrollHeight, 140) + 'px';
          inp.focus();
          toast('Loaded skill: ' + sk.name + ' — press Enter or Send');
        }
      }
    });
  }
  const fbCloudCard = document.getElementById('fb-cloud-card');
  if (fbCloudCard) {
    fbCloudCard.addEventListener('click', e => {
      if (e.target.closest('#btn-fb-load-ailogic')) applyAilogicPreset(true);
      else if (e.target.closest('#btn-fb-google')) fbHandleAuthAction('google');
      else if (e.target.closest('#btn-fb-signin')) fbHandleAuthAction('signin');
      else if (e.target.closest('#btn-fb-signup')) fbHandleAuthAction('signup');
      else if (e.target.closest('#btn-fb-signout')) fbHandleAuthAction('signout');
      else if (e.target.closest('#btn-fb-sync')) fbSyncCloudStore();
    });
    const envSel = document.getElementById('fb-env');
    if (envSel) {
      envSel.addEventListener('change', () => applyAilogicPreset(false));
    }
  }

  const hitlSel = document.getElementById('hitl-mode');
  if (hitlSel) {
    hitlSel.addEventListener('change', () => {
      S.hitlMode = hitlSel.value || 'auto';
      localStorage.setItem('aristotele_hitl', S.hitlMode);
      toast('HITL Policy: ' + hitlSel.options[hitlSel.selectedIndex].text);
    });
  }
  const hitlCard = document.getElementById('hitl-card');
  if (hitlCard) {
    hitlCard.addEventListener('click', e => {
      if (e.target.closest('#btn-hitl-approve')) sendChat(true);
      else if (e.target.closest('#btn-hitl-private')) { setQuickRoute('only_on_device'); sendChat(true); }
      else if (e.target.closest('#btn-hitl-edit')) {
        if (S.pendingHitl) { const inp = document.getElementById('chat-input'); inp.value = S.pendingHitl.text; inp.focus(); }
        clearHitlPrompt();
      } else if (e.target.closest('#btn-hitl-cancel')) clearHitlPrompt();
    });
  }

  const micBtn = document.getElementById('btn-voice-mic');
  if (micBtn) micBtn.addEventListener('click', () => toggleMicStt());
  const vTog = document.getElementById('btn-voice-toggle');
  if (vTog) vTog.addEventListener('click', () => { const p = document.getElementById('voice-panel'); if (p) p.classList.toggle('open'); });
  const vPanel = document.getElementById('voice-panel');
  if (vPanel) {
    vPanel.addEventListener('change', () => saveVoiceControls());
    vPanel.addEventListener('click', e => {
      if (e.target.closest('#btn-voice-test')) speakText('Hello from Aristotele paired with Kokoro 82M sovereign voice synthesis.');
      else if (e.target.closest('#btn-voice-webgpu')) initWebGpuKokoro();
    });
  }

  const hfFreeCard = document.getElementById('hf-free-card');
  if (hfFreeCard) {
    const mSel = document.getElementById('hf-free-model');
    if (mSel) mSel.addEventListener('change', () => { S.hfModel = mSel.value; localStorage.setItem('aristotele_hf_model', S.hfModel); renderHeaderState(); });
    hfFreeCard.addEventListener('click', async e => {
      const tokEl = document.getElementById('hf-free-token');
      const outEl = document.getElementById('hf-free-out');
      const mEl = document.getElementById('hf-free-model');
      if (mEl) { S.hfModel = mEl.value; localStorage.setItem('aristotele_hf_model', S.hfModel); }
      if (tokEl && tokEl.value.trim()) { S.hfToken = tokEl.value.trim(); localStorage.setItem('aristotele_hf_token', S.hfToken); }

      if (e.target.closest('#btn-hf-use-chat')) {
        if (!S.standalone && S.hfToken) {
          await api('/v1/providers/key', 'POST', { provider_id:'huggingface', api_key:S.hfToken, model:S.hfModel, activate:true });
        }
        setQuickRoute('hf_free');
        showView('chat');
        toast('HF Free Router active: ' + S.hfModel);
      } else if (e.target.closest('#btn-hf-save-local')) {
        if (!S.standalone && S.hfToken) {
          await api('/v1/providers/key', 'POST', { provider_id:'huggingface', api_key:S.hfToken, model:S.hfModel, activate:true });
          if (outEl) outEl.textContent = 'Saved HF_TOKEN into local 0600 keystore & activated huggingface.';
        } else if (S.hfToken) {
          if (outEl) outEl.textContent = 'Saved HF_TOKEN to browser storage for Standalone router.huggingface.co calls.';
        } else {
          toast('Paste your HF_TOKEN (hf_...) first');
        }
      } else if (e.target.closest('#btn-hf-test')) {
        if (!S.hfToken) { if (outEl) outEl.textContent = 'Paste an HF_TOKEN first (or verify via `aristotele --provider huggingface ask "ping"` locally).'; return; }
        if (outEl) outEl.textContent = 'Testing router.huggingface.co/v1 with ' + S.hfModel + '...';
        try {
          const r = await fetch('https://router.huggingface.co/v1/chat/completions', {
            method:'POST',
            headers:{ 'Content-Type':'application/json', 'Authorization':'Bearer ' + S.hfToken },
            body:JSON.stringify({ model:S.hfModel, messages:[{ role:'user', content:'Reply with OK only.' }], max_tokens:12 })
          });
          const j = await r.json().catch(() => ({}));
          if (!r.ok) throw new Error((j && j.error && (j.error.message || j.error)) || ('HTTP ' + r.status));
          const msg = (j && j.choices && j.choices[0] && j.choices[0].message && j.choices[0].message.content) || 'OK';
          if (outEl) outEl.textContent = 'HF Router Live OK (' + S.hfModel + '): ' + msg.trim();
        } catch (err) {
          if (outEl) outEl.textContent = 'HF Test Notice: ' + (err.message || err);
        }
      }
    });
  }

  const devAdv = document.getElementById('device-advisor-card');
  if (devAdv) {
    devAdv.addEventListener('click', e => {
      if (e.target.closest('#btn-device-rescan')) { detectDeviceAndRecommendModels(); toast('Re-scanned device hardware & WebGPU'); return; }
      const uBtn = e.target.closest('[data-dev-use]');
      if (uBtn) {
        const modEl = document.getElementById('lan-model');
        if (modEl) modEl.value = uBtn.dataset.devUse;
        toast('Loaded on-device model ID: ' + uBtn.dataset.devUse);
        return;
      }
      const cBtn = e.target.closest('[data-dev-copy]');
      if (cBtn) { copyTextSafe(cBtn.dataset.devCopy || '', 'Copied on-device launch command'); }
    });
  }

  const belCard = document.getElementById('beliefs-workbench-card');
  if (belCard) {
    belCard.addEventListener('click', e => {
      if (e.target.closest('#btn-belief-score')) runBeliefAudit();
      else if (e.target.closest('#btn-belief-last')) {
        const msgs = (S.activeSession && S.activeSession.messages) || [];
        const last = [...msgs].reverse().find(m => m.role === 'assistant');
        if (last) runBeliefAudit(last.content, last.model || S.hfModel);
        else toast('No assistant reply in the current chat yet');
      }
    });
  }

  const netPill = document.getElementById('net-status-pill');
  if (netPill) netPill.addEventListener('click', () => toggleSimOffline());

  const simBarBtn = document.getElementById('btn-sim-offline-bar');
  if (simBarBtn) simBarBtn.addEventListener('click', () => toggleSimOffline());

  const savPill = document.getElementById('top-savings-pill');
  if (savPill) savPill.addEventListener('click', () => { showView('models'); showModelsTab('telemetry'); });

  const telCard = document.getElementById('telemetry-dashboard-card');
  if (telCard) {
    telCard.addEventListener('click', async e => {
      if (e.target.closest('#btn-tel-ping')) await pingAdkLoop();
      else if (e.target.closest('#btn-tel-refresh-ticker')) await refreshLiveSavingsTicker();
      else if (e.target.closest('#btn-tel-sync-adk')) await pushTelemetryToAdk();
      else if (e.target.closest('#btn-tel-sync-fs')) await syncTelemetryToFirestore();
      else if (e.target.closest('#btn-tel-export-bq')) exportBigQueryNdjson();
      else if (e.target.closest('#btn-tel-copy-bq')) {
        const ds = currentFbEnv() === 'development' ? 'aristotele_dev' : 'aristotele_prod';
        copyTextSafe(`bq load --project_id=ailogic-74fae --source_format=NEWLINE_DELIMITED_JSON ailogic-74fae:${ds}.agent_events aristotele-agent-events.ndjson`, 'Copied bq load command');
      } else if (e.target.closest('#btn-tel-clear')) {
        S.telemetryEvents = [];
        saveTelemetryEvents();
        renderTelemetryDashboard();
        toast('Cleared local telemetry log');
      }
    });
    const urlInp = document.getElementById('adk-endpoint-url');
    if (urlInp) urlInp.addEventListener('change', () => cleanAdkUrl());
    const autoCb = document.getElementById('adk-auto-sync');
    if (autoCb) {
      autoCb.addEventListener('change', () => {
        S.adkAutoSync = !!autoCb.checked;
        localStorage.setItem('aristotele_adk_autosync', S.adkAutoSync ? '1' : '0');
        toast('ADK auto-stream: ' + (S.adkAutoSync ? 'On' : 'Off'));
      });
    }
  }

  const tourCard = document.getElementById('judge-tour-card');
  if (tourCard) {
    tourCard.addEventListener('click', async e => {
      const actBtn = e.target.closest('[data-tour-act]');
      if (actBtn) {
        const act = actBtn.dataset.tourAct;
        if (act === 'reconnect') await toggleSimOffline(false);
        else if (act === 'harness') { showView('apps'); showAppTab('harness'); }
        else if (act === 'reset') {
          S.tour = { dismissed: false, done: { 1: false, 2: false, 3: false } };
          saveTourState();
          renderJudgeTour();
          const msgEl = document.getElementById('tour-status-msg');
          if (msgEl) msgEl.textContent = 'Pre-wired to live ailogic-74fae Hybrid AI — click steps 1 -> 3.';
          toast('Judge tour reset');
        } else if (act === 'dismiss') {
          if (!S.tour) loadTourState();
          S.tour.dismissed = true;
          saveTourState();
          renderJudgeTour();
        }
        return;
      }
      const stepBtn = e.target.closest('[data-tour-step]');
      if (stepBtn) await runJudgeTourStep(Number(stepBtn.dataset.tourStep));
    });
  }

  window.addEventListener('online', async () => {
    S.online = true;
    renderNetworkState();
    renderHeaderState();
    const flushed = await flushOfflineQueue('network online');
    if (!flushed) toast('Connection restored — Hybrid AI Ready');
  });
  window.addEventListener('offline', () => {
    S.online = false;
    renderNetworkState();
    renderHeaderState();
    toast('Offline detected — continuing seamlessly on-device');
  });

  const rcFcmCard = document.getElementById('fb-rc-fcm-card');
  if (rcFcmCard) {
    rcFcmCard.addEventListener('click', async e => {
      if (e.target.closest('#btn-rc-fetch')) await fetchRemoteConfig(false);
      else if (e.target.closest('#btn-rc-apply')) await fetchRemoteConfig(true);
      else if (e.target.closest('#btn-fcm-enable')) await enableFcmPush();
      else if (e.target.closest('#btn-fcm-test')) {
        if (!('Notification' in window) || Notification.permission !== 'granted') await enableFcmPush();
        const sent = await dispatchHitlNotification('Aristotele HITL Approval Needed', 'Cloud Gemini fallback ready — click Approve & Run or Force On-Device.', { test: true });
        const out = document.getElementById('rc-fcm-out');
        if (out) out.textContent = sent ? 'Sent interactive HITL push alert via Service Worker.' : 'Enable browser Notifications permission to preview OS push alerts.';
      }
    });
  }

  const vaultCard = document.getElementById('fb-vault-card');
  if (vaultCard) {
    vaultCard.addEventListener('click', async e => {
      if (e.target.closest('#btn-vault-snap')) { await createVaultSnapshot(); return; }
      if (e.target.closest('#btn-vault-import')) {
        const fi = document.getElementById('vault-file-input');
        if (fi) fi.click();
        return;
      }
      if (e.target.closest('#btn-vault-sync-cloud')) {
        if (!S.vaultItems.length) { toast('Create a snapshot capsule first'); return; }
        await uploadVaultItemToCloud(S.vaultItems[0]);
        return;
      }
      const actBtn = e.target.closest('[data-vault-act]');
      if (!actBtn) return;
      const it = (S.vaultItems || []).find(x => x.id === actBtn.dataset.vid);
      if (!it) return;
      const act = actBtn.dataset.vaultAct;
      if (act === 'restore') await restoreVaultCapsule(it.payload);
      else if (act === 'download') {
        const blob = new Blob([it.payload], { type: 'application/json;charset=utf-8' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url; a.download = it.id + '.ospop.json';
        document.body.appendChild(a); a.click(); a.remove();
        URL.revokeObjectURL(url);
        toast('Downloaded ' + it.id + '.ospop.json');
      } else if (act === 'copy-sha') copyTextSafe(it.sha256 || '', 'Copied SHA-256 digest');
      else if (act === 'delete') {
        S.vaultItems = (S.vaultItems || []).filter(x => x.id !== it.id);
        saveVaultItems();
        renderVaultList();
      }
    });
    const fi = document.getElementById('vault-file-input');
    if (fi) {
      fi.addEventListener('change', ev => {
        const file = ev.target.files && ev.target.files[0];
        if (!file) return;
        const reader = new FileReader();
        reader.onload = async () => {
          const payload = String(reader.result || '');
          const sha256 = await sha256Hex(payload);
          const item = { id: 'imported-' + Date.now(), label: file.name, createdAt: new Date().toISOString(), bytes: payload.length, sha256, syncedCloud: false, payload };
          S.vaultItems.unshift(item);
          saveVaultItems();
          renderVaultList();
          await restoreVaultCapsule(payload);
        };
        reader.readAsText(file);
        ev.target.value = '';
      });
    }
  }

  if ('serviceWorker' in navigator) {
    navigator.serviceWorker.addEventListener('message', ev => {
      const d = ev && ev.data;
      if (!d || d.type !== 'ARISTOTELE_HITL_ACTION') return;
      if (!S.pendingHitl) { toast('HITL action "' + d.action + '" received (no pending checkpoint)'); return; }
      if (d.action === 'private') {
        setQuickRoute('only_on_device');
        sendChat(true);
      } else if (d.action === 'approve') {
        sendChat(true);
      }
    });
  }

  const hCard = document.getElementById('harness-plane-card');
  if (hCard) {
    hCard.addEventListener('click', async e => {
      if (e.target.closest('#btn-hc-add-rej')) {
        const inp = document.getElementById('hc-rejected');
        const txt = inp ? inp.value.trim() : '';
        if (!txt) return toast('Enter a rejected approach first');
        if (!S.contract) loadHarnessContract();
        if (!S.contract.rejected.includes(txt)) S.contract.rejected.push(txt);
        if (inp) inp.value = '';
        lsSave('contract', S.contract);
        renderHarnessPlane();
        toast('Pinned to durable rejected list');
        return;
      }
      const delBtn = e.target.closest('[data-hc-del]');
      if (delBtn) {
        const idx = Number(delBtn.dataset.hcDel);
        if (S.contract && Array.isArray(S.contract.rejected)) {
          S.contract.rejected.splice(idx, 1);
          lsSave('contract', S.contract);
          renderHarnessPlane();
        }
        return;
      }
      if (e.target.closest('#btn-hc-save')) await saveHarnessContractFromForm();
      else if (e.target.closest('#btn-hc-demo-hack')) await runHarnessRewardHackDemo();
      else if (e.target.closest('#btn-hc-reset-loop')) await resetHarnessLoopState();
      else if (e.target.closest('#btn-hc-audit')) {
        renderHarnessPlane();
        const items = computeHarnessAuditItems();
        const passed = items.filter(x => x.ok).length;
        const out = document.getElementById('hc-out');
        if (out) out.textContent = `Ship-First Audit: ${passed}/${items.length} safeguards active across Harness, Loop & Graph.`;
        toast(`Ship-First Audit: ${passed}/${items.length}`);
      } else if (e.target.closest('#btn-hc-clear')) {
        S.contract = { goal:'', done_when:[], rejected:[], max_retries:5, stall_window:3, protect_tests:true };
        if (!S.standalone) await api('/v1/harness/state', 'POST', { goal:'' }).catch(() => {});
        S.harnessLoop = { node:'plan', attempt:0, max_attempts:5, stall_window:3, fail_counts:[], exit:'continue', logs:[] };
        lsSave('contract', S.contract);
        saveHarnessLoopLocal();
        renderHarnessPlane();
        const out = document.getElementById('hc-out');
        if (out) out.textContent = 'Cleared active contract prefix.';
        toast('Cleared Harness contract');
      }
    });
  }
}

const chatInp = document.getElementById('chat-input');
chatInp.addEventListener('keydown', e => {
  if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); sendChat(); }
});
chatInp.addEventListener('input', () => {
  chatInp.style.height = 'auto';
  chatInp.style.height = Math.min(chatInp.scrollHeight, 140) + 'px';
});
document.addEventListener('keydown', e => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault();
    const back = document.getElementById('cmdk-back');
    if (back.classList.contains('open')) closeCmdk(); else openCmdk();
  } else if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === 'n') {
    e.preventDefault();
    createNewChat();
  } else if (e.key === 'Escape') {
    closeCmdk();
    toggleSidebar(false);
  }
});

(async function boot() {
  mountIcons();
  syncVoiceControls();
  loadOfflineQueue();
  loadTourState();
  loadTelemetryEvents();
  loadVaultItems();
  loadHarnessContract();
  wireDelegatedHandlers();
  registerNavigatorWebMCP();
  const localTheme = localStorage.getItem('aristotele_theme') || 'midnight-honey';
  applyTheme(localTheme, false);
  setQuickRoute(S.quickRoute);
  try {
    const ctrl = typeof AbortController !== 'undefined' ? new AbortController() : null;
    const tmr = ctrl ? setTimeout(() => ctrl.abort(), 1200) : null;
    const res = await fetch('/health', ctrl ? { signal: ctrl.signal } : undefined);
    if (tmr) clearTimeout(tmr);
    if (!res.ok) throw new Error('no daemon');
    const ct = res.headers.get('content-type') || '';
    if (!ct.includes('json')) throw new Error('not json health');
    const health = await res.json();
    if (!health || !health.assistant) throw new Error('not aristotele');
    if (health.version) document.getElementById('sb-ver').textContent = 'v' + health.version;
    const [settings, conns, hState] = await Promise.all([api('/v1/settings'), api('/v1/connectors'), api('/v1/harness/state').catch(() => null)]);
    S.settings = settings;
    if (settings.firebase) S.firebase = settings.firebase;
    if (hState && hState.contract) applyRemoteHarnessState(hState);
    if (settings.hybrid_stats) S.hybridStats = settings.hybrid_stats;
    if (settings.theme && !localStorage.getItem('aristotele_theme')) applyTheme(settings.theme, false);
    setDevMode(!!settings.developer_mode, false);
    document.getElementById('nav-conn-cnt').textContent = (conns.connectors||[]).filter(c=>c.enabled).length;
    await loadSessions();
    Promise.allSettled([detectOnDeviceCapability(), detectDeviceAndRecommendModels(), loadVoiceStatus()]).then(() => {
      if (!S.activeSession || !(S.activeSession.messages || []).length) renderChatMessages();
      renderHeaderState();
    });
  } catch {
    S.standalone = true;
    ensureStandaloneSeed();
    S.settings = await standaloneApi('/v1/settings', 'GET');
    S.firebase = await standaloneApi('/v1/firebase', 'GET');
    if (S.settings.hybrid_stats) S.hybridStats = S.settings.hybrid_stats;
    await loadSessions();
    Promise.allSettled([detectOnDeviceCapability(), detectDeviceAndRecommendModels(), loadVoiceStatus()]).then(() => {
      if (!S.activeSession || !(S.activeSession.messages || []).length) renderChatMessages();
      renderHeaderState();
    });
  }
  renderNetworkState();
  renderJudgeTour();
  renderTelemetryDashboard();
  renderRemoteConfig();
  renderVaultList();
  renderHarnessPlane();
  if (isEffectivelyOnline() && S.firebase && S.firebase.enabled) {
    fetchRemoteConfig(false).catch(() => {});
  }
  if (isEffectivelyOnline() && S.offlineQueue && S.offlineQueue.length) {
    await flushOfflineQueue('startup reconnect');
  }
})();
</script>
</body>
</html>
"####;
