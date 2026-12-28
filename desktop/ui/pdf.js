'use strict';
// ---- PDF viewer: pictures of the pages near the screen, with invisible text on top to select ----
let pdf = null;
const askPdf = (what, more) => post('pdf', { do: what, ...more });

Object.assign(TEXT, {
  thumbs: ['แสดงหรือซ่อนภาพย่อของหน้า', 'Show or hide the page thumbnails'], pdfAdd: ['แทรกหน้าจากไฟล์ PDF อื่น', 'Insert pages from another PDF'], pdfDelete: ['ลบหน้าที่เลือก', 'Delete the selected pages'], pdfTake: ['แยกหน้าที่เลือกเป็นไฟล์ใหม่', 'Save the selected pages as a new file'],
  pdfHint: ['ลากไฟล์ PDF มาวางระหว่างหน้าเพื่อรวมไฟล์ ลากหน้าเพื่อสลับลำดับ', 'Drop a PDF between pages to merge it. Drag pages to reorder them'], pdfPicked: ['เลือกอยู่', 'Selected'], pdfAll: ['ห้ามลบทุกหน้า ต้องเหลืออย่างน้อย 1 หน้า', 'At least one page has to stay'],
  pdfExport: ['บันทึกเป็นไฟล์ใหม่', 'Save as a new file'], pdfEdited: ['แก้ไขแล้ว ยังไม่บันทึก', 'Edited, not saved'], undo: ['เลิกทำ', 'Undo'], pdfNot: ['ไฟล์นี้ไม่ใช่ PDF หรือไฟล์เสียหาย', 'Not a PDF, or the file is damaged'], pdfFailed: ['บันทึกไฟล์ไม่สำเร็จ', 'The file could not be saved'], pdfKey: ['ใส่รหัสผ่านของ', 'Enter the password of'], add: ['เพิ่ม', 'Add'],
  unsaved: ['บันทึกการแก้ไขหรือไม่', 'Save your changes?'], unsavedNote: ['คุณแก้ไขหน้าของไฟล์นี้แล้วแต่ยังไม่ได้บันทึก ถ้าไม่บันทึก การแก้ไขจะหายไป ไฟล์เดิมยังอยู่เหมือนเดิม', 'You changed the pages of this file. Without saving, the changes are lost. The original file stays as it is.'], dontSave: ['ไม่บันทึก', "Don't save"],
});

function drawPdf() {
  leavePdf();
  $('page').replaceChildren(el('p', { className: 'none' }, el('span', { className: 'spin', style: 'display:inline-block' })));
  askPdf('open', { password: '' });
}
function leavePdf() {
  pdf?.watcher?.disconnect();
  pdf?.side?.watcher.disconnect();
  pdf = null;
  $('page').classList.remove('pdf');
}

