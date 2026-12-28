{
const $ = id => document.getElementById(id), root = document.documentElement;
const store = (k, v) => { try { if (v === undefined) return localStorage[k]; localStorage[k] = v } catch {} };
const { GROUPS, PAGES, TOUR, KEYS } = window.MANUAL;
const DEVICES = [["windows", "Windows"], ["mac", "Mac"], ["linux", "Linux"], ["android", "Android"]];
let lang = store("lang") === "en" ? "en" : "th";
let device = store("manualDevice"); if (!DEVICES.some(d => d[0] === device)) device = /Android/i.test(navigator.userAgent) ? "android" : /Mac/i.test(navigator.userAgent) ? "mac" : /Linux/i.test(navigator.userAgent) ? "linux" : "windows";
let read = new Set((store("manualRead") || "").split(",").filter(id => PAGES.slice(1).some(p => p.id === id)));
const TOTAL = PAGES.length - 1; // the welcome page is not a chapter
let page = PAGES[0];
const L = (th, en) => lang === "th" ? th : en, T = p => p[lang === "th" ? "th" : "en"];
const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e };
const button = (cls, text, f) => { const b = el("button", cls, text); b.type = "button"; b.onclick = f; return b };

/* The mascot, redrawn from the logo so its face can change. Its gradient is in manual.html. */
const EYES = {
  open: `<g class="lid"><ellipse cx="511" cy="546" rx="30" ry="40" fill="#24034f"/><ellipse cx="739" cy="546" rx="30" ry="40" fill="#24034f"/><circle cx="521" cy="530" r="9" fill="#fff"/><circle cx="749" cy="530" r="9" fill="#fff"/></g>`,
  happy: `<path d="M476 560q35-48 70 0M704 560q35-48 70 0"/>`,
  wink: `<ellipse cx="511" cy="546" rx="30" ry="40" fill="#24034f" stroke="none"/><path d="M704 552q35-34 70 0"/>`,
  sleep: `<path d="M476 540q35 38 70 0M704 540q35 38 70 0"/>`,
  look: `<circle cx="511" cy="546" r="46" fill="#fff" stroke-width="14"/><circle cx="739" cy="546" r="46" fill="#fff" stroke-width="14"/><circle cx="528" cy="550" r="22" fill="#24034f" stroke="none"/><circle cx="756" cy="550" r="22" fill="#24034f" stroke="none"/>`
};
EYES.wow = EYES.open;
const GLOBE = `<g fill="none" stroke="#fff" stroke-width="11"><circle cx="626" cy="808" r="66"/><ellipse cx="626" cy="808" rx="30" ry="66"/><path d="M560 808H692M572 772H680M572 844H680M626 742V874"/></g>`;
const cat = (mood = "open") => `<svg class="cat" viewBox="250 160 752 806" aria-hidden="true"><path fill="#24034f" stroke="light-dark(#24034f,#f6f0ff)" stroke-width="8" d="M262 270Q262 172 360 172H430Q478 172 502 210L540 268H712L750 210Q774 172 822 172H892Q990 172 990 270V650Q990 740 900 815 800 900 660 950 626 962 592 950 450 900 352 815 262 740 262 650Z"/><path fill="#ffb800" d="M292 360V275Q292 202 362 202H432Q462 202 478 226L522 290H380Q328 290 328 348 305 350 292 360Z"/><path fill="#ff7300" d="M960 360V275Q960 202 890 202H820Q790 202 774 226L730 290H872Q924 290 924 348 947 350 960 360Z"/><path fill="#fff" d="M352 348V345Q352 307 390 307H862Q900 307 900 345V348Z"/><circle cx="400" cy="331" r="13" fill="#ff4b3e"/><circle cx="442" cy="331" r="13" fill="#ffb800"/><circle cx="484" cy="331" r="13" fill="#6a14ff"/><rect x="520" y="319" width="350" height="24" rx="12" fill="#b3a0f8"/><path fill="url(#fur)" d="M286 420Q286 370 336 370H916Q966 370 966 420V650Q966 725 885 795 790 875 650 926 626 935 602 926 462 875 367 795 286 725 286 650Z"/><path fill="#fff" d="M383 565Q383 480 435 430 475 400 515 430L560 463Q566 467 575 467H677Q686 467 692 463L737 430Q777 400 817 430 867 480 867 565 867 708 626 708 383 708 383 565Z"/><ellipse cx="450" cy="622" rx="30" ry="18" fill="#ffb3cd"/><ellipse cx="802" cy="622" rx="30" ry="18" fill="#ffb3cd"/><g fill="none" stroke="#24034f" stroke-width="22" stroke-linecap="round" stroke-linejoin="round">${(EYES[mood] || EYES.open).replace('<g class="lid">', '<g class="lid" stroke="none">')}${mood === "wow" ? `<ellipse cx="626" cy="648" rx="22" ry="26" fill="#24034f" stroke="none"/>` : `<path d="M553 605Q555 630 588 630 626 630 626 598 626 630 664 630 697 630 699 605"/>`}</g><path fill="#24034f" d="M601 575Q601 564 615 564H637Q651 564 651 575 651 588 626 606 601 588 601 575Z"/>${GLOBE}</svg>`;

