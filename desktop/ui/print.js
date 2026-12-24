'use strict';
// ---- Print page: the sheets as the printer gets them, and what to do with them ----
Object.assign(TEXT, {
  toPdf: ['บันทึกเป็น PDF', 'Save as PDF'], printer: ['เครื่องพิมพ์', 'Printer'], copies: ['จำนวนชุด', 'Copies'], pages: ['หน้าที่พิมพ์', 'Pages'], allPages: ['ทุกหน้า', 'All pages'], somePages: ['ระบุหน้า', 'Some pages'], pagesHint: ['เช่น 1-3, 5', 'Such as 1-3, 5'],
  turn: ['แนวกระดาษ', 'Orientation'], auto: ['ตามเอกสาร', 'As the document'], upright: ['แนวตั้ง', 'Portrait'], wide: ['แนวนอน', 'Landscape'], paper: ['ขนาดกระดาษ', 'Paper size'], colour: ['สี', 'Color'], colored: ['สี', 'Color'], grey: ['ขาวดำ', 'Black and white'],
  sides: ['การพิมพ์สองด้าน', 'Two-sided'], oneSide: ['ด้านเดียว', 'One side'], longEdge: ['สองด้าน พลิกด้านยาว', 'Both sides, flip on long edge'], shortEdge: ['สองด้าน พลิกด้านสั้น', 'Both sides, flip on short edge'],
  margins: ['ขอบกระดาษ', 'Margins'], usual: ['ปกติ', 'Normal'], narrow: ['แคบ', 'Narrow'], without: ['ไม่มี', 'None'], size: ['ขนาดเนื้อหา', 'Scale'], fitPaper: ['พอดีกระดาษ', 'Fit to paper'], actual: ['ขนาดจริง', 'Actual size'], graphics: ['พิมพ์สีและภาพพื้นหลัง', 'Print backgrounds'], header: ['พิมพ์ชื่อหน้า วันที่ และที่อยู่เว็บ', 'Print title, date and address'],
  systemPrint: ['ใช้หน้าต่างพิมพ์ของ Windows', 'Use the Windows print dialog'], sending: ['กำลังส่งไปเครื่องพิมพ์…', 'Sending to the printer…'], sent: ['ส่งไปพิมพ์แล้วที่', 'Sent to'], printFailed: ['พิมพ์ไม่สำเร็จ ตรวจว่าเครื่องพิมพ์เปิดอยู่และเชื่อมต่อแล้ว', 'Printing failed. Check that the printer is on and connected'], noSheets: ['สร้างตัวอย่างของหน้านี้ไม่ได้', 'No preview could be made for this page'], badPages: ['ไม่มีหน้าที่ระบุ', 'There are no such pages'], sheets: ['หน้า', 'pages'], printerBusy: ['เครื่องพิมพ์ไม่ตอบ', 'The printer does not answer'],
});
const PDF_FILE = '\n', MM = 25.4 / 72;
const USUAL = { papers: [[9, 'A4', 210, 297], [8, 'A3', 297, 420], [11, 'A5', 148, 210], [1, 'Letter', 215.9, 279.4], [5, 'Legal', 215.9, 355.6]], paper: 9, edges: [0, 0, 0, 0], color: true, colored: true, duplex: false, sides: 1, ready: true };
let job = null;
const askPrint = (what, more) => post('printing', { do: what, ...more });

