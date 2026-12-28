'use strict';
// Downloads: the ring on the button, the menu under it and the page with the whole list.

let shelf = null;           // the tab the menu was opened in
let placed = '';
let leaving = 0;            // closes a menu that opened by itself
let files = [];             // what the page lists
let marks = new Map();      // the last measurement of each running download, for its speed

// ---- Text ----
function size(bytes) {
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  while (bytes >= 1000 && i < units.length - 1) { bytes /= 1024; i++; }
  return (i && bytes < 10 ? bytes.toFixed(1) : Math.round(bytes)) + ' ' + units[i];
}
function wait(seconds) {
  if (seconds < 60) return `${Math.max(1, Math.round(seconds))} ${t('seconds')}`;
  return seconds < 5400 ? `${Math.round(seconds / 60)} ${t('minutes')}` : `${(seconds / 3600).toFixed(1)} ${t('hours')}`;
}
const site = url => { try { return new URL(url).host.replace(/^www\./, ''); } catch { return ''; } };
const TONES = [
  ['#d92d20', 'pdf'], ['#d6249f', 'png jpg jpeg gif webp svg heic avif bmp'], ['#7a14ff', 'mp4 mov mkv webm avi m4v'], ['#e06a00', 'mp3 wav flac m4a ogg aac'],
  ['#a87400', 'zip rar 7z gz tar xz'], ['#1f6feb', 'doc docx txt rtf odt md'], ['#1a8f4c', 'xls xlsx csv ods'], ['#c2410c', 'ppt pptx odp'], ['#0e8a8a', 'exe msi dmg pkg apk iso'],
];

// ---- One file ----
// What other IngUn apps can do with a file, and the sign for it.
const GIVES = { scan: 'shield', play: 'play', extract: 'unpack', compress: 'pack' };
function drawKind(name) {
  const type = /\.([a-z0-9]{1,8})$/i.exec(name)?.[1].toLowerCase() || '';
  const tone = TONES.find(([, types]) => types.split(' ').includes(type))?.[0] || '#6a5d84';
  return el('span', { className: 'kind', style: `--tone:${tone}` }, type && type.length < 5 ? type : icon('down'));
}
function drawFile(d, short) {
  const gone = d.state === 'done' && !d.exists;
  // What IngUn Antivirus found, such as "taken Trojan.Name".
  const [verdict, ...found] = (d.verdict || '').split(' ');
  const word = verdict && (!gone || verdict === 'taken') && t(verdict) + (found.length ? `: ${found.join(' ')}` : '');
  const facts = gone && word ? [] : gone ? [t('missing')] : d.state === 'done' ? [size(d.size)] : [t(d.state)];
  const text = [...facts, site(d.url), clock(d.time)].filter(Boolean).join(' · ');
  const active = d.state === 'active';
  const node = el('div', { className: `file ${gone ? 'gone' : d.state}` }, drawKind(d.name),
    el('button', { className: 'about', title: `${d.name}\n${d.url}`, disabled: d.state !== 'done' || gone || ['checking', 'threat'].includes(verdict), onclick: () => { post('downloadOpen', { id: d.id }); closeShelf(); } },
      el('b', {}, d.name), word && el('em', { className: verdict }, word), d.state === 'held' && el('em', { className: 'suspicious long' }, t('heldNote')), active && el('span', { className: 'meter unknown' }), el('i', {}, text)),
    d.hand && act('hand', t('hand'), () => post('downloadHand', { id: d.id })),
    ['active', 'asking'].includes(d.state) && act('x', t('stopDownload'), () => post('downloadStop', { id: d.id })),
    d.state === 'held' && el('button', { className: 'choice', onclick: () => post('downloadKeep', { id: d.id }) }, t('keepFile')),
    d.state === 'held' && el('button', { className: 'choice', onclick: () => post('downloadStop', { id: d.id }) }, t('dropFile')),
    ['failed', 'stopped'].includes(d.state) && /^https?:/.test(d.url) && act('reload', t('retry'), () => { post('downloadRemove', { id: d.id }); post('open', { url: d.url, background: true }); }),
    ...(gone ? [] : d.tasks).filter(what => !short || what !== 'compress').map(what => act(GIVES[what], t(what), () => { post('downloadGive', { id: d.id, do: what }); closeShelf(); })),
    d.state === 'done' && !gone && act('folder', t('show'), () => { post('downloadShow', { id: d.id }); closeShelf(); }),
    !active && !['held', 'asking'].includes(d.state) && act('x', t('unlist'), () => post('downloadRemove', { id: d.id })));
  if (active) { node.dataset.file = d.id; node.classList.toggle('short', short); drawAmount(node, d.got, d.all); }
  return node;
}
function drawAmount(node, got, all) {
  const line = node.querySelector('.meter'), speed = marks.get(+node.dataset.file)?.speed || 0;
  line.classList.toggle('unknown', !all);
  line.style.setProperty('--p', all ? Math.min(1, got / all) : 0);
  node.querySelector('i').textContent = [
    all ? `${Math.floor(Math.min(1, got / all) * 100)}%` : '',
    all ? `${size(got)} ${t('ofAll')} ${size(all)}` : got ? size(got) : t('active'),
    speed && !node.classList.contains('short') ? `${size(speed)}/s` : '',
    speed && all > got ? `${t('left')} ${wait((all - got) / speed)}` : '',
  ].filter(Boolean).join(' · ');
}