/* The same shield with a job on its front instead of a face. */
const JOBS = {
  install: `<path d="M626 440V690M520 590 626 696 732 590M500 790H752"/>`,
  import: `<path d="M420 620H740M640 510 750 620 640 730M600 450H810V790H600"/>`,
  tabs: `<rect x="410" y="560" width="330" height="230" rx="28"/><path d="M500 470H810Q842 470 842 502V700"/>`,
  capture: `<path d="M420 530H520L560 470H692L732 530H832V780H420Z"/><circle cx="626" cy="650" r="68"/>`,
  pdf: `<path d="M490 440H690L780 530V800H490ZM690 440V530H780M560 620H710M560 710H710"/>`,
  account: `<rect x="460" y="590" width="332" height="210" rx="30"/><path d="M530 590V530A96 96 0 0 1 722 530V590M626 670V720"/>`
};
const badge = id => cat().replace(/<path fill="#fff" d="M383[^>]*>.*<\/svg>/, "") + `<g fill="none" stroke="#fff" stroke-width="42" stroke-linecap="round" stroke-linejoin="round">${JOBS[id]}</g></svg>`;

const MAC = { "Ctrl+Tab": "⌃Tab", "Ctrl+Shift+Tab": "⌃⇧Tab", "Ctrl+Shift+Q": "⌘Q", "Alt+←": "⌘[", "Alt+→": "⌘]", "Alt+Home": "⌘⇧H", "Ctrl+H": "⌘Y", "F11": "⌃⌘F", "F12": "⌥⌘I", "Ctrl": "⌘" };
const keyText = s => device !== "mac" ? s : MAC[s] || s.replace("Ctrl+", "⌘").replace("Shift+", "⇧").replace("Alt+", "⌥");
/* [[Ctrl+F]] is a key, {{Copy}} a button in the app. */
const inline = s => s.replace(/\[\[(.+?)\]\]/g, (_, k) => `<kbd>${keyText(k)}</kbd>`).replace(/\{\{(.+?)\}\}/g, `<b class="ui">$1</b>`);
const RELEASE = window.RELEASE || {}, NOW = { closed: !RELEASE.published, open: !!RELEASE.published, nolinux: !(RELEASE.published && RELEASE.linux && RELEASE.linux.url), noandroid: !(RELEASE.published && RELEASE.android && RELEASE.android.url) };
const plain = s => { const d = new DOMParser().parseFromString(inline(s), "text/html"); d.querySelectorAll("[data-p],[data-if]").forEach(e => { if (e.dataset.p && !e.dataset.p.includes(device) || e.dataset.if && !NOW[e.dataset.if]) e.remove() }); return d.body };

/* Pictures are made from the app's own interface, one for each language and theme. */
const picture = f => {
  const n = f.dataset.shot, phone = n.startsWith("android"), size = phone ? [760, 1560] : n.startsWith("install") ? [1472, 928] : [1600, 1024], fr = el("div", "fr");
  if (phone) f.classList.add("ph");
  ["light", "dark"].forEach(t => { const m = new Image(...size); m.className = t === "light" ? "lt" : "dk"; m.loading = "lazy"; m.alt = f.dataset.alt; m.src = `img/manual/${n}-${lang}-${t}.webp`; fr.append(m) });
  const more = phone ? L(" (ภาพจำลอง)", " (illustration)") : device === "mac" && n !== "install-mac" ? L(" (ภาพจากรุ่น Windows บน Mac ต่างกันเล็กน้อย)", " (from the Windows version; a Mac looks slightly different)") : device === "linux" ? L(" (ภาพจากรุ่น Windows บน Linux ต่างกันเล็กน้อย)", " (from the Windows version; Linux looks slightly different)") : "";
  f.prepend(fr); f.append(el("figcaption", "", f.dataset.alt + more)); return fr;
};

const DEMOS = {
  tour(box) {
    const f = el("figure", "pic"); f.dataset.shot = device === "android" ? "android-main" : "main"; f.dataset.alt = L("แตะตัวเลขบนภาพ หรือแตะรายการด้านล่าง", "Tap a number on the picture, or an item below"); box.className = ""; box.append(f);
    const fr = picture(f), list = el("ol", "spots"), all = [];
    const pick = n => all.forEach(([a, b], i) => [a, b].forEach(x => x.setAttribute("aria-pressed", i === n)));
    TOUR[device].forEach(([x, y, th, en, th2, en2], i) => {
      const p = button("pin", i + 1, () => pick(i)); p.style.left = x + "%"; p.style.top = y + "%"; p.setAttribute("aria-label", L(th, en)); fr.append(p);
      const b = button("", undefined, () => pick(i)), t = el("span"); b.append(el("i", "", i + 1), t); t.append(el("b", "", L(th, en))); const d = el("span"); d.innerHTML = inline(L(th2, en2)); t.append(d);
      const li = el("li"); li.append(b); list.append(li); all.push([p, b]);
    });
    box.append(list); pick(0);
  },
  address(box, say) {
    const i = el("input"), chips = el("div", "chips"); i.type = "text"; i.autocomplete = "off"; i.spellcheck = false; i.setAttribute("aria-label", L("ช่องที่อยู่", "Address bar"));
    // The same idea as desktop/src/address.rs: one word with a dot and an ending is a site.
    const site = t => { if (/^https?:\/\//i.test(t)) return t; if (/[\s@]/.test(t) || /^[?/.]/.test(t)) return ""; const h = t.split(/[/?#]/)[0].replace(/:\d{1,5}$/, ""); return /^localhost$/i.test(h) || /^\d{1,3}(\.\d{1,3}){3}$/.test(h) || /\.[\p{L}\p{M}]{2,}$/u.test(h) ? t : "" };
    const draw = () => { const t = i.value.trim(), s = site(t); say(!t ? L("ลองพิมพ์อะไรก็ได้", "Type anything") : s ? L("เปิดเว็บ ", "Opens the site ") + s : L(`ค้นหาคำว่า “${t}”`, `Searches for “${t}”`)) };
    ["wikipedia.org", L("ข้าวซอยทำยังไง", "how to make khao soi"), "1.5", "192.168.1.1"].forEach(t => chips.append(button("btn", t, () => { i.value = t; draw() })));
    i.oninput = draw; box.append(i, chips); draw();
  },
  capture(box, say) {
    const page = el("div", "long"), acts = el("div", "acts"), all = [];
    page.innerHTML = '<i class="p"></i><i></i><i></i><i class="s"></i><i class="p q"></i><i></i><i></i><i class="s"></i><i></i><i class="s"></i><u></u>';
    const pick = whole => { page.style.setProperty("--n", whole ? 100 : 44); all.forEach((b, i) => b.setAttribute("aria-pressed", !!i === whole)); say(whole ? L("ได้ทุกอย่างตั้งแต่บนสุดถึงท้ายหน้า แม้ส่วนที่ยังไม่ได้เลื่อนไปดู", "You get everything from top to bottom, even the parts you have not scrolled to.") : L("ได้เฉพาะส่วนที่อยู่บนจอตอนนี้", "You get only what is on the screen now.")) };
    all.push(button("btn", L("เฉพาะส่วนที่เห็น", "Visible part"), () => pick(false)), button("btn", L("ทั้งหน้า", "Whole page"), () => pick(true)));
    acts.append(...all); box.append(page, acts); pick(false);
  },
  pdf(box, say) {
    const COLORS = ["#5b16e0", "#d3124f", "#c25400", "#1a7f45", "#1f5fd0"];
    let pages = [1, 2, 3, 4, 5], picked = new Set(), past = [];
    const grid = el("div", "sheets"), acts = el("div", "acts");
    const change = (next, text) => { past.push(pages); pages = next; picked = new Set([...picked].filter(p => pages.includes(p))); draw(); say(text) };
    const step = d => () => { const p = [...picked][0], i = pages.indexOf(p), next = pages.filter(x => x !== p); next.splice(i + d, 0, p); change(next, L("สลับที่แล้ว ในแอพจริงใช้วิธีลาก", "Moved. In the real app you drag it.")) };
    const left = button("btn", L("← เลื่อนไปก่อน", "← Move earlier"), step(-1)), right = button("btn", L("เลื่อนไปหลัง →", "Move later →"), step(1));
    const gone = button("btn", L("ลบหน้า", "Delete"), () => picked.size === pages.length ? say(L("ห้ามลบทุกหน้า ต้องเหลืออย่างน้อย 1 หน้า", "At least one page has to stay.")) : change(pages.filter(p => !picked.has(p)), L("ลบแล้ว ไฟล์เดิมยังอยู่ครบจนกว่าจะบันทึกเป็นไฟล์ใหม่", "Deleted. The original file is untouched.")));
    const undo = button("btn", L("เลิกทำ", "Undo"), () => { pages = past.pop(); draw(); say(L("ย้อนกลับให้แล้ว", "Undone.")) });
    const draw = () => {
      grid.replaceChildren(...pages.map(p => { const b = button("", p, () => { picked.has(p) ? picked.delete(p) : picked.add(p); draw(); grid.children[pages.indexOf(p)].focus() }); b.style.setProperty("--c", COLORS[p - 1]); b.setAttribute("aria-pressed", picked.has(p)); b.setAttribute("aria-label", L("หน้า ", "Page ") + p); return b }));
      const one = picked.size === 1, at = pages.indexOf([...picked][0]); left.disabled = !one || at === 0; right.disabled = !one || at === pages.length - 1; gone.disabled = !picked.size; undo.disabled = !past.length;
    };
    acts.append(left, right, gone, undo); box.append(grid, acts); draw(); say(L("แตะหน้าเพื่อเลือก แล้วลองกดปุ่ม", "Tap a page to select it, then try the buttons."));
  },
  nap(box, say) {
    const LEVELS = [["max", L("ประหยัดที่สุด", "Save the most"), 1], ["balanced", L("สมดุล", "Balanced"), 5], ["off", L("ไม่พักแท็บ", "Never"), Infinity]];
    const TABS = [[L("สูตรข้าวซอย", "Khao soi recipe"), "#5b16e0", L("กำลังดูอยู่", "You are here")], [L("แผนเที่ยวน่าน", "Nan trip"), "#ff7300", ""], [L("ข่าววันนี้", "Today’s news"), "#1a8f4c", ""], [L("เพลงฟังตอนทำงาน", "Music for work"), "#d3124f", L("เล่นเสียงอยู่", "Playing sound")], [L("แบบฟอร์มสมัครงาน", "Job application"), "#1f6feb", L("พิมพ์ค้างไว้", "Text half typed")]];
    let level = 1; const lab = el("label"), text = el("span"), r = el("input"), chips = el("div", "chips"), list = el("ul", "naps"); r.type = "range"; r.min = 0; r.max = 10; r.value = 3; lab.append(text, r);
    const draw = () => {
      const m = +r.value, asleep = m >= LEVELS[level][2]; text.textContent = L(`ไม่ได้แตะแท็บอื่นมา ${m} นาที`, `Other tabs unused for ${m} ${m === 1 ? "minute" : "minutes"}`);
      [...chips.children].forEach((b, i) => b.setAttribute("aria-pressed", i === level));
      list.replaceChildren(...TABS.map(([n, c, why]) => { const z = asleep && !why, li = el("li", z ? "z" : ""); li.style.setProperty("--c", c); li.append(el("b", "", n), el("span", "", why || (z ? L("หลับอยู่", "Asleep") : L("ตื่นอยู่", "Awake")))); return li }));
      say(asleep ? L("2 แท็บหลับแล้ว คืน RAM ให้เครื่อง", "2 tabs are asleep and gave their memory back.") : L("ทุกแท็บยังตื่นอยู่", "Every tab is still awake."));
    };
    LEVELS.forEach(([, n], i) => chips.append(button("btn", n, () => { level = i; draw() }))); r.oninput = draw; box.append(chips, lab, list); draw();
  },
  quiz(box, say) {
    const pool = KEYS.flatMap(g => g.rows).filter(r => r.quiz), ask = el("p"), acts = el("div", "acts"); let last, score = 0, n = 0;
    const next = () => {
      const q = pool.filter(r => r !== last).sort(() => Math.random() - .5)[0]; last = q; ask.textContent = L("อยาก", "You want to: ") + L(q.th, q.en) + L(" กดปุ่มไหน", "");
      const opts = [q, ...pool.filter(r => r !== q).sort(() => Math.random() - .5).slice(0, 2)].sort(() => Math.random() - .5);
      acts.replaceChildren(...opts.map(o => button("btn", keyText(o.k[0]), () => { n++; if (o === q) score++; say((o === q ? L("ถูกต้อง เก่งมาก", "Right, well done") : L("ข้อที่แล้วยังไม่ใช่ คำตอบคือ ", "Not quite. The last answer was ") + keyText(q.k[0])) + L(`  ได้ ${score} จาก ${n}`, `  Score ${score} of ${n}`)); next(); acts.firstChild.focus({ preventScroll: true }) })));
    };
    box.append(ask, acts); next(); say(L("เลือกคำตอบได้เลย", "Pick an answer"));
  }
};
const TITLES = { address: ["ลองเล่น: พิมพ์แล้วไปไหน", "Try it: where will it go?"], capture: ["ลองเล่น: เล็งกรอบภาพ", "Try it: frame the page"], pdf: ["ลองเล่น: จัดหน้า PDF", "Try it: arrange a PDF"], nap: ["ลองเล่น: แท็บไหนจะหลับ", "Try it: which tabs fall asleep?"], quiz: ["เกมทายปุ่มลัด", "Shortcut quiz"] };

const keyTable = box => KEYS.forEach(g => {
  const w = el("div", "wide"), t = el("table"), h = el("tr"); h.append(el("th", "", L(g.th, g.en)), el("th", "", L("ปุ่ม", "Keys"))); t.append(h);
  g.rows.forEach(r => { const tr = el("tr"), k = el("td"); r.k.forEach(x => k.append(el("kbd", "", keyText(x)))); tr.append(el("td", "", L(r.th, r.en[0].toUpperCase() + r.en.slice(1))), k); t.append(tr) }); w.append(t); box.append(w);
});

const drawNav = () => {
  $("nav").replaceChildren(...GROUPS.flatMap(g => [el("h2", "", L(g.th, g.en)), ...PAGES.filter(p => p.g === g.id).flatMap(p => { const n = PAGES.indexOf(p), a = el("a"); a.href = "#" + p.id; const t = el("span", "tick" + (read.has(p.id) ? " y" : ""), read.has(p.id) ? "" : n || ""); if (!n) t.innerHTML = cat("happy"); if (read.has(p.id)) { t.setAttribute("role", "img"); t.setAttribute("aria-label", L("อ่านแล้ว", "Read")) } a.append(t, el("span", "", T(p).t)); if (p !== page) return a; a.setAttribute("aria-current", "page"); return [a, ...(n ? [...$("page").querySelectorAll("h2")].map((h, i) => { const x = el("a", "sub", `${n}.${i + 1} ${h.textContent}`); x.href = "#" + h.id; return x }) : [])] })]));
  const n = read.size, all = TOTAL, d = el("div"), b = el("div", "bar"), i = el("i"); i.style.width = n / all * 100 + "%"; b.append(i);
  d.append(el("span", "", n === all ? L("อ่านครบทุกบทแล้ว เก่งมาก", "Every page read. Well done!") : L(`อ่านแล้ว ${n} จาก ${all} บท`, `${n} of ${all} pages read`)), b); $("score").innerHTML = cat(n === all ? "happy" : n ? "open" : "sleep"); $("score").append(d);
};
const done = id => { if (read.has(id) || id === PAGES[0].id) return; read.add(id); store("manualRead", [...read].join(",")); drawNav(); if (read.size === TOTAL) party() };
const party = () => { if ($("page").querySelector(".party")) return; const b = el("div", "party"); b.innerHTML = cat("happy"); b.append(el("b", "", L("อ่านครบทุกบทแล้ว", "You have read every page")), el("p", "", L("น้อง IngUn ภูมิใจในตัวคุณ ไปท่องเว็บกันเถอะ", "The IngUn cat is proud of you. Time to explore the web."))); $("page").querySelector(".next").before(b) };

let watch;
const render = (scroll = true) => {
  const [id, part] = decodeURIComponent(location.hash.slice(1)).split("/"); page = PAGES.find(p => p.id === id) || PAGES[0];
  const p = T(page), at = PAGES.indexOf(page), main = $("page"), body = el("div"), home = at === 0;
  root.lang = lang; document.title = (home ? "" : p.t + " | ") + L("คู่มือใช้งาน IngUn Browser", "IngUn Browser user guide");
  if (home) { const h = el("div", "hello"), t = el("div"), go = el("a", "btn", L("เริ่มจากติดตั้งแอพ", "Start with installing")); go.href = "#install"; t.append(el("h1", "", p.h), el("p", "sum", p.s), go); h.innerHTML = cat("happy"); h.prepend(t); body.append(h) }
  else { const g = GROUPS.find(g => g.id === page.g), h = el("div", "top"), t = el("div"); t.append(el("p", "crumb", L("บทที่ ", "Chapter ") + at + " / " + L(g.th, g.en)), el("h1", "", p.t), el("p", "sum", p.s)); h.innerHTML = cat(page.mood); h.prepend(t); body.append(h) }
  const dev = el("div", "dev"); dev.setAttribute("role", "group"); dev.setAttribute("aria-label", L("อุปกรณ์ของคุณ", "Your device"));
  DEVICES.forEach(([k, n]) => { const b = button("", n, () => { device = k; store("manualDevice", k); const y = scrollY; render(false); scrollTo(0, y); $("page").querySelector('.dev [aria-pressed="true"]').focus({ preventScroll: true }) }); b.setAttribute("aria-pressed", k === device); dev.append(b) });
  const text = plain(p.b); if (home) { dev.style.marginTop = "24px" } body.append(dev, ...text.childNodes);
  body.querySelectorAll("h2").forEach((h, i) => h.id = page.id + "/" + (i + 1));
  body.querySelectorAll(".tip,.warn").forEach(t => { const d = el("div"); d.append(...t.childNodes); t.innerHTML = cat(t.dataset.mood || (t.className === "tip" ? "wink" : "wow")); t.append(d) });
  body.querySelectorAll("[data-shot]").forEach(picture);
  body.querySelectorAll("[data-keys]").forEach(keyTable);
  body.querySelectorAll("[data-demo]").forEach(b => { const k = b.dataset.demo; b.className = "demo"; let say = () => {}, out; if (TITLES[k]) { const h = el("div", "h"); h.innerHTML = cat("wink"); h.append(el("span", "", L(...TITLES[k]))); b.append(h); out = el("p", "say"); out.setAttribute("aria-live", "polite"); say = s => out.textContent = s } DEMOS[k](b, say); if (out) b.append(out) });
  body.querySelectorAll(".pic img").forEach(m => { if (m.closest("[data-demo]")) return; const a = el("a", m.className); a.href = m.src; a.target = "_blank"; a.rel = "noopener"; a.setAttribute("aria-label", L("เปิดภาพขนาดเต็ม: ", "Open full-size picture: ") + m.alt); m.className = ""; m.replaceWith(a); a.append(m) });
  body.querySelectorAll("[data-cards]").forEach(c => { c.className = "cards"; c.dataset.cards.split(" ").forEach((id, i) => { const q = PAGES.find(x => x.id === id), a = el("a"), s = el("span"); a.href = "#" + id; a.style.setProperty("--k", ["var(--skysoft)", "var(--mintsoft)", "var(--greensoft)"][i % 3]); a.innerHTML = badge(id); s.append(el("b", "", T(q).t), el("small", "", T(q).s)); a.append(s); c.append(a) }) });
  const nx = el("div", "next"); [[at - 1, L("ก่อนหน้า", "Previous")], [at + 1, L("บทต่อไป", "Next")]].forEach(([i, l]) => { const q = PAGES[i] || (i > 0 && PAGES[0]); if (!q) return; const a = el("a"); a.href = "#" + q.id; a.append(el("small", "", PAGES[i] ? l : L("จบแล้ว", "The end")), document.createTextNode(PAGES[i] ? T(q).t : L("กลับหน้าแรกของคู่มือ", "Back to the first page"))); nx.append(a) }); body.append(nx);
  main.replaceChildren(...body.childNodes);
  $("skip").textContent = L("ข้ามไปเนื้อหา", "Skip to content"); $("here").textContent = L("คู่มือใช้งาน", "User guide"); $("get").textContent = NOW.open ? L("ดาวน์โหลดแอพ", "Download the app") : L("ดูหน้าดาวน์โหลด", "See the download page");
  $("lang").textContent = L("English", "ไทย"); $("lang").lang = L("en", "th"); $("q").placeholder = L("ค้นหาในคู่มือ", "Search the guide"); $("q").setAttribute("aria-label", $("q").placeholder); $("menu").textContent = L("สารบัญ", "Contents");
  themeButton(); drawNav(); if (read.size === TOTAL) party();
  watch?.disconnect(); watch = new IntersectionObserver(e => { if (e.some(x => x.isIntersecting)) done(page.id) }); watch.observe(nx);
  if (scroll) { const h = part && document.getElementById(page.id + "/" + part); h ? h.scrollIntoView() : scrollTo(0, 0) }
};
const open = v => { $("side").classList.toggle("open", v); $("menu").setAttribute("aria-expanded", v) };
$("skip").onclick = e => { e.preventDefault(); $("page").focus() };
$("menu").onclick = () => { $("q").value = ""; find(); open(!$("side").classList.contains("open")) };
const find = () => {
  const q = $("q").value.trim().toLowerCase(); $("nav").hidden = $("score").hidden = !!q; $("hits").hidden = !q; if (!q) return;
  const words = q.split(/\s+/), out = [];
  PAGES.forEach(p => {
    const parts = [[p.id, T(p).t, T(p).t + " " + T(p).s + " "]]; let n = 0;
    for (const e of plain(T(p).b).children) { if (e.tagName === "H2") parts.push([p.id + "/" + ++n, T(p).t + ": " + e.textContent, e.textContent + " "]); else if (e.dataset.keys !== undefined) KEYS.forEach(g => g.rows.forEach(r => parts.at(-1)[2] += L(r.th, r.en) + " " + r.k.map(keyText).join(" ") + ", ")); else parts.at(-1)[2] += [...e.querySelectorAll("li,summary,p,td")].map(x => x.textContent).join(" ") + (e.children.length && e.querySelector("li,summary,p,td") ? " " : e.textContent + " ") }
    parts.forEach(([id, t, s]) => { const low = (t + " " + s).toLowerCase(); if (words.every(w => low.includes(w))) out.push([words.every(w => t.toLowerCase().includes(w)) ? 0 : 1, id, t, s.replace(/\s+/g, " ")]) });
  });
  out.sort((a, b) => a[0] - b[0]);
  $("hits").replaceChildren(...out.slice(0, 12).map(([, id, t, s]) => {
    const a = el("a"), m = el("small"), i = Math.max(0, s.toLowerCase().indexOf(words[0])), from = Math.max(0, i - 24); a.href = "#" + id; a.append(el("b", "", t));
    if (s.toLowerCase().includes(words[0])) m.append((from ? "…" : "") + s.slice(from, i).replace(/^[\u0e31\u0e33-\u0e3a\u0e47-\u0e4e]+/, ""), el("mark", "", s.slice(i, i + words[0].length)), s.slice(i + words[0].length, i + 60) + "…"); a.append(m); return a;
  }));
  if (!out.length) { const d = el("div", "none"); d.innerHTML = cat("look"); d.append(el("p", "", L("ไม่เจอคำนี้ ลองใช้คำที่สั้นลง", "Nothing found. Try a shorter word."))); $("hits").append(d) }
};
$("q").oninput = () => { find(); open(!!$("q").value.trim()) };
$("side").addEventListener("click", e => { if (e.target.closest("a")) { open(false); $("q").value = ""; find() } });
addEventListener("keydown", e => { if (e.key === "Escape") open(false); if (e.key === "/" && !/INPUT|TEXTAREA/.test(document.activeElement.tagName)) { e.preventDefault(); $("q").focus() } });
const dark = () => root.dataset.theme ? root.dataset.theme === "dark" : matchMedia("(prefers-color-scheme:dark)").matches;
const themeButton = () => { $("theme").innerHTML = dark() ? '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.600 5.600 7 7M17 17l1.400 1.400M5.600 18.400 7 17M17 7l1.400-1.400"/></svg>' : '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.500A8.500 8.500 0 0 1 9.500 4 8.500 8.500 0 1 0 20 14.500z"/></svg>'; $("theme").setAttribute("aria-label", dark() ? L("ใช้โทนสว่าง", "Use the light theme") : L("ใช้โทนมืด", "Use the dark theme")) };
$("theme").onclick = () => { root.dataset.theme = dark() ? "light" : "dark"; store("theme", root.dataset.theme); themeButton() };
matchMedia("(prefers-color-scheme:dark)").addEventListener("change", themeButton);
$("lang").onclick = () => { lang = L("en", "th"); store("lang", lang); find(); render(false) };
addEventListener("hashchange", () => { render(); $("page").focus({ preventScroll: true }) });
render();
}
