(()=>{const shown=e=>{const r=e.getBoundingClientRect();return r.width>20&&r.height>8&&getComputedStyle(e).visibility!=='hidden'};
const field=q=>[...document.querySelectorAll(q)].slice(0,40).some(shown);
const seen=document.body?document.body.innerText.length:0;
// Fake "I am not a robot" pages are short, and hide the steps until the visitor clicks.
const all=seen<2500&&document.body?document.body.innerHTML.slice(0,300000).replace(/<[^>]*>|&\w+;/g,' '):'';
const run=/(win(dows)?|⊞)(\s*(key|logo|button|ปุ่ม))*[^a-z0-9]{0,12}(\+|and|และ)\s*["'“‘]?R\b/i.test(all)||/(open|เปิด)\s+["'“‘]?(terminal|powershell)/i.test(all);
const paste=/(ctrl|control|command|cmd|⌘)[^a-z0-9]{0,8}(\+|and|และ)?\s*["'“‘]?V\b/i.test(all);
const human=/captcha|robot|human|verif|cloudflare|ยืนยันตัวตน|บอท/i.test(document.title+all);
// Gambling sites name their games and what they offer in the title and in the description for search engines.
// News about them, searches for them and sites where anybody can write do that too.
const say=s=>document.querySelector(s)?.content||'';
const about=[document.title,say('meta[name=description]'),say('meta[property="og:title"]'),say('meta[property="og:description"]')].join(' ').slice(0,3000);
const kinds=(text,words)=>new Set(text.match(words)).size;
const games=/พนัน|คาสิโน|บาคาร่า|สล็อต|แทงบอล|แทงหวย|หวยออนไลน์|เดิมพัน|ยิงปลา|เสือมังกร|ไฮโล|รูเล็ต/g;
const offers=/สมัคร|เครดิตฟรี|ฝาก\s?-?\s?ถอน|เว็บตรง|เอเย่นต์|ทางเข้า|โบนัส|แตกง่าย|ไม่มีขั้นต่ำ/g;
let asked=location.search;
try{asked=decodeURIComponent(asked)}catch{}
const other=/ข่าว|ตำรวจ|จับกุม|ทลาย|ผิดกฎหมาย|เลิกพนัน/.test(about)||kinds(asked,games)>0||
/(^|\.)(google|youtube|facebook|instagram|tiktok|twitter|x|bing|yahoo|duckduckgo|reddit|pantip|blockdit|wikipedia|github|line|apple|microsoft)\.[a-z.]{2,6}$/.test(location.hostname);
const sells=(text,least)=>{const g=kinds(text,games),o=kinds(text,offers);return g>0&&o>0&&g+o>=least};
// A name such as "word888" is a sign too, so there the words of the page itself count.
const gambling=!other&&(say('meta[property="og:type"]')!=='article'&&sells(about,3)||/(^|\.)[a-z-]{3,}\d{3}\.[a-z.]+$/.test(location.hostname)&&sells(about+(document.body?document.body.innerText.slice(0,20000):''),3));
return JSON.stringify({url:location.href,gambling,title:document.title.slice(0,300),password:field('input[type=password]'),
card:field('input[autocomplete~="cc-number"],input[name*="cardnumber" i],input[name*="card_number" i],input[id*="cardnumber" i]'),command:run&&paste&&human})})()