const keyOf = ([doc, page]) => doc + '/' + page;
// The engine keeps pictures by their address, so a file that is shown again needs new ones.
const pictureOf = (key, width) => `pdf/${key}?w=${Math.round(width)}&t=${state.pdf}`;
const tool = (name, text, run) => el('button', { type: 'button', title: text, ariaLabel: text, onclick: run }, icon(name));
function pdfOpened(info) {
  if (info.error === 'password') {
    const node = makeForm([['password', t('password'), '', hidden]], t('open'), v => { askPdf('open', { password: v.password }); });
    section(el('h1', {}, t('pdfLocked')), node);
    if (info.again) note(t('pdfWrong'), true);
    return node.inputs.password.focus();
  }
  if (!info.pages?.length) return section(el('div', { className: 'start' }, el('h1', {}, t('pdfBroken')), el('p', { className: 'note' }, pretty(state.url))));
  const root = el('div', { className: 'desk', tabIndex: -1 }), side = el('aside', { className: 'thumbs', hidden: !state.settings.thumbs });
  pdf = { tab: state.active, root, side: null, pages: [], nodes: [], zoom: 0, found: [], at: -1, past: [], queue: [], picked: new Set() };
  pdf.number = el('input', { value: 1, ariaLabel: t('pdfPage'), onchange: () => showPdfPage(Math.min(Math.max(+pdf.number.value || 1, 1), pdf.pages.length) - 1) });
  pdf.count = el('span', {});
  pdf.scale = el('span', {});
  pdf.status = el('span', { className: 'edited', hidden: true }, t('pdfEdited'));
  pdf.undo = tool('undo', t('undo'), undoPdf);
  pdf.export = el('button', { type: 'button', className: 'btn go', hidden: true, onclick: () => askPdf('export') }, t('pdfExport'));
  const bar = el('div', { className: 'pdfbar' },
    el('div', {}, tool('side', t('thumbs'), () => { side.hidden = !side.hidden; post('set', { key: 'pdf_thumbs', value: !side.hidden }); }), pdf.undo, pdf.status),
    el('div', {}, pdf.number, pdf.count, tool('minus', t('zoomOut'), () => zoomPdf(-1)), pdf.scale, tool('plus', t('zoomIn'), () => zoomPdf(1)), tool('width', t('pdfFit'), () => zoomPdf(0)), tool('search', t('findPlaceholder'), openFind)),
    el('div', {}, tool('print', t('print'), () => post('print')), tool('down', t('pdfSave'), () => askPdf('save')), pdf.export));
  pdf.box = el('div', { className: 'leaves' });
  root.append(pdf.box);
  $('page').classList.add('pdf');
  $('page').replaceChildren(bar, el('div', { className: 'pdfbody' }, side, root));
  pdf.watcher = new IntersectionObserver(seen => {
    for (const { target, isIntersecting } of seen) {
      const i = pdf.nodes.indexOf(target);
      if (isIntersecting && i >= 0) fillLeaf(i); else target.replaceChildren();
    }
  }, { root, rootMargin: '70% 0px' });
  root.addEventListener('scroll', () => {
    if (document.activeElement !== pdf.number) pdf.number.value = currentLeaf() + 1;
    markThumb();
  }, { passive: true });
  dropTarget(root, () => pdf.pages.length);
  makeThumbs(side);
  root.focus();
  pdfPages(info);
}

// Shows the list of pages, keeping what is already drawn.
function pdfPages(info) {
  if (!pdf || !info.pages) return;
  const old = new Map(pdf.pages.map((p, i) => [keyOf(p), i])), here = pdf.pages.length ? currentLeaf() : 0;
  const before = pdf.pages.map(keyOf), after = info.pages.map(keyOf), changed = before.join() !== after.join();
  if (changed && before.length && !pdf.undoing) pdf.past.push(pdf.pages.map(([d, p]) => [d, p]));
  pdf.undoing = false;
  pdf.edited = info.edited;
  if (changed) {
    const { nodes, side } = pdf, thumbs = side.nodes;
    pdf.pages = info.pages;
    pdf.widest = Math.max(...info.pages.map(p => p[2][0])) * 96 / 72;
    pdf.zoom ||= Math.min((pdf.root.clientWidth - 48) / pdf.widest, 1.5);
    pdf.nodes = after.map(key => old.has(key) ? nodes[old.get(key)] : watched(el('div', { className: 'leaf' }), pdf.watcher));
    side.nodes = after.map(key => old.has(key) ? thumbs[old.get(key)] : watched(makeThumb(key), side.watcher));
    for (const [key, i] of old) if (!after.includes(key)) { pdf.watcher.unobserve(nodes[i]); side.watcher.unobserve(thumbs[i]); }
    pdf.nodes.forEach((n, i) => { n.id = 'leaf' + i; });
    side.nodes.forEach((n, i) => { n.lastChild.textContent = i + 1; });
    pdf.picked = new Set([...pdf.picked].filter(k => after.includes(k)));
    pdf.box.replaceChildren(...pdf.nodes);
    side.list.replaceChildren(...side.nodes);
    pdf.count.textContent = '/ ' + pdf.pages.length;
    sizePdf();
    if (before.length) {
      const kept = after.indexOf(before[here]);
      showPdfPage(kept >= 0 ? kept : Math.min(here, after.length - 1));
      if (pdf.query) askPdf('find', { text: pdf.query });
    }
    pdf.found = [];
  }
  pdf.status.hidden = pdf.export.hidden = !pdf.edited;
  pdf.undo.disabled = !pdf.past.length;
  if (info.problem) drawAsk({ kind: 'note', bad: true, text: t('pdfNot') });
  drawPicked();
  if (pdf.adding) {
    pdf.adding = false;
    pdf.place += Math.max(after.length - before.length, 0);
    addNext();
  }
}
const watched = (node, watcher) => { watcher.observe(node); return node; };

