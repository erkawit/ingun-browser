'use strict';
const $ = id => document.getElementById(id);
const post = (c, more) => window.ipc.postMessage(JSON.stringify({ c, ...more }));

const TEXT = {
  newTab: ['แท็บใหม่', 'New tab'], back: ['ย้อนกลับ', 'Back'], fwd: ['ไปข้างหน้า', 'Forward'],
  reload: ['โหลดใหม่', 'Reload'], stop: ['หยุดโหลด', 'Stop'], home: ['หน้าแรก', 'Home'], menu: ['เมนู', 'Menu'],
  bookmark: ['บันทึกหน้านี้เป็นบุ๊กมาร์ก', 'Bookmark this page'], unbookmark: ['ลบบุ๊กมาร์กของหน้านี้', 'Remove this bookmark'],
  print: ['พิมพ์', 'Print'], downloads: ['ดาวน์โหลด', 'Downloads'], bookmarks: ['บุ๊กมาร์ก', 'Bookmarks'], history: ['ประวัติ', 'History'], settings: ['การตั้งค่า', 'Settings'],
  zoomReset: ['กลับเป็นขนาดปกติ', 'Reset zoom'], private: ['ส่วนตัว', 'Private'],
  address: ['ค้นหาหรือพิมพ์ที่อยู่เว็บ', 'Search or enter an address'],
  findPlaceholder: ['ค้นหาในหน้านี้', 'Find in page'], findPrev: ['ก่อนหน้า', 'Previous'], findNext: ['ถัดไป', 'Next'], closeFind: ['ปิดการค้นหา', 'Close find'],
  shieldOn: ['กำลังบล็อกโฆษณาและตัวติดตามในเว็บนี้ คลิกเพื่ออนุญาต', 'Blocking ads and trackers here. Click to allow them'],
  shieldOff: ['เว็บนี้แสดงโฆษณาและตัวติดตามได้ คลิกเพื่อบล็อก', 'Ads and trackers are allowed here. Click to block them'],
  secure: ['การเชื่อมต่อเข้ารหัส', 'The connection is encrypted'], insecure: ['การเชื่อมต่อไม่เข้ารหัส อย่ากรอกรหัสผ่านหรือข้อมูลบัตร', 'Not encrypted. Do not enter passwords or card details'],
  asleep: ['แท็บนี้พักอยู่เพื่อประหยัด RAM คลิกเพื่อเปิด', 'Asleep to save memory. Click to open'],
  mute: ['ปิดเสียง', 'Mute'], unmute: ['เปิดเสียง', 'Unmute'], closeTab: ['ปิดแท็บ', 'Close tab'],
  searchFor: ['ค้นหา', 'Search'], goTo: ['ไปที่', 'Go to'],
  privateNote: ['หน้าต่างนี้ไม่บันทึกประวัติ และจะลบคุกกี้เมื่อคุณปิดหน้าต่าง ไฟล์ที่ดาวน์โหลดและบุ๊กมาร์กยังอยู่ ผู้ให้บริการอินเทอร์เน็ตและเว็บที่คุณเปิดยังเห็นการใช้งานได้', 'This window keeps no history and deletes its cookies when you close it. Downloaded files and bookmarks stay. Your internet provider and the sites you open can still see your activity.'],
  privateTitle: ['หน้าต่างส่วนตัว', 'Private window'],
  crash: ['หน้านี้หยุดทำงาน', 'This page stopped working'], crashNote: ['แท็บอื่นยังใช้งานได้ตามปกติ', 'Your other tabs are not affected.'],
  error: ['เปิดหน้านี้ไม่ได้', 'This page could not be opened'], errorNote: ['ตรวจสอบที่อยู่เว็บและการเชื่อมต่ออินเทอร์เน็ต แล้วลองอีกครั้ง', 'Check the address and your internet connection, then try again.'],
  retry: ['ลองอีกครั้ง', 'Try again'], unknown: ['ไม่พบหน้านี้ใน IngUn Browser', 'IngUn Browser has no such page'],
  searchHistory: ['ค้นหาประวัติ', 'Search history'], noHistory: ['ไม่มีประวัติ', 'No history'], noBookmarks: ['ยังไม่มีบุ๊กมาร์ก กดรูปดาวในช่องที่อยู่เพื่อบันทึกหน้าเว็บ', 'No bookmarks yet. Click the star in the address bar to save a page'], noDownloads: ['ยังไม่มีไฟล์ที่ดาวน์โหลด', 'No downloads yet'],
  remove: ['ลบ', 'Remove'], rename: ['แก้ชื่อ', 'Rename'], show: ['เปิดโฟลเดอร์', 'Show in folder'], import: ['นำเข้า', 'Import'], export: ['ส่งออก', 'Export'],
  active: ['กำลังดาวน์โหลด', 'Downloading'], done: ['เสร็จแล้ว', 'Done'], failed: ['ไม่สำเร็จ', 'Failed'], missing: ['ไฟล์ถูกย้ายหรือลบแล้ว', 'File moved or deleted'],
  clearHistory: ['ล้างประวัติ', 'Clear history'], today: ['วันนี้', 'Today'], yesterday: ['เมื่อวาน', 'Yesterday'],
  look: ['การแสดงผล', 'Appearance'], theme: ['ธีม', 'Theme'], system: ['ตามระบบ', 'Match system'], light: ['สว่าง', 'Light'], dark: ['มืด', 'Dark'],
  lang: ['ภาษา', 'Language'], bar: ['แสดงแถบบุ๊กมาร์ก', 'Show bookmarks bar'],
  speed: ['ความเร็วและ RAM', 'Speed and memory'], memory: ['พักแท็บที่ไม่ได้ใช้', 'Put unused tabs to sleep'],
  memoryNote: ['แท็บที่พักจะคืน RAM และโหลดใหม่เมื่อคลิก แท็บที่กำลังเล่นเสียงหรือมีข้อความที่พิมพ์ค้างไว้จะไม่ถูกพัก', 'A sleeping tab gives its memory back and reloads when you click it. Tabs that play sound or hold text you typed stay awake.'],
  max: ['ประหยัด RAM ที่สุด (1 นาที)', 'Save the most (1 minute)'], balanced: ['สมดุล (5 นาที)', 'Balanced (5 minutes)'], off: ['ไม่พักแท็บ', 'Never'],
  browsing: ['การใช้งาน', 'Browsing'], engine: ['เครื่องมือค้นหา', 'Search engine'], homepage: ['หน้าแรก', 'Home page'], homepageNote: ['เว้นว่างเพื่อใช้หน้าเริ่มต้นของ IngUn', 'Leave empty for the IngUn start page'],
  restore: ['เปิดแท็บเดิมเมื่อเริ่มโปรแกรม', 'Reopen my tabs on start'], downloadDir: ['โฟลเดอร์ดาวน์โหลด', 'Download folder'], choose: ['เลือก…', 'Choose…'],
  privacy: ['ความเป็นส่วนตัว', 'Privacy'], block: ['บล็อกโฆษณาและตัวติดตาม', 'Block ads and trackers'], blockNote: ['ช่วยให้เว็บโหลดเร็วขึ้นและใช้ RAM น้อยลง ปิดเฉพาะบางเว็บได้ที่รูปโล่', 'Pages load faster and use less memory. Use the shield button to turn it off for one site.'],
  passwords: ['เสนอให้จำรหัสผ่าน', 'Offer to save passwords'],
  clearAll: ['ล้างข้อมูลการท่องเว็บ', 'Clear browsing data'], clearNote: ['ลบประวัติ รายการดาวน์โหลด คุกกี้ และแคช คุณจะออกจากระบบทุกเว็บ', 'Deletes history, the download list, cookies and cache. You will be signed out of all sites.'], clearNow: ['ล้างข้อมูล', 'Clear data'], sure: ['กดอีกครั้งเพื่อยืนยัน', 'Click again to confirm'], cleared: ['ล้างแล้ว', 'Cleared'],
  about: ['เกี่ยวกับ', 'About'], isDefault: ['ตั้งเป็นเบราว์เซอร์หลัก', 'Make this the default browser'], openSettings: ['เปิดการตั้งค่าของระบบ', 'Open system settings'], version: ['เวอร์ชัน', 'Version'],
};
let thai = navigator.language.startsWith('th');
const t = key => TEXT[key][thai ? 0 : 1];

