(()=>{const shown=e=>{const r=e.getBoundingClientRect();return r.width>20&&r.height>8&&getComputedStyle(e).visibility!=='hidden'};
const field=q=>[...document.querySelectorAll(q)].slice(0,40).some(shown);
const seen=document.body?document.body.innerText.length:0;
// Fake "I am not a robot" pages are short, and hide the steps until the visitor clicks.
const all=seen<2500&&document.body?document.body.innerHTML.slice(0,300000).replace(/<[^>]*>|&\w+;/g,' '):'';
const run=/(win(dows)?|⊞)(\s*(key|logo|button|ปุ่ม))*[^a-z0-9]{0,12}(\+|and|และ)\s*["'“‘]?R\b/i.test(all)||/(open|เปิด)\s+["'“‘]?(terminal|powershell)/i.test(all);
const paste=/(ctrl|control|command|cmd|⌘)[^a-z0-9]{0,8}(\+|and|และ)?\s*["'“‘]?V\b/i.test(all);
const human=/captcha|robot|human|verif|cloudflare|ยืนยันตัวตน|บอท/i.test(document.title+all);
return JSON.stringify({url:location.href,title:document.title.slice(0,300),password:field('input[type=password]'),
card:field('input[autocomplete~="cc-number"],input[name*="cardnumber" i],input[name*="card_number" i],input[id*="cardnumber" i]'),command:run&&paste&&human})})()