// ---- Thumbnails: choosing, moving, deleting and adding pages ----
function makeThumbs(side) {
  const file = el('input', { type: 'file', accept: '.pdf,application/pdf', multiple: true, hidden: true, onchange: () => { addFiles([...file.files], placeAfter()); file.value = ''; } });
  const list = el('div', { className: 'list', tabIndex: 0, role: 'listbox', ariaLabel: t('thumbs') });
  pdf.side = { list, nodes: [], now: -1, last: 0, count: el('span', {}), remove: tool('trash', t('pdfDelete'), deletePicked), take: tool('split', t('pdfTake'), () => askPdf('export', { pages: pickedPlaces() })) };
  pdf.side.watcher = new IntersectionObserver(seen => {
    for (const { target, isIntersecting } of seen) {
      const box = target.firstChild;
      if (!isIntersecting) box.replaceChildren();
      else if (!box.firstChild) box.append(el('img', { alt: '', draggable: false, src: pictureOf(target.dataset.key, 120 * devicePixelRatio) }));
    }
  }, { root: list, rootMargin: '50% 0px' });
  side.append(el('div', { className: 'tools' }, tool('plus', t('pdfAdd'), () => file.click()), pdf.side.remove, pdf.side.take, pdf.side.count, file), list, el('p', {}, t('pdfHint')));
  list.addEventListener('keydown', e => {
    const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
    if (e.key === 'Delete' || e.key === 'Backspace') deletePicked();
    else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'a') { pdf.picked = new Set(pdf.pages.map(keyOf)); drawPicked(); }
    else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') undoPdf();
    else if (step) pickThumb(Math.min(Math.max(pdf.side.last + step, 0), pdf.pages.length - 1), e);
    else return;
    e.preventDefault();
    e.stopPropagation();
  });
  dropTarget(list, placeAt);
}
function makeThumb(key) {
  const node = el('div', { className: 'thumb', role: 'option', draggable: true }, el('div', { className: 'mini' }), el('i', { className: 'tick' }, icon('check')), el('span', {}));
  node.dataset.key = key;
  const place = () => pdf.side.nodes.indexOf(node);
  node.addEventListener('click', e => pickThumb(place(), e.target.closest('.tick') ? { ctrlKey: true } : e));
  node.addEventListener('dragstart', e => {
    if (!pdf.picked.has(key)) { pdf.picked = new Set([key]); drawPicked(); }
    pdf.moving = true;
    e.dataTransfer.effectAllowed = 'move';
    e.dataTransfer.setData('text/plain', '');
  });
  node.addEventListener('dragend', () => { if (pdf) { pdf.moving = false; showPlace(-1); } });
  return node;
}
function pickThumb(i, e) {
  const { picked, side, pages } = pdf, key = keyOf(pages[i]);
  if (e.shiftKey) for (let n = Math.min(i, side.last); n <= Math.max(i, side.last); n++) picked.add(keyOf(pages[n]));
  else if (e.ctrlKey || e.metaKey) picked.has(key) ? picked.delete(key) : picked.add(key);
  else { pdf.picked = new Set([key]); showPdfPage(i); }
  side.last = i;
  side.nodes[i].scrollIntoView({ block: 'nearest' });
  drawPicked();
}
const pickedPlaces = () => pdf.pages.map((p, i) => pdf.picked.has(keyOf(p)) ? i : -1).filter(i => i >= 0);
const placeAfter = () => (pickedPlaces().at(-1) ?? currentLeaf()) + 1;
function drawPicked() {
  const { side, picked } = pdf;
  side.nodes.forEach(n => { const on = picked.has(n.dataset.key); n.classList.toggle('on', on); n.setAttribute('aria-selected', on); });
  side.remove.disabled = side.take.disabled = !picked.size;
  side.count.textContent = picked.size ? `${t('pdfPicked')} ${picked.size}` : '';
  pdf.side.now = -1;
  markThumb();
}
function markThumb() {
  const { side } = pdf, now = currentLeaf();
  if (side.now === now) return;
  side.nodes.forEach((n, i) => n.classList.toggle('now', i === now));
  side.now = now;
  if (!pdf.moving && !side.list.matches(':hover')) side.nodes[now]?.scrollIntoView({ block: 'nearest' });
}
const setPages = pages => askPdf('pages', { pages: pages.map(([d, p]) => [d, p]) });
function deletePicked() {
  const rest = pdf.pages.filter(p => !pdf.picked.has(keyOf(p)));
  if (!pdf.picked.size) return;
  if (!rest.length) return drawAsk({ kind: 'note', bad: true, text: t('pdfAll') });
  setPages(rest);
}
function undoPdf() {
  const last = pdf?.past.pop();
  if (!last) return;
  pdf.undoing = true;
  setPages(last);
}
function placeAt(e) {
  const i = pdf.side.nodes.findIndex(n => { const r = n.getBoundingClientRect(); return e.clientY < r.top + r.height / 2; });
  return i < 0 ? pdf.pages.length : i;
}
function showPlace(at) {
  pdf.side.nodes.forEach((n, i) => { n.classList.toggle('before', i === at); n.classList.toggle('after', i === at - 1 && at === pdf.pages.length); });
}
function dropTarget(node, place) {
  const files = e => [...e.dataTransfer.types].includes('Files');
  node.addEventListener('dragover', e => {
    if (!pdf || !(files(e) || pdf.moving && node === pdf.side.list)) return;
    e.preventDefault();
    e.stopPropagation();
    e.dataTransfer.dropEffect = pdf.moving ? 'move' : 'copy';
    showPlace(place(e));
  });
  node.addEventListener('dragleave', e => { if (pdf && !node.contains(e.relatedTarget)) showPlace(-1); });
  node.addEventListener('drop', e => {
    if (!pdf || !(files(e) || pdf.moving)) return;
    e.preventDefault();
    e.stopPropagation();
    const at = place(e);
    showPlace(-1);
    if (!pdf.moving) return addFiles([...e.dataTransfer.files], at);
    pdf.moving = false;
    const mine = p => pdf.picked.has(keyOf(p));
    setPages([...pdf.pages.slice(0, at).filter(p => !mine(p)), ...pdf.pages.filter(mine), ...pdf.pages.slice(at).filter(p => !mine(p))]);
  });
}
// One file after the other, so that they end up in the order they came in.
function addFiles(files, at) {
  if (!pdf.queue.length && !pdf.adding) pdf.place = at;
  pdf.queue.push(...files);
  if (!pdf.adding) addNext();
}
function addNext() {
  const file = pdf.queue.shift();
  $('page').classList.toggle('busy', !!file);
  if (!file) return;
  pdf.adding = true;
  // The engines hand on the bytes of a buffer, but not those of a file.
  const to = `drop/${pdf.tab}/${pdf.place}?name=${encodeURIComponent(file.name)}`;
  file.arrayBuffer().then(body => fetch(to, { method: 'POST', body })).catch(() => { if (pdf) pdfPages({ pages: pdf.pages, edited: pdf.edited, problem: 'broken' }); });
}
function pdfKey({ doc, name, at, again }) {
  drawAsk({ kind: 'pdfKey', doc, name, at, again });
}