let state = null;      // what the app last sent
let hints = [];        // rows under the address bar
let picked = -1;
let typed = '';
let shown = '';        // which page is drawn, so that it is not redrawn needlessly

function el(tag, props, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props || {})) {
    if (key.startsWith('on')) node.addEventListener(key.slice(2), value);
    else if (key in node && key !== 'list') node[key] = value;
    else node.setAttribute(key, value);
  }
  node.append(...children.filter(c => c != null && c !== false));
  return node;
}
function icon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  const use = document.createElementNS('http://www.w3.org/2000/svg', 'use');
  use.setAttribute('href', '#i-' + name);
  svg.append(use);
  return svg;
}
const setIcon = (node, name) => node.querySelector('use').setAttribute('href', '#i-' + name);
const PAGES = { 'ingun:settings': 'gear', 'ingun:history': 'clock', 'ingun:bookmarks': 'star', 'ingun:downloads': 'down' };
const pageName = url => url === 'ingun:home' ? t('newTab') : PAGES[url] ? t(url.slice(6)) : url;
const label = tab => tab.title || pageName(tab.url).replace(/^https?:\/\/(www\.)?/, '');

// ---- Layout: the app places the web page under the toolbar ----
let sent = '';
function layout() {
  const top = $('chrome').offsetHeight, shift = $('suggest').offsetHeight;
  const now = top + ',' + shift;
  if (now !== sent) { sent = now; post('layout', { top, shift }); }
}

