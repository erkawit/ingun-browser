{
const $ = id => document.getElementById(id), all = q => document.querySelectorAll(q), root = document.documentElement, R = window.RELEASE, RAM = window.RAM;
if (!R.published) for (const p of [R.windows, R.mac, R.linux, R.android]) p.url = p.portable = p.size = "";
const EN = {
  skip:"Skip to content", n1:"Why it is light", n2:"Web engine", n3:"Features", n4:"Themes", n5:"Download", n7:"User guide",
  h1:"The whole web, without weighing down your device", sub:"IngUn Browser is a web browser for Windows, Mac, Linux and Android, designed to keep the app small and RAM use low.",
  cta:"See development status", src:"Source code on GitHub", cap:"Mock-up of the app with sample sites. Try switching, closing or opening tabs",
  soi1:"Chicken khao soi in rich coconut broth", soi2:"20 min prep, 40 min simmer, serves 4",
  a1:"Tabs you are not looking at should rest", a2:"Most of a browser’s RAM goes to pages left open. IngUn Browser puts unused tabs to sleep, then reloads the page when you come back.", a3:"Choose from three levels. Tabs that play sound or hold text you typed keep running. The times shown are for Windows, Mac and Linux.", a4:"Rest unused tabs",
  v1:"Never", v2:"Balanced (5 min)", v3:"Save most (1 min)", n6:"RAM results",
  r1:"The start page uses 62 MB of RAM", r2:"We compared it with Chrome, Edge and Firefox on the same Windows setup. The start page and a PDF use the least of the four. With five sites open, the saving comes from resting tabs. With no resting tabs it uses about as much as Chrome and slightly more than Edge.",
  r3:"Measured on 24 December 2026 with app version 0.2.0 on GitHub Actions Windows machines, with new profiles, median of 3 runs. The start page and the PDF were measured 20 seconds after opening and the five sites after 45 seconds, except the row with resting tabs, measured after about 2 minutes. The sites were Wikipedia, GitHub, BBC News, MDN and Hacker News. Results on your device may differ.", r4:"See the measuring script",
  e1:"It uses the web engine your device already has", e2:"Most browsers carry a large engine of their own. IngUn Browser uses the one the system provides, so the app is smaller and the engine gets its security updates along with the system.",
  e3:"Built on Chromium like Microsoft Edge, and updates itself automatically", e4:"The same engine as Safari, updated with macOS", e5:"Built on Chromium and updated through Google Play", e7:"WebKit for Linux, updated with your distribution",
  e6:"The trade-off: Firefox add-ons will not work, and pages may look slightly different between Windows and Mac or Linux.",
  f1:"The tools you need, familiar from Firefox", f2:"What the first version has on Windows, Mac, Linux and Android. Some things work differently on each system.",
  g1:"Tabs", g1a:"Reopen your tabs when the app starts", g1b:"Reopen a tab you just closed", g1c:"Rest unused tabs", g1d:"Pinned tabs come back instantly, for about 14 MB of RAM each", g2:"Search and save", g2a:"One box for addresses and searches", g2b:"Bookmarks and history", g2c:"Download progress and file list", g2d:"Can ask where to save each download",
  g3:"Privacy", g3a:"Private window that keeps no history once closed", g3b:"Block ads and trackers, with an off switch per site", g3e:"Hide gambling ads on other websites", g3f:"Warn before sites on a list of fraud sites", g3c:"Clear browsing data", g3d:"Tells you about new versions and updates inside the app on Windows, Mac and Linux", g4:"Reading", g4a:"Find words in a page", g4b:"Zoom pages in and out", g4c:"Light and dark themes",
  g5:"An account on your device", g5d:"Asks before it keeps passwords and keys", g5a:"Passwords stored encrypted on your device", g5b:"Recovery code and backup file for moving devices", g5c:"Import bookmarks and passwords from other browsers",
  g6:"PDF and saving pages", g6a:"Built-in PDF viewer, can be the default on Windows", g6b:"Print web pages and PDF files, with a built-in preview on Windows", g6c:"Capture a whole page as PNG or PDF", g6d:"Merge, split, delete and reorder PDF pages on Windows and Linux",
  k0:"Firefox-style shortcuts on your computer", l1:"Light by day, dark by night", l2:"Choose a theme, or follow your device’s setting. Press a picture to try it on this page.",
  d1:"The first version is in development", d2:"The app passes its automated tests on Windows, Mac, Linux and Android, but it is not open for download yet.", d3:"Follow progress on GitHub", d4:"Read the user guide",
  o0:"If your computer warns you the first time", o1:"The warning appears because the installer does not have a publisher certificate from Microsoft or Apple yet. Only open files you downloaded from this page.",
  o2:"Open the installer. If a blue window says Windows protected your PC, press More info", o3:"Check that the file name is IngUn-Browser-Setup-x64.exe, then press Run anyway",
  o4:"Open the app once. When your Mac says it cannot be opened, press Done", o5:"Open System Settings, choose Privacy & Security and scroll down to Security", o6:"Press Open Anyway and enter your Mac password",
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

// Resting tabs, with the desktop app's rule. [Thai, English, colour, minutes unused, reason it stays awake]
const NAPS = [["เที่ยวน่านหน้าหนาว", "Nan in winter", "#ff7a3c", 0, "now"], ["อีเมลที่เขียนค้างไว้", "Unfinished email", "#5b16e0", 12, "typed"], ["เพลงฟังตอนทำงาน", "Music for work", "#d3124f", 8, "sound"], ["สูตรข้าวซอยไก่", "Khao soi recipe", "#2f8f83", 3], ["เทียบราคาตั๋วรถ", "Bus ticket prices", "#1f7ae0", 7], ["ข่าวเช้านี้", "This morning’s news", "#e0a100", 30]];
let level = "balanced";
function drawNaps() {
  const after = { off:Infinity, balanced:5, max:1 }[level], why = { now:T("กำลังดูอยู่", "Viewing now"), typed:T("มีข้อความที่พิมพ์ค้างไว้", "Holds text you typed"), sound:T("กำลังเล่นเสียง", "Playing sound") }; let n = 0;
  for (const b of $("lv").children) b.setAttribute("aria-pressed", b.dataset.l === level);
  $("naps").innerHTML = NAPS.map(([th, en, c, t, w]) => { const z = !w && t >= after; n += z; return `<li${z ? ' class="z"' : ""}><i class="dot" style="background:${c}"></i><span>${T(th, en)}<small>${[why[w], t ? T(`ไม่ได้ใช้ ${t} นาที`, `unused for ${t} minutes`) : ""].filter(Boolean).join(", ")}</small></span><em>${z ? T("พักอยู่", "Resting") : T("ทำงาน", "Running")}</em></li>`; }).join("");
  $("nsum").textContent = T(`พัก ${n} จาก ${NAPS.length} แท็บ`, `${n} of ${NAPS.length} tabs resting`);
}
$("lv").addEventListener("click", e => { const b = e.target.closest("button"); if (b) { level = b.dataset.l; drawNaps(); } });

// Memory bars. All groups share one scale, so lengths compare across them.
function drawBars() {
  const max = Math.max(...Object.values(RAM).flat().map(r => r[1]));
  const sub = { rest:T("โหมดประหยัดสุด พักแท็บแล้ว", "save-most mode, tabs resting"), awake:T("ไม่พักแท็บ", "every tab awake") };
  $("bars").innerHTML = [[T("หน้าเริ่มต้น", "Start page"), RAM.start], [T("เปิด PDF 100 หน้า", "A 100-page PDF"), RAM.pdf], [T("เปิด 5 เว็บ", "Five sites open"), RAM.five]].map(([h, rows]) => `<div><h3>${h}</h3><ul>${rows.map(([n, v, s]) => `<li${n === "IngUn" ? ' class="us"' : ""}><span>${n}${s ? `<small>${sub[s]}</small>` : ""}</span><div><i style="width:${v / max * 100}%"></i><b>${v.toLocaleString("en")} MB</b></div></li>`).join("")}</ul></div>`).join("");
}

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

// The button is the .deb file for x64. The other files are links below it.
function linuxFiles(p) {
  const row = (name, f) => `<p>${name}: ${[["deb", ".deb"], ["rpm", ".rpm"], ["tar", ".tar.gz"]].filter(([k]) => f[k]).map(([k, n]) => `<a href="${f[k]}">${n}</a>`).join(", ")}</p>`;
  return `<p>${T(".deb สำหรับ Ubuntu, Debian และ Mint, .rpm สำหรับ Fedora และ openSUSE, .tar.gz สำหรับระบบอื่น", ".deb for Ubuntu, Debian and Mint, .rpm for Fedora and openSUSE, .tar.gz for others")}</p>${row("x64", { deb: p.url, rpm: p.rpm, tar: p.tar })}${p.arm ? row("ARM64", p.arm) : ""}`;
}

// Downloads, from release.js
function drawGet() {
  const P = [["Windows", R.windows, "WebView2"], ["Mac", R.mac, "WebKit"], ["Linux", R.linux, "WebKitGTK"], ["Android", R.android, "Android WebView"]], ready = P.some(p => p[1].url);
  $("get").innerHTML = P.map(([n, p, eng]) => `<div><h3>${n}</h3><p>${[p.requires || T(`ใช้ ${eng}`, `Uses ${eng}`), p.size].filter(Boolean).join(", ")}</p>${p.url ? `<a class="btn" href="${p.url}">${T("ดาวน์โหลด", "Download")} ${R.version}</a>${p.portable ? `<p><a href="${p.portable}">${T("รุ่นพกพา ไม่ต้องติดตั้ง", "Portable version, no installation")}</a></p>` : ""}${p.rpm ? linuxFiles(p) : ""}` : `<span class="st">${ready ? T("เปิดให้ดาวน์โหลดภายหลัง", "Coming later") : T("กำลังพัฒนา", "In development")}</span>`}</div>`).join("");
  $("notes").href = R.repo; $("first-open").hidden = !ready;
  if (!ready) return;
  const later = P.filter(p => !p[1].url).map(p => p[0]).join(", ");
  $("herodl").innerHTML = P.filter(p => p[1].url).map(([n, p]) => `<a class="btn" href="${p.url}">${icon("down")}${T("ดาวน์โหลดสำหรับ", "Download for")} ${n}</a>`).join("");
  $("dh").textContent = T("ดาวน์โหลด IngUn Browser", "Download IngUn Browser");
  $("dp").textContent = T(`รุ่น ${R.version} เปิดให้ดาวน์โหลดแล้ว`, `Version ${R.version} is ready to download.`) + (later ? T(` ส่วน ${later} จะตามมาภายหลัง`, ` ${later} will follow later.`) : "");
  $("notes").href = R.repo + "/releases/tag/v" + R.version; $("notes").textContent = T("ดูรายละเอียดรุ่นนี้บน GitHub", "See this version on GitHub");
}

function draw() {
  root.lang = lang;
  for (const e of all("[data-i]")) e.textContent = (lang === "en" ? EN : TH)[e.dataset.i];
  $("lang").textContent = lang === "en" ? "ไทย" : "English"; $("lang").lang = lang === "en" ? "th" : "en";
  $("theme").setAttribute("aria-label", T("โทนสี", "Theme")); $("os").setAttribute("aria-label", T("ระบบ", "System"));
  $("theme").children[0].setAttribute("aria-label", T("โทนสว่าง", "Light")); $("theme").children[1].setAttribute("aria-label", T("โทนมืด", "Dark"));
  document.title = T("IngUn Browser | เว็บเบราว์เซอร์สำหรับ Windows, Mac, Linux และ Android", "IngUn Browser | Web browser for Windows, Mac, Linux and Android");
  drawWin(); drawNaps(); drawBars(); drawKeys(); drawModes(); drawGet(); drawTheme();
}
for (const a of all("[data-repo]")) a.href = R.repo;
$("method").href = R.repo + "/blob/78482f74ef9315c0980fa93d8183b2da43589f38/desktop/tests/memory.py";
$("lang").addEventListener("click", () => { lang = lang === "en" ? "th" : "en"; save("lang", lang); draw(); });
draw();
}
