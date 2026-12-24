'use strict';
// Whether passwords and keys may be kept: the question at the first start, and the warning before they are deleted.

let consent = '';           // 'ask', 'stop' or empty
let consentDrawn = '';
let consentDue = false;     // nobody has answered yet

function askConsent(which) { consent = which; consentDrawn = ''; drawConsent(); }

function drawConsent() {
  const now = state?.consent, box = $('consent');
  if (now?.asks && !consent) consent = 'ask';
  // It was answered, perhaps in another window.
  if (now && !now.asks && (consentDue || (consent === 'stop') !== (now.value === 'yes'))) consent = '';
  consentDue = !!now?.asks;
  box.hidden = !consent;
  $('chrome').inert = $('page').inert = !!consent || !!state?.update?.blocking;
  $('update').inert = !!consent;
  const key = [consent, thai, now?.asks, now?.account, now?.engine, now?.backup].join('|');
  if (!consent || key === consentDrawn) return void (consentDrawn = key);
  consentDrawn = key;
  const stop = consent === 'stop';
  const send = what => post('consent', { do: what, agreed: stop });
  const holds = !!now.account || now.engine;
  const list = items => el('ul', {}, ...items.filter(Boolean).map(item => el('li', {}, item)));
  const error = el('p', { id: 'consentError', className: 'bad', role: 'alert', hidden: true }, t('consentFailed'));
  let body, buttons;
  if (stop) {
    const agree = el('input', { type: 'checkbox', id: 'consentAgree', onchange: () => { remove.disabled = !agree.checked; } });
    const remove = el('button', { className: 'btn danger', id: 'consentDelete', disabled: true, onclick: () => send('no') }, t('stopNow'));
    body = [el('p', {}, t('stopLead')),
      list([now.account && t('stopAccount').replace('{}', now.account), now.engine && t('stopEngine'), t('stopLater')]),
      el('p', { className: 'urgent' }, t('stopForever') + (now.backup ? ' ' + t('stopBackup').replace('{}', now.backup) : now.account ? ' ' + t('stopNoBackup') : '')),
      el('p', {}, t('stopKeeps')), error,
      el('label', { className: 'agree' }, agree, el('span', {}, t('stopAgree')))];
    buttons = [el('button', { className: 'btn go', id: 'consentKeep', onclick: () => askConsent(now.asks ? 'ask' : '') }, t('stopCancel')), remove];
  } else {
    body = [el('p', {}, t('consentLead')), list([t('consentWhere'), t('consentEach'), t('consentStop')]), el('p', {}, t('consentNo')), error];
    buttons = [!now.asks && el('button', { className: 'btn', onclick: () => askConsent('') }, t('later')),
      // Both answers look alike, so that neither is pushed on the user.
      now.asks && el('button', { className: 'btn', id: 'consentNo', onclick: () => holds ? askConsent('stop') : send('no') }, t('consentRefuse')),
      el('button', { className: 'btn', id: 'consentYes', onclick: () => send('yes') }, t('consentAllow'))].filter(Boolean);
  }
  box.replaceChildren(el('div', { className: 'release' },
    el('header', {}, el('img', { src: 'logo.png', alt: '' }), el('h2', { id: 'consentTitle', tabIndex: -1 }, t(stop ? 'stopTitle' : 'consentTitle'))),
    el('div', { className: 'notes' }, ...body), el('footer', {}, ...buttons)));
  $('consentTitle').focus();
}
function consentFailed() { if ($('consentError')) $('consentError').hidden = false; }

document.addEventListener('keydown', e => { if (consent && e.key === 'Escape' && (consent === 'stop' || !state.consent.asks)) askConsent(consent === 'stop' && state.consent.asks ? 'ask' : ''); });
