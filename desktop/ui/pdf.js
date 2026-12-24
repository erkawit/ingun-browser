'use strict';
// ---- PDF viewer: pictures of the pages near the screen, with invisible text on top to select ----
let pdf = null;
const askPdf = (what, more) => post('pdf', { do: what, ...more });

function drawPdf() {
  leavePdf();
  $('page').replaceChildren(el('p', { className: 'none' }, el('span', { className: 'spin', style: 'display:inline-block' })));
  askPdf('open', { password: '' });
}
function leavePdf() {
  pdf?.watcher?.disconnect();
  pdf = null;
  $('page').classList.remove('pdf');
}

function pdfOpened(info) {
  if (info.error === 'password') {
    const node = makeForm([['password', t('password'), '', hidden]], t('open'), v => { askPdf('open', { password: v.password }); });
    section(el('h1', {}, t('pdfLocked')), node);
    if (info.again) note(t('pdfWrong'), true);
    return node.inputs.password.focus();
  }
  if (!info.pages?.length) return section(el('div', { className: 'start' }, el('h1', {}, t('pdfBroken')), el('p', { className: 'note' }, pretty(state.url))));
  const widest = Math.max(...info.pages.map(p => p[0])) * 96 / 72;
  const root = $('page');
  root.classList.add('pdf');
  pdf = { tab: state.active, sizes: info.pages, zoom: Math.min((root.clientWidth - 48) / widest, 1.5), found: [], at: -1, widest };
  const number = el('input', { value: 1, ariaLabel: t('pdfPage'), onchange: () => showPdfPage(Math.min(Math.max(+number.value || 1, 1), pdf.sizes.length) - 1) });
  pdf.number = number;
  pdf.scale = el('span', {});
  const button = (name, text, run) => el('button', { type: 'button', title: text, ariaLabel: text, onclick: run }, icon(name));
  const bar = el('div', { className: 'pdfbar' }, number, el('span', {}, '/ ' + info.pages.length), button('minus', t('zoomOut'), () => zoomPdf(-1)), pdf.scale, button('plus', t('zoomIn'), () => zoomPdf(1)),
    button('width', t('pdfFit'), () => zoomPdf(0)), button('search', t('findPlaceholder'), openFind), button('print', t('print'), () => post('print')), button('down', t('pdfSave'), () => askPdf('save')));
  pdf.nodes = info.pages.map((_, i) => el('div', { className: 'leaf', id: 'leaf' + i }));
  const box = el('div', { className: 'leaves' }, ...pdf.nodes);
  root.replaceChildren(bar, box);
  root.tabIndex = -1;
  root.focus();
  pdf.watcher = new IntersectionObserver(seen => {
    for (const { target, isIntersecting } of seen) {
      const i = pdf.nodes.indexOf(target);
      if (isIntersecting) fillLeaf(i); else target.replaceChildren();
    }
  }, { root, rootMargin: '70% 0px' });
  sizePdf();
  pdf.nodes.forEach(n => pdf.watcher.observe(n));
}

function sizePdf() {
  pdf.nodes.forEach((n, i) => {
    const [w, h] = pdf.sizes[i];
    n.style.width = w * 96 / 72 * pdf.zoom + 'px';
    n.style.height = h * 96 / 72 * pdf.zoom + 'px';
  });
  pdf.scale.textContent = Math.round(pdf.zoom * 100) + '%';
}
function zoomPdf(step) {
  if (!pdf) return;
  const root = $('page'), i = currentLeaf(), before = pdf.nodes[i].getBoundingClientRect();
  const part = (root.getBoundingClientRect().top - before.top) / before.height;
  const old = pdf.zoom;
  pdf.zoom = step === 0 ? (root.clientWidth - 48) / pdf.widest : Math.min(Math.max(old * (step > 0 ? 1.2 : 1 / 1.2), 0.2), 5);
  sizePdf();
  const after = pdf.nodes[i].getBoundingClientRect();
  root.scrollTop += after.top + part * after.height - root.getBoundingClientRect().top;
  clearTimeout(pdf.timer);
  pdf.timer = setTimeout(() => pdf && pdf.nodes.forEach((n, i) => { if (n.firstChild) fillLeaf(i); }), 200);
}
function currentLeaf() {
  const top = $('page').getBoundingClientRect().top + $('page').clientHeight / 3;
  const i = pdf.nodes.findIndex(n => n.getBoundingClientRect().bottom > top);
  return i < 0 ? pdf.nodes.length - 1 : i;
}
function showPdfPage(i, part = 0) {
  const root = $('page'), leaf = pdf.nodes[i].getBoundingClientRect();
  root.scrollTop += leaf.top - root.getBoundingClientRect().top - 52 + part * leaf.height;
}
$('page').addEventListener('scroll', () => { if (pdf && document.activeElement !== pdf.number) pdf.number.value = currentLeaf() + 1; }, { passive: true });

