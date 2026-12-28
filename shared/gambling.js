// Hides advertisements for gambling sites on other sites, and stops pages from opening such sites by themselves.
// A link that the user can read stays, and the browser asks before it opens one. Nothing happens on a gambling site itself.
(words, on) => {
  if (!/^https?:$/.test(location.protocol)) return () => {};
  let host, text;
  const talk = 'พนัน|คาสิโน|บาคาร่า|สล็อต|แทงบอล|แทงหวย|หวยออนไลน์|เดิมพัน|ยิงปลา|เครดิตฟรี|ไม่ผ่านเอเย่นต์|เว็บตรง';
  const known = new Map();
  /** Whether a host is that of a gambling site. The signs in the list are explained in gambling.txt. */
  const bad = name => {
    let is = known.get(name);
    if (is === undefined) {
      const part = { '^': '(?:^|[-._/\\s\\d])', '$': '(?:$|[-._/\\s\\d])', '#': '\\d' };
      host ||= new RegExp(words.replace(/[$^#]/g, c => part[c]).split(' ').join('|'));
      known.set(name, is = host.test(name));
    }
    return is;
  };
  const says = what => (text ||= new RegExp(talk)).test(what) || (what.length < 300 && bad(what.toLowerCase()));
  const site = name => name.split('.').slice(/\.(ac|co|com|go|in|net|or|org)\.[a-z]{2}$/.test(name) ? -3 : -2).join('.');
  const own = site(location.hostname);
  const away = name => name !== '' && site(name) !== own;
  /** Whether an address leads to a gambling site, also by way of an address that counts clicks. */
  const leads = url => {
    if (!away(url.hostname)) return false;
    if (bad(url.hostname)) return true;
    let rest = url.search;
    if (!rest.includes('http')) return false;
    try { rest = decodeURIComponent(rest); } catch { }
    return [...rest.matchAll(/https?:\/\/([^/?#&:]+)/g)].some(m => away(m[1]) && bad(m[1].toLowerCase()));
  };

  /** The site of a picture that leads to a name such as "word888". Honest sites have such names too, so one alone says nothing. */
  const numbered = a => away(a.hostname) && /^[a-z-]{3,}\d{3}\./.test(site(a.hostname)) && a.querySelector('img,video,picture') ? site(a.hostname) : '';

  // What was hidden, so that it can come back when blocking is turned off for the site.
  let hidden = [];
  const gone = new WeakSet(), done = new WeakSet(), walls = new Set(), none = new Set();
  const hide = node => {
    hidden.push([new WeakRef(node), node.style.getPropertyValue('display'), node.style.getPropertyPriority('display')]);
    gone.add(node);
    node.style.setProperty('display', 'none', 'important');
  };
  /** Whether a box holds nothing but hidden advertisements and perhaps a button to close them. */
  const empty = box => {
    let left = 0;
    for (const n of box.childNodes) {
      if (gone.has(n) || n.nodeType === 8 || /^(BR|STYLE|SCRIPT|NOSCRIPT)$/.test(n.nodeName)) continue;
      const said = n.textContent.trim().length;
      if (n.nodeType === 1 && (!said && !/^(I|SPAN|BUTTON|SVG)$/i.test(n.nodeName) || n.querySelector('a[href],img,video,iframe,input,select,textarea'))) return false;
      if ((left += said) > 12) return false;
    }
    return true;
  };
  // A frame that is hidden stops loading. Replacing its page keeps it out of the history, unlike a new `src`.
  const show = (frame, url) => { try { frame.contentWindow.location.replace(url); } catch { } };
  const drop = node => {
    hide(node);
    if (node.nodeName === 'IFRAME') show(node, 'about:blank');
    // Its frame goes too. A cover over the page would otherwise stay without its picture.
    for (let box = node.parentElement, i = 0; i < 4 && box && box !== document.body && !/^(MAIN|ARTICLE|FORM|TD|HTML)$/.test(box.nodeName) && empty(box); box = box.parentElement, i++) hide(box);
  };

  const link = (a, wall) => {
    if (!away(a.hostname)) return void done.add(a);
    const picture = a.querySelector('img,video,iframe,picture');
    if (wall.has(site(a.hostname)) && numbered(a)) {
      drop(a);
    } else if (leads(a)) {
      if (picture || a.style.backgroundImage.includes('url(') || says(a.textContent)) drop(a);
    } else if (picture && picture.nodeName === 'IMG') {
      // A short link does not say where it leads, but the banner does.
      const file = picture.currentSrc || picture.src;
      const paid = /\b(nofollow|sponsored)\b/.test(a.rel) || /\.gif\b/i.test(file);
      if (paid && says((picture.alt + ' ' + picture.title + ' ' + a.title).trim() || ' ') || paid && !file.startsWith('data:') && bad(file.split(/[?#]/)[0].split('/').pop().toLowerCase())) drop(a);
    }
  };
  const look = () => {
    const links = [...document.links].filter(a => !done.has(a) && !gone.has(a) && a.hostname !== undefined && a.style);
    // Banners of three such sites on one page are a wall of advertisements.
    for (const a of links) walls.add(numbered(a));
    walls.delete('');
    for (const a of links) link(a, walls.size > 2 ? walls : none);
    for (const f of document.getElementsByTagName('iframe')) {
      if (gone.has(f) || !/^https?:/.test(f.src)) continue;
      if (leads(new URL(f.src))) drop(f);
    }
    // A box that has since been given something else to show comes back.
    hidden = hidden.filter(([ref, display, priority]) => {
      const node = ref.deref();
      if (!node) return false;
      if (node.nodeName === 'A' || node.nodeName === 'IFRAME' || empty(node)) return true;
      gone.delete(node);
      node.style.setProperty('display', display, priority);
      return false;
    });
  };

  let timer = 0;
  const watch = new MutationObserver(() => { timer ||= setTimeout(() => { timer = 0; if (on) look(); }, 250); });
  const start = () => watch.observe(document, { childList: true, subtree: true });

  // Pages that open a gambling site when they are clicked anywhere.
  const open = window.open;
  if (!bad(location.hostname)) {
    window.open = function (url) {
      let to;
      try { to = new URL(url, document.baseURI); } catch { }
      return on && to && leads(to) ? null : open.apply(this, arguments);
    };
    addEventListener('click', e => {
      const a = !e.isTrusted && on && e.composedPath().find(n => n.nodeName === 'A' && n.href);
      if (a && leads(a)) e.preventDefault();
    }, true);
    if (on) start();
  } else on = false;

  return now => {
    if (now === on || bad(location.hostname)) return;
    on = now;
    if (on) return start(), look();
    watch.disconnect();
    for (const [ref, display, priority] of hidden) {
      const node = ref.deref();
      if (!node) continue;
      gone.delete(node);
      node.style.setProperty('display', display, priority);
      if (node.nodeName === 'IFRAME') show(node, node.src);
    }
    hidden = [];
  };
}
