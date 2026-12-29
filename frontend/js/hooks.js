/* Scriptora – baza pluginurilor, comună panoului, proiecției și paginilor de telefon: filtre, evenimente, înlocuirea funcțiilor, încărcare.
   Ghidul pentru autori: docs/plugins.md */
const PLUG={list:[],safe:false,reason:'',dir:'',err:{},onError:null};
const FILTERS={},EVENTS={};
function plugErr(id,e){PLUG.err[id]=(e&&e.message)||String(e);console.error('[plugin '+id+']',e);if(PLUG.onError)PLUG.onError(id,PLUG.err[id])}
/* Un filtru primește o valoare și poate întoarce alta; dacă un plugin greșește, se merge mai departe cu valoarea de dinainte */
function applyFilter(name,v,...a){for(const f of FILTERS[name]||[])try{const r=f.fn(v,...a);if(r!==undefined)v=r}catch(e){plugErr(f.id,e)}return v}
async function applyFilterAsync(name,v,...a){for(const f of FILTERS[name]||[])try{const r=await f.fn(v,...a);if(r!==undefined)v=r}catch(e){plugErr(f.id,e)}return v}
function emit(name,...a){for(const f of EVENTS[name]||[])try{const r=f.fn(...a);if(r&&r.catch)r.catch(e=>plugErr(f.id,e))}catch(e){plugErr(f.id,e)}}
/* un eveniment doar pentru pluginul numit */
function emitTo(id,name,...a){for(const f of EVENTS[name]||[])if(f.id===id)try{const r=f.fn(...a);if(r&&r.catch)r.catch(e=>plugErr(id,e))}catch(e){plugErr(id,e)}}
const optDefaults=m=>Object.fromEntries((Array.isArray(m.settings)?m.settings:[]).filter(i=>i&&i.key&&'default'in i).map(i=>[i.key,i.default]));
/* Partea comună a obiectului „app” pe care îl primește un plugin. `settings()` întoarce setările Scriptora din pagina respectivă. */
/* ca Object.assign, dar păstrează getterii: app.texts, app.screen, app.state trebuie să fie mereu cele de acum, nu cele de la pornirea pluginului */
const withGet=(a,b)=>Object.defineProperties(a,Object.getOwnPropertyDescriptors(b));
function plugBase(p,settings){const id=p.id,m=p.manifest;return{
 id,manifest:m,url:f=>'/plugins/'+id+'/'+f,
 options:()=>({...optDefaults(m),...((settings().plug||{})[id]||{})}),
 on(n,fn){(EVENTS[n]=EVENTS[n]||[]).push({id,fn})},
 filter(n,fn){(FILTERS[n]=FILTERS[n]||[]).push({id,fn})},
 /* înlocuiește orice funcție globală a paginii: fn(original, ...argumente) */
 wrap(n,fn){const o=globalThis[n];if(typeof o!=='function')throw new Error('Nu există funcția „'+n+'”');globalThis[n]=function(...a){let done=false,r;try{return fn((...b)=>{done=true;return r=o.apply(this,b)},...a)}catch(e){plugErr(id,e);return done?r:o.apply(this,a)}}},
 css(t){const s=document.createElement('style');s.dataset.plugin=id;s.textContent=t;document.head.append(s);return s},
 link(f){const l=document.createElement('link');l.rel='stylesheet';l.href='/plugins/'+id+'/'+f+'?v='+m.version;l.dataset.plugin=id;document.head.append(l);return new Promise(r=>{l.onload=l.onerror=r})},
 onOptions(fn){let k=JSON.stringify(this.options());this.on('settings',()=>{const o=this.options(),n=JSON.stringify(o);if(n!==k){k=n;fn(o)}})},
 async load(){const r=await(await fetch('/api/plugins/data?id='+id)).json();return r.data??null},
 async save(v){const r=await(await fetch('/api/plugins/data?id='+id,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({data:v})})).json();if(!r.ok)throw new Error(r.error)},
}}
/* Pornește un plugin; unul stricat sau blocat nu îi oprește pe ceilalți */
async function plugStart(p,app,js,css){try{if(css)await app.link(css);if(!js)return;
  const wait8=new Promise((_,no)=>setTimeout(()=>no(new Error('nu a pornit în 8 secunde')),8000)),run=(async()=>{const x=await import('/plugins/'+p.id+'/'+js+'?v='+p.manifest.version),f=x.default||x.activate;if(typeof f!=='function')throw new Error(js+' trebuie să aibă „export default function(app){…}”');await f(app)})();
  await Promise.race([run,wait8])}catch(e){plugErr(p.id,e)}}
addEventListener('error',e=>{const m=/\/plugins\/([a-z0-9-]+)\//.exec(e.filename||'');if(m)plugErr(m[1],e.error||e.message)});
addEventListener('unhandledrejection',e=>{const m=/\/plugins\/([a-z0-9-]+)\//.exec((e.reason&&e.reason.stack)||'');if(m)plugErr(m[1],e.reason)});
async function plugList(){try{const r=await(await fetch('/api/plugins')).json();if(r.ok)Object.assign(PLUG,{list:r.plugins,safe:r.safe,reason:r.reason||'',dir:r.dir||''})}catch(e){}return PLUG.safe?[]:PLUG.list.filter(p=>p.enabled)}
