(origin,user,secret)=>{if(location.origin!==origin)return;
const shown=e=>e.offsetWidth>0&&!e.disabled&&!e.readOnly,all=(r,s)=>[...r.querySelectorAll(s)].filter(shown);
const put=(e,v)=>{e.focus();Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(e,v);
for(const n of ['input','change'])e.dispatchEvent(new Event(n,{bubbles:true}))};
const s=all(document,'input[type=password]').sort((a,b)=>(a.autocomplete==='new-password')-(b.autocomplete==='new-password'))[0];
const names=all(s&&s.form||document,'input[autocomplete~="username"],input[type=email],input[type=text],input[type=tel],input:not([type])');
const n=s?names.filter(e=>e.compareDocumentPosition(s)&4).pop():names.find(e=>/username|email|login/.test(e.autocomplete+e.type+e.name+e.id));
if(n&&user)put(n,user);if(s)put(s,secret)}