// ---- Tabs ----
const nodes = new Map();
let drag = null;

function makeTab(id) {
  const parts = { fav: el('span', { className: 'fav' }), snd: el('button', { className: 'snd', tabIndex: -1 }, icon('sound')), name: el('span', { className: 'name' }), shut: el('button', { className: 'shut', tabIndex: -1 }, icon('x')) };
  const node = el('div', { className: 'tab', role: 'tab', tabIndex: 0 }, parts.fav, parts.name, parts.snd, parts.shut);
  parts.shut.addEventListener('click', e => { e.stopPropagation(); post('close', { id }); });
  parts.snd.addEventListener('click', e => { e.stopPropagation(); post('mute', { id }); });
  node.addEventListener('pointerdown', e => {
    if (e.button !== 0 || e.target.closest('button')) return;
    if (state.active !== id) post('select', { id });
    drag = { id, node, x: e.clientX, moved: false };
    node.setPointerCapture(e.pointerId);
  });
  node.addEventListener('pointermove', e => {
    if (!drag || drag.id !== id) return;
    const dx = e.clientX - drag.x;
    if (!drag.moved && Math.abs(dx) < 6) return;
    drag.moved = true;
    node.classList.add('drag');
    node.style.translate = dx + 'px';
  });
  const drop = () => {
    if (!drag || drag.id !== id) return;
    const { moved } = drag;
    drag = null;
    if (moved) {
      const middle = node.getBoundingClientRect().left + node.offsetWidth / 2;
      const to = [...$('tabs').children].filter(n => n !== node).filter(n => { const r = n.getBoundingClientRect(); return r.left + r.width / 2 < middle; }).length;
      post('move', { id, to });
    }
    node.classList.remove('drag');
    node.style.translate = '';
  };
  node.addEventListener('pointerup', drop);
  node.addEventListener('pointercancel', drop);
  node.addEventListener('auxclick', e => { if (e.button === 1) { e.preventDefault(); post('close', { id }); } });
  node.addEventListener('contextmenu', e => { e.preventDefault(); post('tabMenu', { id }); });
  node.addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' ') post('select', { id }); });
  return Object.assign(node, { parts });
}

