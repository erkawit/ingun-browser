say=>{const shown=e=>e.offsetWidth>0;
const secrets=new Set;let told=false,last='';
const look=()=>{if(!told&&[...document.querySelectorAll('input[type=password]')].some(shown)){told=true;say({k:'field'})}};
addEventListener('load',()=>setTimeout(look,300));
addEventListener('focusin',()=>setTimeout(look),true);
addEventListener('input',e=>{const t=e.composedPath()[0];if(t.type==='password')secrets.add(t)},true);
const NAMES='input[autocomplete~="username"],input[type=email],input[type=text],input[type=tel],input:not([type])';
const names=r=>[...r.querySelectorAll(NAMES)].filter(e=>e.value&&!secrets.has(e));
const send=()=>{const f=[...secrets].filter(e=>e.isConnected&&e.value);
if(!f.length){const n=names(document).filter(e=>/username|email/.test(e.autocomplete+e.type+e.name)&&shown(e))[0];
if(n)say({k:'user',user:n.value.slice(0,300)});return}
const s=f.length>1&&f[f.length-1].value===f[f.length-2].value?f[f.length-1]:f[0];
const before=names(s.form||document).filter(e=>e.compareDocumentPosition(s)&4);
const n=before.filter(shown).pop()||before.pop();
const o={k:'login',user:n?n.value.slice(0,300):'',secret:s.value.slice(0,1000)},key=o.user+'\n'+o.secret;
if(key!==last){last=key;say(o)}};
addEventListener('submit',e=>e.isTrusted&&send(),true);
addEventListener('click',e=>{if(e.isTrusted&&e.composedPath().some(n=>n.matches&&n.matches('button,[type=submit],[role=button]')))send()},true);
addEventListener('keydown',e=>{if(e.isTrusted&&e.key==='Enter'&&e.composedPath()[0].tagName==='INPUT')send()},true)}
