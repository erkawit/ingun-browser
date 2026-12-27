say=>{const seen=new Set,PLAYLIST=/\.(m3u8|mpd)$/i;
const path=u=>{try{return new URL(u).pathname}catch{return ''}};
const tell=url=>{if(seen.size<40&&/^https?:/.test(url)&&url.length<8000&&!seen.has(url)){seen.add(url);say({k:'media',url,page:location.href.slice(0,2000)})}};
const look=e=>{const m=e.composedPath()[0];if(m instanceof HTMLMediaElement){if(m.mediaKeys)locked();else tell(m.currentSrc)}};
let told=false;const locked=()=>{if(!told){told=true;say({k:'media',locked:true})}};
for(const n of ['loadstart','loadedmetadata','play'])addEventListener(n,look,true);
addEventListener('encrypted',locked,true);
try{new PerformanceObserver(l=>{for(const e of l.getEntries())if(PLAYLIST.test(path(e.name))||e.initiatorType==='video'||e.initiatorType==='audio')tell(e.name)}).observe({type:'resource',buffered:true})}catch{}}