function drawIcon(holder, tab) {
  const key = tab.loading ? 'loading' : tab.icon || PAGES[tab.url] || (tab.url === 'ingun:home' ? 'home' : 'globe');
  if (holder.dataset.key === key) return;
  holder.dataset.key = key;
  if (tab.loading) return holder.replaceChildren(el('span', { className: 'spin' }));
  if (tab.icon) return holder.replaceChildren(el('img', { src: tab.icon, alt: '', referrerPolicy: 'no-referrer', onerror: () => holder.replaceChildren(icon('globe')) }));
  if (tab.url === 'ingun:home') return holder.replaceChildren(el('img', { src: 'logo.png', alt: '' }));
  holder.replaceChildren(icon(key));
}

function drawTabs() {
  const strip = $('tabs'), alive = new Set();
  state.tabs.forEach((tab, i) => {
    alive.add(tab.id);
    let node = nodes.get(tab.id);
    if (!node) nodes.set(tab.id, node = makeTab(tab.id));
    if (strip.children[i] !== node) strip.insertBefore(node, strip.children[i] || null);
    const on = tab.id === state.active;
    node.classList.toggle('on', on);
    node.classList.toggle('pin', tab.pinned);
    node.classList.toggle('asleep', tab.asleep);
    node.setAttribute('aria-selected', on);
    node.title = label(tab) + (tab.asleep ? '\n' + t('asleep') : '');
    node.parts.name.textContent = label(tab);
    node.parts.shut.title = t('closeTab');
    node.parts.snd.hidden = !(tab.playing || tab.muted);
    node.parts.snd.title = t(tab.muted ? 'unmute' : 'mute');
    setIcon(node.parts.snd, tab.muted ? 'mute' : 'sound');
    drawIcon(node.parts.fav, tab);
  });
  for (const [id, node] of nodes) if (!alive.has(id)) { node.remove(); nodes.delete(id); }
}

// ---- Toolbar ----
function drawBar() {
  const web = !state.url.startsWith('ingun:'), tab = state.tabs.find(x => x.id === state.active);
  $('back').disabled = !state.back;
  $('fwd').disabled = !state.forward;
  $('reload').disabled = !web;
  setIcon($('reload'), tab.loading ? 'x' : 'reload');
  $('reload').title = $('reload').ariaLabel = t(tab.loading ? 'stop' : 'reload');
  const url = $('url');
  if (document.activeElement !== url || url.dataset.tab !== String(state.active)) {
    url.value = state.url === 'ingun:home' ? '' : pretty(state.url);
    if (url.dataset.tab !== String(state.active)) closeHints();
  }
  url.dataset.tab = state.active;
  url.placeholder = url.ariaLabel = t('address');
  const secure = state.url.startsWith('https:'), bad = state.url.startsWith('http:') && !/^http:\/\/(localhost|127\.|\[::1\])/.test(state.url);
  setIcon($('site'), secure ? 'lock' : bad ? 'warn' : web ? 'globe' : 'search');
  $('site').classList.toggle('bad', bad);
  $('site').title = secure ? t('secure') : bad ? t('insecure') : '';
  $('star').hidden = !web;
  $('star').classList.toggle('on', state.bookmarked);
  $('star').title = $('star').ariaLabel = t(state.bookmarked ? 'unbookmark' : 'bookmark');
  $('zoom').hidden = state.zoom === 1 || !web;
  $('zoom').textContent = Math.round(state.zoom * 100) + '%';
  $('shield').hidden = !state.settings.block || !/^https?:/.test(state.url);
  $('shield').className = state.blockHere ? 'on' : 'off';
  $('shield').title = $('shield').ariaLabel = t(state.blockHere ? 'shieldOn' : 'shieldOff');
  $('print').disabled = !web;
  $('downloads').classList.toggle('busy', state.downloads > 0);
  $('private').hidden = !state.private;
  const marks = $('marks');
  marks.hidden = !state.bookmarks.length;
  const key = JSON.stringify(state.bookmarks);
  if (marks.dataset.key !== key) {
    marks.dataset.key = key;
    marks.replaceChildren(...state.bookmarks.map(b => el('button', { className: 'mark', title: b.title + '\n' + b.url, onclick: e => openLink(e, b.url), onauxclick: e => openLink(e, b.url) }, icon('globe'), el('span', {}, b.title))));
  }
}
const pretty = url => { try { return decodeURI(url); } catch { return url; } };
function openLink(e, url) {
  if (e.button === 2) return;
  if (e.button === 1 || e.ctrlKey || e.metaKey) post('open', { url, background: true });
  else post('go', { text: url });
}