function askUnsaved({ name, then }) {
  $('modal')?.remove();
  const end = (what, more) => { box.close(); box.remove(); if (what) askPdf(what, { then, ...more }); };
  const button = (text, run, go) => el('button', { type: 'button', className: go ? 'btn go' : 'btn', onclick: run }, text);
  const save = button(t('pdfExport'), () => end('export'), true);
  const box = el('dialog', { id: 'modal', oncancel: () => box.remove() }, el('h2', {}, t('unsaved')), el('b', {}, name), el('p', {}, t('unsavedNote')), el('div', {}, button(t('dontSave'), () => end('discard')), button(t('cancel'), () => end()), save));
  document.body.append(box);
  box.showModal();
  save.focus();
}

function sizePdf() {
  pdf.nodes.forEach((n, i) => {
    const [w, h] = pdf.pages[i][2];
    n.style.width = w * 96 / 72 * pdf.zoom + 'px';
    n.style.height = h * 96 / 72 * pdf.zoom + 'px';
    const mini = pdf.side.nodes[i].firstChild, small = Math.min(120 / w, 150 / h);
    mini.style.width = w * small + 'px';
    mini.style.height = h * small + 'px';
  });
  pdf.scale.textContent = Math.round(pdf.zoom * 100) + '%';
}
function zoomPdf(step) {
  if (!pdf) return;
  const { root } = pdf, i = currentLeaf(), before = pdf.nodes[i].getBoundingClientRect();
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
  const top = pdf.root.getBoundingClientRect().top + pdf.root.clientHeight / 3;
  const i = pdf.nodes.findIndex(n => n.getBoundingClientRect().bottom > top);
  return i < 0 ? pdf.nodes.length - 1 : i;
}
function showPdfPage(i, part = 0) {
  const leaf = pdf.nodes[i].getBoundingClientRect();
  pdf.root.scrollTop += leaf.top - pdf.root.getBoundingClientRect().top - 10 + part * leaf.height;
}