// ---- Progress ----
let total = null;           // the share of all running downloads that is done, or null while unknown
function drawProgress(items) {
  const now = performance.now(), next = new Map();
  for (const [id, got, all] of items) {
    const old = marks.get(id);
    let speed = old?.speed || 0;
    if (old && now > old.at) {
      const latest = Math.max(0, got - old.got) / (now - old.at) * 1000;
      speed = speed ? speed * .8 + latest * .2 : latest;
    }
    next.set(id, { got, at: now, speed });
    document.querySelectorAll(`[data-file="${id}"]`).forEach(node => drawAmount(node, got, all));
  }
  marks = next;
  const sum = i => items.reduce((n, item) => n + item[i], 0);
  total = items.length && items.every(i => i[2] > 0) ? Math.min(1, sum(1) / sum(2)) : null;
  drawRing();
}
function drawRing() {
  const button = $('downloads'), ring = button.querySelector('.ring'), busy = state.downloads > 0;
  if (!busy) total = null;
  button.classList.toggle('busy', busy);
  button.classList.toggle('news', !busy && !!state.news);
  button.classList.toggle('failed', state.news === 'failed');
  ring.hidden = !busy;
  ring.classList.toggle('unknown', total === null);
  if (total === null) ring.style.removeProperty('--turn'); else ring.style.setProperty('--turn', total);
  button.title = button.ariaLabel = t('downloads') + (busy && total !== null ? ` ${Math.floor(total * 100)}%` : '');
}

// ---- The menu under the button ----
const covered = () => state.url.startsWith('ingun:') || state.pdf || state.print || !!state.problem;
function openShelf() {
  closeHints(); closeUpdate();
  shelf = state.active;
  $('downloads').classList.add('open');
  $('downloads').setAttribute('aria-expanded', 'true');
  post('shelf', { open: true, fill: true });
}
// Shows for a moment where a new download went.
function showStarted() {
  if (shelf || update || hints.length || state.url === 'ingun:downloads') return;
  openShelf();
  leaving = setTimeout(closeShelf, 6000);
}
$('shelf').addEventListener('pointerenter', () => { clearTimeout(leaving); leaving = 0; });
function drawShelf(items) {
  if (!shelf) return;
  const box = $('shelf');
  box.className = state.overlay || covered() ? '' : 'flow';
  box.style.top = $('chrome').offsetHeight + 4 + 'px';
  box.replaceChildren(el('h2', {}, t('recentDownloads')),
    items.length ? el('div', { className: 'files' }, ...items.map(d => drawFile(d, true))) : el('p', { className: 'none' }, t('noDownloads')),
    el('button', { onclick: () => { closeShelf(); post('open', { url: 'ingun:downloads' }); } }, t('allDownloads')));
  box.hidden = false;
  layout();
  if (box.className || covered()) return;
  // Asks the app to let the page make room for the menu.
  document.body.classList.add('over');
  const r = box.getBoundingClientRect(), place = [r.x, r.y, r.width, r.height];
  if (placed !== String(place)) { placed = String(place); post('shelf', { open: true, place, auto: !!leaving }); }
}
function closeShelf() {
  if (!shelf) return;
  clearTimeout(leaving);
  shelf = null; placed = ''; leaving = 0;
  $('shelf').hidden = true;
  $('shelf').className = '';
  document.body.classList.remove('over');
  $('downloads').classList.remove('open');
  $('downloads').setAttribute('aria-expanded', 'false');
  post('shelf', { open: false });
  layout();
}
$('downloads').addEventListener('click', () => shelf ? closeShelf() : openShelf());
document.addEventListener('pointerdown', e => { if (shelf && !e.target.closest('#shelf, #downloads')) closeShelf(); });
document.addEventListener('keydown', e => { if (shelf && e.key === 'Escape') { closeShelf(); if (!covered()) post('focusPage'); } });
addEventListener('blur', closeShelf);
addEventListener('resize', closeShelf);

// ---- The page ----
function drawDownloads(items) {
  files = items;
  if (state.news) post('shelf', { open: !!shelf });
  if (!$('page').querySelector('.found')) {
    const search = el('input', { placeholder: t('findDownload'), ariaLabel: t('findDownload'), spellcheck: false, oninput: listDownloads });
    const clear = confirmButton(t('clearList'), () => post('clear', { downloads: true }));
    clear.title = t('clearListNote');
    section(el('div', { className: 'head' }, el('h1', {}, t('downloads')), search, clear), el('div', { className: 'found' }));
  }
  listDownloads();
}
function listDownloads() {
  const words = $('page').querySelector('.head input').value.toLowerCase().split(/\s+/);
  const found = files.filter(d => words.every(w => (d.name + ' ' + d.url).toLowerCase().includes(w)));
  $('page').querySelector('.head').querySelectorAll('input, .btn').forEach(n => { n.hidden = !files.length; });
  const groups = new Map();
  for (const d of found) groups.set(day(d.time), [...(groups.get(day(d.time)) || []), d]);
  $('page').querySelector('.found').replaceChildren(...[...groups].flatMap(([when, list]) => [el('h2', { className: 'when' }, when), el('div', { className: 'group' }, ...list.map(d => drawFile(d, false)))]),
    ...(found.length ? [] : [files.length ? el('p', { className: 'none' }, t('notFound')) : el('div', { className: 'empty' }, el('span', {}, icon('down')), el('b', {}, t('noDownloads')), t('noDownloadsNote'))]));
}