// ---- Address bar ----
function closeHints() {
  hints = []; picked = -1;
  $('suggest').hidden = true;
  $('url').setAttribute('aria-expanded', 'false');
  layout();
}
function drawHints(message) {
  if (message.text !== $('url').value || document.activeElement !== $('url')) return;
  hints = [{ kind: message.search ? 'search' : 'globe', url: message.text, title: message.text, first: true, search: message.search }, ...message.items];
  picked = -1;
  $('suggest').replaceChildren(...hints.map((h, i) => el('div', { className: 'hint', role: 'option', onpointerdown: e => { e.preventDefault(); openHint(i, e); } },
    icon({ bookmark: 'star', history: 'clock' }[h.kind] || h.kind),
    el('b', {}, h.title || h.url),
    el('i', {}, h.first ? t(h.search ? 'searchFor' : 'goTo') : pretty(h.url).replace(/^https?:\/\/(www\.)?/, '')))));
  $('suggest').hidden = false;
  $('url').setAttribute('aria-expanded', 'true');
  layout();
}
function openHint(i, e) {
  const url = hints[i].url;
  if (e.button === 1 || e.ctrlKey || e.metaKey) post('open', { url, background: true });
  else { $('url').blur(); closeHints(); post('go', { text: url }); }
}
$('url').addEventListener('input', () => {
  typed = $('url').value;
  if (typed.trim()) post('suggest', { text: typed }); else closeHints();
});
$('url').addEventListener('focus', () => setTimeout(() => $('url').select()));
$('url').addEventListener('blur', () => { closeHints(); if (state) drawBar(); });
$('url').addEventListener('keydown', e => {
  if (e.isComposing) return;
  if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && hints.length) {
    e.preventDefault();
    picked = e.key === 'ArrowDown' ? (picked + 1) % hints.length : (picked <= 0 ? hints.length : picked) - 1;
    [...$('suggest').children].forEach((n, i) => n.classList.toggle('on', i === picked));
    $('url').value = picked > 0 ? pretty(hints[picked].url) : typed;
  } else if (e.key === 'Escape') {
    if (hints.length) closeHints();
    $('url').value = state.url === 'ingun:home' ? '' : pretty(state.url);
    $('url').select();
  }
});
$('field').addEventListener('submit', e => {
  e.preventDefault();
  const text = picked > 0 ? hints[picked].url : $('url').value;
  if (!text.trim()) return;
  $('url').blur();
  closeHints();
  post('go', { text });
});

// ---- Find in page ----
function find(back, fresh) {
  const text = $('findtext').value;
  if (text) post('search', { text, back, fresh });
}
function closeFind() {
  $('findbar').hidden = true;
  layout();
  post('focusPage');
}
$('findtext').addEventListener('input', () => find(false, true));
$('findtext').addEventListener('keydown', e => {
  if (e.key === 'Escape') closeFind();
  if (e.key === 'Enter' && e.shiftKey) { e.preventDefault(); find(true); }
});
$('findbar').addEventListener('submit', e => { e.preventDefault(); find(false); });
$('findprev').addEventListener('click', () => find(true));
$('findclose').addEventListener('click', closeFind);
function openFind() {
  $('findbar').hidden = false;
  layout();
  $('findtext').focus();
  $('findtext').select();
}

document.querySelectorAll('[data-c]').forEach(b => b.addEventListener('click', () => post(b.dataset.c)));
$('reload').addEventListener('click', e => post(state.tabs.find(x => x.id === state.active).loading ? 'stop' : e.shiftKey ? 'hardReload' : 'reload'));
$('downloads').addEventListener('click', () => post('open', { url: 'ingun:downloads' }));

// ---- Built-in pages ----
const section = (...children) => $('page').replaceChildren(el('section', {}, ...children));
const load = (page, text) => post('data', { page, text });