function leavePrint() {
  job?.watcher.disconnect();
  clearTimeout(job?.timer);
  job = null;
  $('page').classList.remove('printing');
}
function drawPrint() {
  const web = !state.pdf, name = (key, control) => el('label', {}, el('span', {}, t(key)), control);
  const select = (options, change) => el('select', { onchange: change }, ...options.map(([value, text]) => el('option', { value }, text)));
  const check = (key, on, change) => [el('input', { type: 'checkbox', checked: on, onchange: change }), t(key)];
  const relay = () => { planSheets(); if (web) askLayout(); };
  const f = {
    printer: select([], () => choosePrinter()), copies: el('input', { type: 'number', min: 1, max: 999, value: 1 }),
    which: select([['all', t('allPages')], ['some', t('somePages')]], () => { f.range.hidden = f.which.value === 'all'; if (!f.range.hidden) f.range.focus(); planSheets(); }),
    range: el('input', { placeholder: t('pagesHint'), ariaLabel: t('pages'), hidden: true, spellcheck: false, oninput: () => planSheets() }),
    turn: select(web ? [['upright', t('upright')], ['wide', t('wide')]] : [['auto', t('auto')], ['upright', t('upright')], ['wide', t('wide')]], relay),
    paper: select([], relay), color: select([['1', t('colored')], ['', t('grey')]], () => planSheets()), sides: select([[1, t('oneSide')], [2, t('longEdge')], [3, t('shortEdge')]]),
    margin: select([[10, t('usual')], [5, t('narrow')], [0, t('without')]], relay),
    scale: web ? el('input', { type: 'number', min: 10, max: 200, value: 100, onchange: relay }) : select([['fit', t('fitPaper')], ['actual', t('actual')]], () => planSheets()),
  };
  const background = check('graphics', false, relay), header = check('header', false, relay);
  const parts = {
    copies: name('copies', f.copies), color: name('colour', f.color), sides: name('sides', f.sides), paper: name('paper', f.paper), turn: name('turn', f.turn),
    system: el('button', { type: 'button', className: 'link', onclick: () => askPrint('system') }, t('systemPrint')),
  };
  const go = el('button', { className: 'btn go', disabled: true }, t('print')), problem = el('p', { className: 'bad', role: 'alert' }), total = el('p', { className: 'total' }), list = el('div', { className: 'sheets' });
  const form = el('form', { className: 'options', onsubmit: e => { e.preventDefault(); startPrint(); } },
    el('div', { className: 'fields' }, el('h1', {}, t('print')), total, name('printer', f.printer), parts.copies, name('pages', f.which), f.range, parts.turn, parts.color, parts.sides, parts.paper,
      ...(web ? [name('margins', f.margin), name('size', el('div', { className: 'percent' }, f.scale, '%')), el('label', { className: 'check' }, ...background), el('label', { className: 'check' }, ...header)] : [name('size', f.scale)]), parts.system),
    problem, el('div', { className: 'buttons' }, el('button', { type: 'button', className: 'btn', onclick: () => askPrint('close') }, t('cancel')), go));
  form.addEventListener('keydown', e => {
    // Enter prints from every field, also from a closed list.
    if (e.key === 'Enter' && e.target.type !== 'button') { e.preventDefault(); if (!go.disabled) startPrint(); }
  });
  job = { web, f, parts, go, problem, total, list, background: background[0], header: header[0], sheets: null, facts: USUAL, chosen: [], nodes: [] };
  job.watcher = new IntersectionObserver(seen => {
    for (const { target, isIntersecting } of seen) {
      const { clientWidth: width, dataset } = target.firstChild ?? target;
      if (!isIntersecting) target.querySelector('img')?.remove();
      else if (!target.querySelector('img')) target.firstChild.append(el('img', { alt: '', draggable: false, src: `pdf/${dataset.key}?w=${Math.round(width * devicePixelRatio)}` }));
    }
  }, { root: list, rootMargin: '60% 0px' });
  $('page').classList.add('printing');
  $('page').replaceChildren(form, list);
  if (!$('findbar').hidden) { $('findbar').hidden = true; layout(); }
  waitSheets();
  askPrint('printers');
}
addEventListener('keydown', e => { if (job && e.key === 'Escape') askPrint('close'); });

