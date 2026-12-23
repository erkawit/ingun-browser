{
const $ = id => document.getElementById(id), all = q => document.querySelectorAll(q), root = document.documentElement, R = window.RELEASE;
const EN = {
  skip:"Skip to content", n1:"Why it is light", n2:"Web engine", n3:"Features", n4:"Themes", n5:"Download",
  h1:"The whole web, without weighing down your device", sub:"IngUn Browser is a web browser for Windows, Mac and Android, designed to keep the app small and RAM use low.",
  cta:"See development status", src:"Source code on GitHub", cap:"Mock-up of the app with sample sites. Try switching, closing or opening tabs",
  soi1:"Chicken khao soi in rich coconut broth", soi2:"20 min prep, 40 min simmer, serves 4",
  a1:"Tabs you are not looking at should rest", a2:"Most of a browser’s RAM goes to pages left open. IngUn Browser is planned to put unused tabs to sleep, then load them again when you come back.", a3:"Move the slider to see which tabs would rest. Pinned tabs and tabs playing sound keep running.", a4:"Rest tabs unused for more than",
  e1:"It uses the web engine your device already has", e2:"Most browsers carry a large engine of their own. IngUn Browser uses the one the system provides, so the app is smaller and the engine gets its security updates along with the system.",
  e3:"Built on Chromium like Microsoft Edge, and updates itself automatically", e4:"The same engine as Safari, updated with macOS", e5:"Built on Chromium and updated through Google Play",
  e6:"The trade-off: Firefox add-ons will not work, and pages may look slightly different between Mac and Windows.",
  f1:"The tools you need, familiar from Firefox", f2:"This is the plan for the first version. The list may change during development.",
  g1:"Tabs", g1a:"Open many tabs and switch quickly", g1b:"Reopen a tab you just closed", g1c:"Rest unused tabs", g2:"Search and save", g2a:"One box for addresses and searches", g2b:"Bookmarks and history", g2c:"Download manager",
  g3:"Privacy", g3a:"Private window that keeps no history once closed", g3b:"Block trackers from other sites", g3c:"Clear browsing data", g4:"Reading", g4a:"Find words in a page", g4b:"Zoom pages in and out", g4c:"Light and dark themes",
  k0:"The shortcuts you already use", l1:"Light by day, dark by night", l2:"Choose a theme, or follow your device’s setting. Press a picture to try it on this page.",
  d1:"The first version is in development", d2:"There are no files to download yet, and no RAM or speed results. We will publish numbers once the real app has been tested.", d3:"Follow progress on GitHub",
  dn:"One coffee buys this project a little more time...", db:"Donate with Buy Me a Coffee", top:"Back to top"
};
const TH = {}; for (const e of all("[data-i]")) TH[e.dataset.i] ??= e.textContent;
let lang = "th"; try { lang = localStorage.lang === "en" ? "en" : "th"; } catch {}
const T = (th, en) => lang === "en" ? en : th;
const save = (k, v) => { try { localStorage[k] = v; } catch {} };
const icon = n => `<svg class="i" aria-hidden="true"><use href="#i-${n}"/></svg>`;

// Mock browser window
const SITES = {
  nan: { c:"#ff7a3c", url:"nan-trip.example", t:() => T("เที่ยวน่านหน้าหนาว", "Nan in winter"), h:() => T("เช้าหน้าหนาวที่น่าน ก่อนหมอกจาง", "A winter morning in Nan, before the mist lifts"), p:() => T("เส้นทางสองวันจากตัวเมืองขึ้นดอย พร้อมจุดแวะดูพระอาทิตย์ขึ้น", "A two-day route from town into the hills, with stops for sunrise") },
  soi: { c:"#2f8f83", url:"krua.example", t:() => T("สูตรข้าวซอยไก่", "Khao soi recipe"), h:() => T(TH.soi1, EN.soi1), p:() => T(TH.soi2, EN.soi2) },
  start: { c:"#5b16e0", url:"", t:() => T("แท็บใหม่", "New tab") }
};
let tabs = [{ s:"nan" }, { s:"soi" }, { s:"start" }], cur = 0;
function drawWin(focus) {
  const tab = tabs[cur], s = SITES[tab.s];
  $("win").innerHTML = `<div class="tabs">${tabs.map((t, i) => `<div class="tab${i === cur ? " on" : ""}"><button type="button" class="go" data-go="${i}"${i === cur ? ' aria-current="true"' : ""}><i class="dot" style="background:${SITES[t.s].c}"></i><span>${SITES[t.s].t()}</span></button><button type="button" class="x" data-x="${i}" aria-label="${T("ปิดแท็บ", "Close tab")} ${SITES[t.s].t()}">${icon("x")}</button></div>`).join("")}<button type="button" class="new" aria-label="${T("เปิดแท็บใหม่", "New tab")}"${tabs.length > 4 ? " disabled" : ""}>${icon("plus")}</button></div>
  <div class="bar">${icon("left")}${icon("right")}${icon("reload")}<div class="url">${icon(s.url ? "shield" : "search")}<span>${s.url || T("ค้นหาหรือพิมพ์ที่อยู่เว็บ", "Search or enter address")}</span>${s.url ? `<button type="button" class="star" aria-pressed="${!!s.star}" aria-label="${T("บุ๊กมาร์ก", "Bookmark")}">${icon("star")}</button>` : ""}</div>${icon("menu")}</div>
  <div class="view">${s.url ? `<svg class="pic" aria-hidden="true"><use href="#s-${tab.s === "nan" && innerWidth > 760 ? "nanw" : tab.s}"/></svg><div class="txt"><h3>${s.h()}</h3><p>${s.p()}</p></div>` : `<div class="start"><img src="img/logo-192.webp" alt="" width="104" height="104"><div class="box">${icon("search")}<span>${T("ค้นหาบนเว็บ", "Search the web")}</span></div><div class="tiles">${["nan", "soi"].map(k => `<button type="button" data-open="${k}"><svg aria-hidden="true"><use href="#s-${k}"/></svg>${T(k === "nan" ? "เที่ยวน่าน" : "ข้าวซอย", k === "nan" ? "Nan trip" : "Khao soi")}</button>`).join("")}</div></div>`}</div>`;
  if (focus) ($("win").querySelector(focus) || $("win").querySelector(".tab.on .go")).focus({ preventScroll: true });
}
$("win").addEventListener("click", e => {
  const b = e.target.closest("button"); if (!b) return;
  let f = ".tab.on .go";
  if (b.dataset.go) cur = +b.dataset.go;
  else if (b.dataset.x) { const i = +b.dataset.x; tabs.splice(i, 1); if (!tabs.length) tabs = [{ s:"start" }]; if (i < cur || cur >= tabs.length) cur = Math.max(0, cur - 1); }
  else if (b.dataset.open) tabs[cur] = { s:b.dataset.open };
  else if (b.classList.contains("star")) { const s = SITES[tabs[cur].s]; s.star = !s.star; f = ".star"; }
  else { tabs.push({ s:"start" }); cur = tabs.length - 1; }
  drawWin(f);
});

// Resting tabs: [Thai, English, colour, minutes unused, reason it stays awake]
const NAPS = [["เที่ยวน่านหน้าหนาว", "Nan in winter", "#ff7a3c", 0, "now"], ["อีเมล", "Email", "#5b16e0", 95, "pin"], ["เพลงฟังตอนทำงาน", "Music for work", "#d3124f", 50, "sound"], ["สูตรข้าวซอยไก่", "Khao soi recipe", "#2f8f83", 12], ["เทียบราคาตั๋วรถ", "Bus ticket prices", "#1f7ae0", 40], ["ข่าวเช้านี้", "This morning’s news", "#e0a100", 110]];
function drawNaps() {
  const m = +$("mins").value, why = { now:T("กำลังดูอยู่", "Viewing now"), pin:T("ปักหมุดไว้", "Pinned"), sound:T("กำลังเล่นเสียง", "Playing sound") }; let n = 0;
  $("mout").textContent = T(`${m} นาที`, `${m} minutes`);
  $("naps").innerHTML = NAPS.map(([th, en, c, t, w]) => { const z = !w && t > m; n += z; return `<li${z ? ' class="z"' : ""}><i class="dot" style="background:${c}"></i><span>${T(th, en)}<small>${[why[w], t ? T(`ไม่ได้ใช้ ${t} นาที`, `Unused for ${t} minutes`) : ""].filter(Boolean).join(", ")}</small></span><em>${z ? T("พักอยู่", "Resting") : T("ทำงาน", "Running")}</em></li>`; }).join("");
  $("nsum").textContent = T(`พัก ${n} จาก ${NAPS.length} แท็บ`, `${n} of ${NAPS.length} tabs resting`);
}
$("mins").addEventListener("input", drawNaps);

// Shortcuts: the same keys Firefox uses
let os = /Mac/.test(navigator.platform) ? "mac" : "win";
const KEYS = [["เปิดแท็บใหม่", "New tab", "T"], ["เปิดแท็บที่ปิดไป", "Reopen closed tab", "Shift T"], ["ไปที่ช่องที่อยู่", "Go to address bar", "L"], ["ค้นหาในหน้า", "Find in page", "F"], ["บุ๊กมาร์กหน้านี้", "Bookmark this page", "D"], ["หน้าต่างส่วนตัว", "Private window", "Shift P"]];
function drawKeys() {
  $("keys").innerHTML = KEYS.map(([th, en, k]) => `<div><dt>${T(th, en)}</dt><dd>${[os === "mac" ? "⌘" : "Ctrl", ...k.split(" ")].map(x => `<kbd>${x}</kbd>`).join("")}</dd></div>`).join("");
  for (const b of $("os").children) b.setAttribute("aria-pressed", b.dataset.o === os);
}
$("os").addEventListener("click", e => { const b = e.target.closest("button"); if (b) { os = b.dataset.o; drawKeys(); } });

// Theme
const dark = matchMedia("(prefers-color-scheme:dark)"), theme = () => root.dataset.theme || (dark.matches ? "dark" : "light");
function drawTheme() { for (const b of all("[data-t]")) b.setAttribute("aria-pressed", b.dataset.t === theme()); }
document.addEventListener("click", e => { const b = e.target.closest("[data-t]"); if (b) { root.dataset.theme = b.dataset.t; save("theme", b.dataset.t); drawTheme(); } });
dark.addEventListener("change", drawTheme);
function drawModes() {
  $("modes").innerHTML = ["light", "dark"].map(t => `<button type="button" class="mode" data-t="${t}"><span class="mini"><span class="mt"><i></i><i></i><i></i></span><span class="url">${icon("shield")}<span>nan-trip.example</span></span><svg class="pic" aria-hidden="true"><use href="#s-nan"/></svg><span class="mx">${SITES.nan.h()}<small>${SITES.nan.p()}</small></span></span><span class="lab">${icon(t === "light" ? "sun" : "moon")}${t === "light" ? T("โทนสว่าง", "Light") : T("โทนมืด", "Dark")}</span></button>`).join("");
}

// Downloads, from release.js
function drawGet() {
  const P = [["Windows", R.windows, "WebView2"], ["Mac", R.mac, "WebKit"], ["Android", R.android, "Android WebView"]], ready = P.some(p => p[1].url);
  $("get").innerHTML = P.map(([n, p, eng]) => `<div><h3>${n}</h3><p>${[p.requires || T(`ใช้ ${eng}`, `Uses ${eng}`), p.size].filter(Boolean).join(", ")}</p>${p.url ? `<a class="btn" href="${p.url}">${T("ดาวน์โหลด", "Download")} ${R.version}</a>` : `<span class="st">${T("กำลังพัฒนา", "In development")}</span>`}</div>`).join("");
  if (ready) { $("cta").textContent = T("ดาวน์โหลด", "Download"); $("dh").textContent = T("ดาวน์โหลด IngUn Browser", "Download IngUn Browser"); $("dp").textContent = ""; }
}

function draw() {
  root.lang = lang;
  for (const e of all("[data-i]")) e.textContent = (lang === "en" ? EN : TH)[e.dataset.i];
  $("lang").textContent = lang === "en" ? "ไทย" : "English"; $("lang").lang = lang === "en" ? "th" : "en";
  $("theme").setAttribute("aria-label", T("โทนสี", "Theme")); $("os").setAttribute("aria-label", T("ระบบ", "System"));
  $("theme").children[0].setAttribute("aria-label", T("โทนสว่าง", "Light")); $("theme").children[1].setAttribute("aria-label", T("โทนมืด", "Dark"));
  document.title = T("IngUn Browser | เว็บเบราว์เซอร์สำหรับ Windows, Mac และ Android", "IngUn Browser | Web browser for Windows, Mac and Android");
  drawWin(); drawNaps(); drawKeys(); drawModes(); drawGet(); drawTheme();
}
for (const a of all("[data-repo]")) a.href = R.repo;
$("lang").addEventListener("click", () => { lang = lang === "en" ? "th" : "en"; save("lang", lang); draw(); });
draw();
}
