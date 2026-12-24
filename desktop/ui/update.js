'use strict';
// New versions of the app: the button in the toolbar and the window with the details.

let update = null;          // what the open window shows
let updateTab = 0;          // the tab it was opened in
let updatePlaced = '';
let updatePercent = 0;

const releaseDay = date => { const d = new Date(date + 'T12:00:00'); return isNaN(d) ? '' : d.toLocaleDateString(thai ? 'th-TH' : 'en-GB', { day: 'numeric', month: 'long', year: 'numeric' }); };

function showUpdate(message) {
  closeHints(); closeShelf();
  update = message;
  updateTab = state.active;
  updatePercent = message.percent;
  $('update').dataset.step = '';
  drawUpdate();
}
function closeUpdate() {
  if (!update || state.update?.blocking) return;
  update = null;
  $('update').hidden = true;
  $('update').className = '';
  document.body.classList.remove('over');
  if (updatePlaced) post('update', { do: 'place', place: null });
  updatePlaced = '';
  layout();
}

function drawUpdate() {
  const now = state?.update, button = $('renew');
  button.hidden = !now;
  // Nothing behind an urgent update can be used, not even by keyboard.
  $('chrome').inert = $('page').inert = !!now?.blocking;
  if (!now) return closeUpdate();
  const loading = now.step === 'loading';
  button.querySelector('b').textContent = loading ? updatePercent + '%' : t('updateNow');
  button.querySelector('.ring').hidden = !loading;
  button.querySelector('svg').style.display = loading ? 'none' : '';
  button.querySelector('.ring').style.setProperty('--turn', updatePercent / 100);
  button.classList.toggle('urgent', now.urgent);
  button.title = button.ariaLabel = `${t('newVersion')} ${now.version}`;
  // An urgent update covers every window, also one that was opened later.
  if (now.blocking && !update) return post('update', { do: 'show' });
  if (!update) return;
  if (update.blocked && !now.blocking) return closeUpdate();
  update.blocked = now.blocking;
  if (update.version !== now.version) return post('update', { do: 'show' });
  if (updateTab !== state.active) { if (!now.blocking) return closeUpdate(); updateTab = state.active; }
  const box = $('update'), key = [now.step, now.blocking, thai].join();
  if (box.dataset.step !== key) { box.dataset.step = key; fillUpdate(box, now); }
  box.className = now.blocking ? 'blocking' : state.overlay || covered() ? '' : 'flow';
  box.style.top = box.className ? '' : $('chrome').offsetHeight + 'px';
  box.hidden = false;
  layout();
  placeUpdate();
}
function fillUpdate(box, now) {
  const { step } = now, act = (text, what, go) => el('button', { className: go ? 'btn go' : 'btn', onclick: () => post('update', { do: what }) }, text);
  const close = el('button', { className: 'btn', onclick: closeUpdate }, t('later'));
  const parts = update.notes?.[thai ? 'th' : 'en'] || [];
  const title = step === 'ready' ? 'readyVersion' : now.urgent ? 'urgentVersion' : 'newVersion';
  const say = step === 'failed' ? 'updateFailed' : step === 'installing' ? 'installingNote' : step === 'ready' ? 'readyNote' : now.urgent ? 'urgentNote' : '';
  box.replaceChildren(el('div', { className: 'release' },
    el('header', {}, el('img', { src: 'logo.png', alt: '' }), el('div', {}, el('h2', { id: 'updateTitle' }, t(title)),
      el('span', {}, el('b', {}, `${t('version')} ${update.version}`), [releaseDay(update.date), update.size && size(update.size)].filter(Boolean).map(x => ' · ' + x).join('')),
      el('small', {}, `${t('fromVersion')} ${update.current}`))),
    el('div', { className: 'notes' }, ...parts.map(part => el('section', {}, el('h3', {}, part.title), el('ul', {}, ...part.items.map(item => el('li', {}, item)))))),
    say && el('p', { className: step === 'failed' ? 'bad' : now.urgent && step === 'found' ? 'urgent' : '', role: 'status' }, t(say)),
    step === 'loading' && el('div', { className: 'load' }, el('span', { className: 'meter' }), el('b', {})),
    el('footer', {}, ...(
      step === 'found' ? [!now.blocking && close, act(t('getUpdate'), 'load', true)]
      : step === 'loading' ? [!now.blocking && close]
      : step === 'ready' ? [!now.blocking && close, act(t('updateNow'), 'install', true)]
      : step === 'failed' ? [now.blocking ? act(t('goWithout'), 'later') : close, act(t('updatePage'), 'page'), act(t('retry'), 'load', true)]
      : [el('span', { className: 'spin' })]).filter(Boolean))));
  drawUpdateAmount();
  box.querySelector('.go')?.focus();
}
// Asks the app to let the page make room for the window.
function placeUpdate() {
  if ($('update').className || covered()) {
    if (updatePlaced) { updatePlaced = ''; document.body.classList.remove('over'); post('update', { do: 'place', place: null }); }
    return;
  }
  document.body.classList.add('over');
  const r = $('update').firstChild.getBoundingClientRect(), place = [r.x, r.y, r.width, r.height];
  if (updatePlaced !== String(place)) { updatePlaced = String(place); post('update', { do: 'place', place }); }
}
function drawUpdateAmount() {
  const load = $('update').querySelector('.load');
  if (!load) return;
  load.querySelector('.meter').style.setProperty('--p', updatePercent / 100);
  load.querySelector('b').textContent = `${t('loadingUpdate')} ${updatePercent}%`;
}
function drawUpdateProgress(percent) {
  updatePercent = percent;
  drawUpdateAmount();
  if (!state?.update) return;
  $('renew').querySelector('b').textContent = percent + '%';
  $('renew').querySelector('.ring').style.setProperty('--turn', percent / 100);
}
function updateChecked(result) {
  if (!$('checkUpdate')) return;
  $('checkUpdate').disabled = false;
  $('checked').textContent = t({ found: 'updateFound', none: 'updateNone', failed: 'updateOffline' }[result]);
}

$('renew').addEventListener('click', () => update ? closeUpdate() : post('update', { do: 'show' }));
document.addEventListener('keydown', e => { if (update && e.key === 'Escape') closeUpdate(); });
addEventListener('resize', () => { if (update) placeUpdate(); });

// The last script: only now can the interface take messages.
applyTheme();
post('ready', { lang: navigator.language });