function printAnswer(kind, answer) {
  if (kind === 'printed' && answer.ok) return drawAsk({ kind: 'note', text: `${t('sent')} ${answer.printer}` });
  if (!job) return;
  if (kind === 'printers') {
    job.f.printer.replaceChildren(...answer.map(n => el('option', { value: n }, n)), el('option', { value: PDF_FILE }, t('toPdf')));
    choosePrinter();
  } else if (kind === 'printer' && answer.name === job.f.printer.value) usePrinter(answer);
  else if (kind === 'sheets') {
    job.sheets = answer.pages;
    planSheets();
  } else if (kind === 'printed') {
    job.busy = false;
    job.go.textContent = t('print');
    job.problem.textContent = t('printFailed');
    planSheets();
  }
}
function choosePrinter() {
  const name = job.f.printer.value, file = name === PDF_FILE;
  job.file = file;
  job.go.textContent = t(file ? 'save' : 'print');
  job.parts.copies.hidden = file;
  job.parts.system.hidden = file;
  if (file) usePrinter(USUAL);
  else { job.go.disabled = true; job.waiting = true; askPrint('printer', { name }); }
}
function usePrinter(facts) {
  const { f, parts } = job, old = +f.paper.value;
  job.waiting = false;
  job.facts = facts.papers?.length ? facts : { ...USUAL, ...facts, papers: USUAL.papers };
  job.problem.textContent = facts.ready ? '' : t('printerBusy');
  f.paper.replaceChildren(...job.facts.papers.map(([id, text]) => el('option', { value: id }, text)));
  f.paper.value = job.facts.papers.some(p => p[0] === old) ? old : job.facts.paper;
  if (!f.paper.value) f.paper.selectedIndex = 0;
  f.color.value = job.facts.color && job.facts.colored ? '1' : '';
  f.sides.value = job.facts.duplex ? job.facts.sides : 1;
  parts.color.hidden = job.file || !job.facts.color;
  parts.sides.hidden = job.file || !job.facts.duplex;
  // A PDF file saved as a PDF keeps its own paper.
  parts.paper.hidden = parts.turn.hidden = job.file && !job.web;
  if (job.web || !job.sheets) askLayout(); else planSheets();
}
const paperNow = () => { const [, , w, h] = job.facts.papers.find(p => p[0] === +job.f.paper.value) ?? USUAL.papers[0]; return [w, h]; };
function askLayout() {
  clearTimeout(job.timer);
  const { f, background, header } = job;
  const layout = job.web && { landscape: f.turn.value === 'wide', paper: paperNow(), margin: +f.margin.value, scale: Math.min(Math.max(+f.scale.value || 100, 10), 200) / 100, background: background.checked, header: header.checked };
  const key = JSON.stringify(layout);
  if (key === job.layout && job.sheets) return planSheets();
  job.layout = key;
  waitSheets();
  job.timer = setTimeout(() => askPrint('layout', { layout }), 120);
}
function waitSheets() {
  job.sheets = null;
  job.go.disabled = true;
  job.watcher.disconnect();
  job.list.replaceChildren(el('span', { className: 'spin' }));
}
// The chosen places, or null if the text makes no sense.
function chosenPages(text, count) {
  const places = [];
  for (const part of text.split(',').map(p => p.trim()).filter(Boolean)) {
    const found = /^(\d*)\s*(-?)\s*(\d*)$/.exec(part);
    if (!found || !(found[1] || found[3])) return null;
    const from = +(found[1] || 1), to = found[2] ? +(found[3] || count) : from;
    for (let n = from; n <= Math.min(to, count); n++) if (n >= 1) places.push(n - 1);
  }
  return places.length ? places : null;
}
function planSheets() {
  const { f, sheets, list, facts } = job;
  if (!sheets) return;
  const chosen = f.which.value === 'all' ? sheets.map((_, i) => i) : chosenPages(f.range.value, sheets.length);
  job.chosen = chosen ?? [];
  if (!job.busy) job.problem.textContent = !sheets.length ? t('noSheets') : !chosen && f.range.value ? t('badPages') : job.problem.textContent === t('printFailed') ? job.problem.textContent : '';
  job.go.disabled = job.busy || job.waiting || !job.chosen.length;
  // A button that is not ready cannot hold the focus, which Enter needs.
  if (!job.go.disabled && document.activeElement === document.body) job.go.focus();
  job.total.textContent = sheets.length ? `${job.chosen.length} ${t('sheets')}` : '';
  const [pw, ph] = paperNow(), own = job.file && !job.web, edge = Math.max(...facts.edges), room = Math.min(list.clientWidth - 48, 620);
  job.watcher.disconnect();
  job.nodes = job.chosen.map(i => {
    const [doc, page, size] = sheets[i], [w, h] = size.map(n => n * MM);
    const wide = own ? false : f.turn.value === 'auto' || job.web ? w > h : f.turn.value === 'wide';
    const [W, H] = own ? [w, h] : wide ? [Math.max(pw, ph), Math.min(pw, ph)] : [Math.min(pw, ph), Math.max(pw, ph)];
    const small = own || job.web || f.scale.value === 'actual' ? 1 : Math.min((W - 2 * edge) / w, (H - 2 * edge) / h, 1);
    const scale = Math.min(room / W, 1.9), inner = el('div', { className: 'print' });
    inner.dataset.key = `${doc}/${page}`;
    place(inner, [(1 - w * small / W) / 2, (1 - h * small / H) / 2, w * small / W, h * small / H]);
    return el('div', { className: 'sheet', style: `width:${W * scale}px;height:${H * scale}px`, title: `${t('pdfPage')} ${i + 1}` }, inner);
  });
  list.classList.toggle('grey', !job.file && !f.color.value);
  list.replaceChildren(...job.nodes);
  job.nodes.forEach(n => job.watcher.observe(n));
}
function startPrint() {
  const { f, chosen } = job;
  if (job.go.disabled) return;
  if (job.file) return askPrint('save', { pages: chosen });
  job.busy = true;
  job.go.disabled = true;
  job.problem.textContent = '';
  job.go.textContent = t('sending');
  askPrint('start', { order: { printer: f.printer.value, copies: Math.min(Math.max(Math.round(+f.copies.value) || 1, 1), 999), color: !!f.color.value, duplex: +f.sides.value, paper: +f.paper.value, turn: job.web ? 'auto' : f.turn.value, fit: !job.web && f.scale.value === 'fit', pages: chosen } });
}

applyTheme();
post('ready', { lang: navigator.language });