function fillLeaf(i) {
  const leaf = pdf.nodes[i];
  const width = Math.min(Math.round(leaf.clientWidth * devicePixelRatio), 6000);
  if (leaf.dataset.width === String(width) && leaf.firstChild) return;
  leaf.dataset.width = width;
  const image = el('img', { alt: '', draggable: false, onload: () => {
    // The old picture stays until the sharper one is there.
    leaf.querySelectorAll('img').forEach(n => { if (n !== image) n.remove(); });
    if (pdf && !leaf.querySelector('.words')) askPdf('text', { page: i });
  }, src: `pdf/${pdf.tab}/${i}?w=${width}` });
  leaf.prepend(image);
  leaf.querySelector('.words')?.remove();
}
const place = (node, [x, y, w, h]) => { Object.assign(node.style, { left: x * 100 + '%', top: y * 100 + '%', width: w * 100 + '%', height: h * 100 + '%' }); return node; };
function pdfText(page, { lines = [], links = [] }) {
  const leaf = pdf?.nodes[page];
  if (!leaf?.firstChild || leaf.querySelector('.words')) return;
  const words = el('div', { className: 'words' }), height = leaf.clientHeight, width = leaf.clientWidth;
  for (const [area, text] of lines) {
    const span = place(el('span', {}, text), area);
    span.style.fontSize = Math.max(area[3] * height * 0.85, 1) + 'px';
    span.want = area[2] * width;
    words.append(span, '\n');
  }
  leaf.append(words);
  // Measure all first and write afterwards, so the page is laid out only once.
  const spans = [...words.children], natural = spans.map(s => s.scrollWidth);
  spans.forEach((s, n) => { s.style.width = 'auto'; if (natural[n]) s.style.transform = `scaleX(${s.want / Math.max(s.offsetWidth, 1)})`; });
  for (const [area, target] of links) {
    if (typeof target === 'number' ? target < 0 : !/^(https?|mailto):/i.test(target)) continue;
    words.append(place(el('a', { title: typeof target === 'string' ? target : '', onclick: () => typeof target === 'number' ? showPdfPage(target) : post('open', { url: target }) }), area));
  }
  markFound(page);
}

function findPdf(back, fresh) {
  const text = $('findtext').value;
  if (!text) return;
  if (fresh || pdf.query !== text) {
    clearTimeout(pdf.wait);
    pdf.wait = setTimeout(() => { if (pdf) { pdf.query = text; askPdf('find', { text }); } }, 250);
  } else if (pdf.found.length) {
    pdf.at = (pdf.at + (back ? -1 : 1) + pdf.found.length) % pdf.found.length;
    showFound();
  }
}
function pdfFound({ found = [] }) {
  if (!pdf) return;
  pdf.found = found;
  const here = currentLeaf();
  pdf.at = found.length ? Math.max(found.findIndex(f => f[0] >= here), 0) : -1;
  showFound();
}
function showFound() {
  $('findcount').textContent = pdf.found.length ? `${pdf.at + 1}/${pdf.found.length}` : t('pdfNone');
  pdf.nodes.forEach((n, i) => { if (n.firstChild) markFound(i); });
  const now = pdf.found[pdf.at];
  if (now) showPdfPage(now[0], (now[1][0]?.[1] ?? 0) - 0.05);
}
function markFound(page) {
  const leaf = pdf.nodes[page];
  leaf.querySelectorAll('mark').forEach(m => m.remove());
  pdf.found.forEach(([p, areas], i) => { if (p === page) for (const area of areas) leaf.append(place(el('mark', { className: i === pdf.at ? 'now' : '' }), area)); });
}

applyTheme();
post('ready', { lang: navigator.language });