function drawPage() {
  const key = [state.active, state.url, state.problem, thai, state.private].join('|');
  if (key === shown) return;
  shown = key;
  if (state.problem) {
    section(el('div', { className: 'start' }, el('h1', {}, t(state.problem)), el('p', { className: 'note' }, pretty(state.url)), el('p', { className: 'note' }, t(state.problem + 'Note')), el('p', { style: 'margin-top:22px' }, el('button', { className: 'btn go', onclick: () => post('reload') }, t('retry')))));
    return;
  }
  if (!state.url.startsWith('ingun:')) return $('page').replaceChildren();
  const page = state.url.slice(6);
  if (!['home', 'history', 'bookmarks', 'downloads', 'settings'].includes(page)) return section(el('p', { className: 'none' }, t('unknown')));
  $('page').replaceChildren();
  $('page').scrollTop = 0;
  if (page === 'home') drawHome([]);
  load(page);
}

function drawHome(sites) {
  const input = el('input', { placeholder: t('address'), ariaLabel: t('address'), spellcheck: false, autocomplete: 'off' });
  const old = $('page').querySelector('.start input');
  if (old) input.value = old.value;
  const focused = old && document.activeElement === old;
  const node = el('section', { className: 'start' },
    el('img', { className: 'logo', src: 'logo.png', alt: '' }),
    el('h1', {}, state.private ? t('privateTitle') : 'IngUn Browser'),
    el('form', { onsubmit: e => { e.preventDefault(); if (input.value.trim()) post('go', { text: input.value }); } }, icon('search'), input),
    state.private ? el('p', { className: 'note', style: 'margin-top:26px' }, t('privateNote'))
      : el('div', { className: 'sites' }, ...sites.map(s => el('button', { title: s.url, onclick: e => openLink(e, s.url), onauxclick: e => openLink(e, s.url) }, el('span', { className: 'tile' }, s.title[0]), el('span', {}, s.title)))));
  $('page').replaceChildren(node);
  if (focused) input.focus();
}