function fillLeaf(i) {
  const leaf = pdf.nodes[i], [doc, page] = pdf.pages[i];
  const width = Math.min(Math.round(leaf.clientWidth * devicePixelRatio), 6000);
  if (leaf.dataset.width === String(width) && leaf.firstChild) return;
  leaf.dataset.width = width;
  const image = el('img', { alt: '', draggable: false, onload: () => {
    // The old picture stays until the sharper one is there.
    leaf.querySelectorAll('img').forEach(n => { if (n !== image) n.remove(); });
    if (pdf && !leaf.querySelector('.words')) askPdf('text', { doc, page });
  }, src: pictureOf(keyOf([doc, page]), width) });
  leaf.prepend(image);
  leaf.querySelector('.words')?.remove();
}
const place = (node, [x, y, w, h]) => { Object.assign(node.style, { left: x * 100 + '%', top: y * 100 + '%', width: w * 100 + '%', height: h * 100 + '%' }); return node; };
const placeOf = (doc, page) => pdf ? pdf.pages.findIndex(p => p[0] === doc && p[1] === page) : -1;
function pdfText({ doc, page, lines = [], links = [] }) {
  const at = placeOf(doc, page), leaf = pdf?.nodes[at];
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
    words.append(place(el('a', { title: typeof target === 'string' ? target : '', onclick: () => typeof target === 'number' ? placeOf(doc, target) >= 0 && showPdfPage(placeOf(doc, target)) : post('open', { url: target }) }), area));
  }
  markFound(at);
}

function findPdf(back, fresh) {
  const text = $('findtext').value;
  if (!text) return;
  if (fresh || pdf.query !== text) {
    clearTimeout(pdf.wait);
    pdf.wait = setTimeout(() => { if (pdf) { pdf.query = text; pdf.found = []; askPdf('find', { text }); } }, 250);
  } else if (pdf.found.length) {
    pdf.at = (pdf.at + (back ? -1 : 1) + pdf.found.length) % pdf.found.length;
    showFound();
  }
}
// Each file answers by itself.
function pdfFound({ doc, found = [] }) {
  if (!pdf) return;
  pdf.found = [...pdf.found.filter(f => f[2] !== doc), ...found.map(([page, areas]) => [placeOf(doc, page), areas, doc]).filter(f => f[0] >= 0)].sort((a, b) => a[0] - b[0]);
  const here = currentLeaf();
  pdf.at = pdf.found.length ? Math.max(pdf.found.findIndex(f => f[0] >= here), 0) : -1;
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