const clock = s => new Date(s * 1000).toLocaleTimeString(thai ? 'th' : 'en', { hour: '2-digit', minute: '2-digit' });
function day(s) {
  const start = d => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const days = Math.round((start(new Date()) - start(new Date(s * 1000))) / 864e5);
  return days === 0 ? t('today') : days === 1 ? t('yesterday') : new Date(s * 1000).toLocaleDateString(thai ? 'th' : 'en', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
}
const act = (name, text, run) => el('button', { className: 'act', title: text, ariaLabel: text, onclick: run }, icon(name));
const link = (title, sub, url) => el('button', { className: 'open', title: url, onclick: e => openLink(e, url), onauxclick: e => openLink(e, url) }, el('b', {}, title || url), el('i', {}, sub));

function drawHistory(items) {
  let search = $('page').querySelector('.head input');
  if (!search) {
    search = el('input', { placeholder: t('searchHistory'), ariaLabel: t('searchHistory'), oninput: () => load('history', search.value) });
    section(el('div', { className: 'head' }, el('h1', {}, t('history')), search, confirmButton(t('clearHistory'), () => post('clear', { history: true }))), el('div', { id: 'list' }));
  }
  let last = '';
  const rows = [];
  for (const v of items) {
    const d = day(v.last);
    if (d !== last) rows.push(el('div', { className: 'day' }, last = d));
    rows.push(el('div', { className: 'row' }, el('time', {}, clock(v.last)), link(v.title, pretty(v.url).replace(/^https?:\/\/(www\.)?/, ''), v.url), act('x', t('remove'), () => { post('historyRemove', { url: v.url }); })));
  }
  $('list').replaceChildren(...(rows.length ? rows : [el('p', { className: 'none' }, t('noHistory'))]));
}

function drawBookmarks(items) {
  const file = el('input', { type: 'file', accept: '.html,.htm', hidden: true, onchange: async () => {
    const text = await file.files[0]?.text();
    if (!text) return;
    const found = [...new DOMParser().parseFromString(text, 'text/html').querySelectorAll('a[href]')].map(a => ({ url: a.href, title: a.textContent.trim() }));
    post('bookmarkImport', { items: found });
  } });
  section(el('div', { className: 'head' }, el('h1', {}, t('bookmarks')), file, el('button', { className: 'btn', onclick: () => file.click() }, t('import')), el('button', { className: 'btn', disabled: !items.length, onclick: () => post('bookmarkExport') }, t('export'))),
    ...(items.length ? items.map(b => {
      const row = el('div', { className: 'row' }, icon('globe'), link(b.title, pretty(b.url).replace(/^https?:\/\/(www\.)?/, ''), b.url),
        act('edit', t('rename'), () => {
          const save = () => post('bookmarkEdit', { url: b.url, title: input.value.trim() || b.title });
          const input = el('input', { value: b.title, onkeydown: e => { if (e.key === 'Enter') input.blur(); }, onblur: save });
          row.replaceChildren(input);
          input.select();
        }),
        act('x', t('remove'), () => post('bookmarkRemove', { url: b.url })));
      return row;
    }) : [el('p', { className: 'none' }, t('noBookmarks'))]));
}

function drawDownloads(items) {
  section(el('div', { className: 'head' }, el('h1', {}, t('downloads'))),
    ...(items.length ? items.map(d => el('div', { className: 'row' }, d.state === 'active' ? el('span', { className: 'spin' }) : icon('down'),
      el('button', { className: 'open', title: d.url, disabled: d.state !== 'done' || !d.exists, onclick: () => post('downloadOpen', { id: d.id }) }, el('b', {}, d.name), el('i', {}, d.state === 'done' && !d.exists ? t('missing') : t(d.state))),
      el('time', {}, clock(d.time)),
      d.exists && act('folder', t('show'), () => post('downloadShow', { id: d.id })),
      d.state !== 'active' && act('x', t('remove'), () => post('downloadRemove', { id: d.id }))))
      : [el('p', { className: 'none' }, t('noDownloads'))]));
}

function confirmButton(text, run) {
  let armed = false;
  const button = el('button', { className: 'btn', onclick: () => {
    if (!armed) { armed = true; button.textContent = t('sure'); button.classList.add('go'); return; }
    armed = false;
    button.classList.remove('go');
    button.textContent = t('cleared');
    run();
  }, onblur: () => { if (armed) { armed = false; button.classList.remove('go'); button.textContent = text; } } }, text);
  return button;
}

function drawSettings({ values, engines, downloadDir, version, engine, system }) {
  const top = $('page').scrollTop;
  const set = (key, value) => post('set', { key, value });
  const row = (title, note, control) => el('label', { className: 'set' }, el('div', {}, title, note ? el('small', {}, note) : null), control);
  const choice = (key, options) => el('select', { onchange: e => set(key, e.target.value) }, ...options.map(([value, text]) => el('option', { value, selected: values[key] === value }, text)));
  const toggle = key => el('input', { type: 'checkbox', checked: values[key], onchange: e => set(key, e.target.checked) });
  const field = (key, placeholder) => el('input', { value: values[key], placeholder, spellcheck: false, onchange: e => set(key, e.target.value.trim()) });
  section(el('h1', {}, t('settings')),
    el('h2', {}, t('look')),
    row(t('theme'), '', choice('theme', [['system', t('system')], ['light', t('light')], ['dark', t('dark')]])),
    row(t('lang'), '', choice('lang', [['auto', t('system')], ['th', 'ไทย'], ['en', 'English']])),
    row(t('bar'), '', toggle('bookmark_bar')),
    el('h2', {}, t('speed')),
    row(t('memory'), t('memoryNote'), choice('memory', [['max', t('max')], ['balanced', t('balanced')], ['off', t('off')]])),
    el('h2', {}, t('browsing')),
    row(t('engine'), '', choice('engine', engines)),
    row(t('homepage'), t('homepageNote'), field('homepage', 'example.com')),
    row(t('restore'), '', toggle('restore')),
    row(t('downloadDir'), downloadDir, el('button', { className: 'btn', onclick: () => post('pickFolder') }, t('choose'))),
    el('h2', {}, t('privacy')),
    row(t('block'), t('blockNote'), toggle('block')),
    system === 'windows' ? row(t('passwords'), '', toggle('save_passwords')) : null,
    row(t('clearAll'), t('clearNote'), confirmButton(t('clearNow'), () => post('clear', { history: true, downloads: true, site: true }))),
    el('h2', {}, t('about')),
    row(t('isDefault'), '', el('button', { className: 'btn', onclick: () => post('defaultBrowser') }, t('openSettings'))),
    row('IngUn Browser', `${t('version')} ${version} · ${{ windows: 'WebView2', macos: 'WebKit' }[system] || 'WebKitGTK'} ${engine}`, null));
  $('page').scrollTop = top;
}

const DRAW = { home: drawHome, history: drawHistory, bookmarks: drawBookmarks, downloads: drawDownloads, settings: drawSettings };

// ---- Messages from the app ----
function receive(message) {
  switch (message.type) {
    case 'state': {
      state = message;
      if (thai !== state.settings.thai || !document.documentElement.lang) translate(state.settings.thai);
      document.documentElement.classList.toggle('private', state.private);
      applyTheme();
      drawTabs(); drawBar(); drawPage(); layout();
      break;
    }
    case 'data':
      if (state && state.url === 'ingun:' + message.page) DRAW[message.page](message.items);
      break;
    case 'suggest': drawHints(message); break;
    case 'focusUrl': $('url').focus(); $('url').select(); break;
    case 'find': openFind(); break;
    case 'edit': edit(message.do, message.text); break;
    case 'findNext': $('findbar').hidden ? openFind() : find(false); break;
    case 'findPrev': $('findbar').hidden ? openFind() : find(true); break;
  }
}
function translate(toThai) {
  thai = toThai;
  document.documentElement.lang = thai ? 'th' : 'en';
  document.querySelectorAll('[data-i]').forEach(n => { n.title = n.ariaLabel = t(n.dataset.i); });
  document.querySelectorAll('[data-t]').forEach(n => { n.textContent = t(n.dataset.t); });
  document.querySelectorAll('[data-p]').forEach(n => { n.placeholder = n.ariaLabel = t(n.dataset.p); });
}
const prefersDark = matchMedia('(prefers-color-scheme: dark)');
function applyTheme() {
  const theme = state ? state.settings.theme : 'system';
  document.documentElement.classList.toggle('dark', theme === 'dark' || (theme === 'system' && prefersDark.matches));
}
prefersDark.addEventListener('change', applyTheme);
// ---- Right-click menu of text fields. The app shows it, because it can read the clipboard. ----
let edited = null;
addEventListener('contextmenu', e => {
  e.preventDefault();
  const field = e.target.closest('input:not([type=checkbox]),textarea');
  if (!field) return;
  edited = field;
  field.focus();
  // Focusing the address selects all of it a moment later.
  setTimeout(() => post('editMenu', { selected: field.selectionStart !== field.selectionEnd && field.type !== 'password', empty: !field.value, address: field === $('url') || !!field.closest('.start') }), 10);
});
function edit(what, text) {
  if (!edited || !edited.isConnected) return;
  edited.focus();
  const chosen = edited.value.slice(edited.selectionStart, edited.selectionEnd);
  switch (what) {
    case 'cut': case 'copy': if (chosen) post('copy', { text: chosen }); if (what === 'cut') document.execCommand('delete'); break;
    case 'delete': document.execCommand('delete'); break;
    case 'undo': document.execCommand('undo'); break;
    case 'selectAll': edited.select(); break;
    case 'paste': document.execCommand('insertText', false, text.replace(/\s*[\r\n]+\s*/g, ' ')); break;
    case 'pasteGo': if (text.trim()) { edited.blur(); closeHints(); post('go', { text: text.trim().replace(/\s*[\r\n]+\s*/g, ' ') }); } break;
  }
}
addEventListener('dragover', e => e.preventDefault());
addEventListener('drop', e => {
  e.preventDefault();
  const url = e.dataTransfer.getData('text/uri-list').split('\n').find(l => /^https?:/.test(l));
  if (url) post('open', { url: url.trim() });
});
applyTheme();
post('ready', { lang: navigator.language });
