/* Scriptora – preferințe de interfață, aranjarea panourilor, scurtături */
const PANELS=[['ref','Referință'],['ctl','Control'],['brw','Versete (Browser)'],['rel','Versete înrudite'],['mon','Monitor'],['thm','Teme și fundaluri'],['srch','Căutare'],['hist','Istoric'],['prog','Program'],['txt','Cântări și anunțuri'],['auto','AutoPlay']];
const GROW={ref:1,brw:1,thm:1,prog:1,txt:1};
/* id, nume, scurtătura implicită, eticheta butonului din panoul Control */
const ACTS=[['focusSearch','Focalizează bara de căutare','Ctrl+K'],['search','Caută referința (în bara de căutare)','Enter'],['show','Afișează (proiectează) selecția','Ctrl+Enter','▶ Proiectează','go'],['hide','Anulează prezentarea (ascunde)','Escape','■ Ascunde','stop'],
 ['prev','Verset anterior','ArrowUp','▲ Anterior'],['next','Verset următor','ArrowDown','▼ Următor'],['prevChap','Capitol anterior','PageUp','‹ Capitol'],['nextChap','Capitol următor','PageDown','Capitol ›'],
 ['extUp','Selectează și versetul de deasupra','Shift+ArrowUp'],['extDown','Selectează și versetul următor','Shift+ArrowDown'],
 ['freeze','Freeze','F6','❄ Freeze'],['resync','Resincronizare proiecție','F5','⟳ Resync'],['settings','Deschide / închide setările','F10'],
 ['read','Citire împreună','F7','📖 Citire'],['mem','Mod memorare (ascunde cuvinte)','F8','🧠 Memorare'],['progPrev','Programul: elementul anterior','Ctrl+ArrowUp','⏮ Program'],['progNext','Programul: elementul următor','Ctrl+ArrowDown','Program ⏭'],
 ['autoplay','AutoPlay: pornește / oprește','F9','▶ Play'],['addProg','Adaugă selecția în program','Ctrl+D','+ Program'],['clock','Ecran: ceas','','🕒 Ceas'],['black','Ecran: negru','Ctrl+B','⬛ Negru'],
 ['live','Pornește / oprește fereastra de proiecție','','⛶ Proiecție'],['editor','Editor vizual','Ctrl+E','✥ Editor'],['palette','Paleta de comenzi','Ctrl+P'],['undo','Anulează schimbarea de setări','Ctrl+Z'],['redo','Refă schimbarea de setări','Ctrl+Shift+Z']];
const ACT=ACTS.map(a=>[a[0],a[1]]);
var dp=(col,o,h=0,half=0)=>({col,o,h,vis:1,half});
const DEF_UI={theme:'noapte',custom:null,bgTarget:'main',accent:'',radius:14,gap:10,fs:14,ff:'',dens:'1',headStyle:'gradient',shadow:true,anim:'full',autoProject:false,autoLive:true,navMode:'ifVisible',clickProject:true,autoFocus:true,suggest:true,pageLen:0,eco:true,showNext:true,showWords:true,
 btns:['prev','next','freeze','hide','show','read','mem'],btnSize:'m',macros:[],
 kb:Object.fromEntries(ACTS.map(a=>[a[0],a[2]])),
 layout:{cols:[240,0,470,280],p:{ref:dp(0,0),ctl:dp(0,10),brw:dp(1,0),rel:dp(1,10,160),mon:dp(2,0),thm:dp(2,10),srch:dp(2,20,240,1),hist:dp(2,30,240,1),prog:dp(3,0),txt:dp(3,10),auto:dp(3,20)}}};
function mergeUI(u){u=u||{};const L=u.layout||{};
 return{...DEF_UI,...u,kb:{...DEF_UI.kb,...(u.kb||{})},layout:{cols:(L.cols&&L.cols.length===4?L.cols:DEF_UI.layout.cols).slice(),
  p:{...(L.p||{}),...Object.fromEntries(PANELS.map(([id])=>[id,{...DEF_UI.layout.p[id],...((L.p||{})[id]||{})}]))}}}}
let UI=mergeUI({}),uiTimer=0,kbNote='',capA=null;
/* Filele se desenează doar când se văd; altfel sunt doar marcate */
const REDRAW=[],PEL={};
var drawTab=r=>{if(r.dirty){r.dirty=false;r.h.textContent='';r.h.append(r.fn());r.h.querySelectorAll('.mediaSel').forEach(fillMediaSel);bindS(r.h);applyVals(r.h)}};
var drawAll=()=>REDRAW.forEach(drawTab);
var drawVisible=()=>{if(document.body.classList.contains('open'))REDRAW.forEach(r=>{const p=r.h.closest('.pane');if(p&&(p.classList.contains('on')||p.classList.contains('searching')))drawTab(r)})};
PANELS.forEach(([id])=>{PEL[id]=$('#p-'+id)});
var redrawAll=()=>{REDRAW.forEach(r=>{r.dirty=true});drawVisible()};
var softRedraw=()=>{const a=document.activeElement;REDRAW.forEach(r=>{r.dirty=true});if(!(a&&a.closest('#panes')&&a.matches('input,select,textarea')))drawVisible()};
function saveUI(){clearTimeout(uiTimer);uiTimer=setTimeout(()=>{uiTimer=0;setS({ui:JSON.parse(JSON.stringify(UI))})},200)}
var pretty=c=>c?String(c).replace('ArrowUp','↑').replace('ArrowDown','↓').replace('ArrowLeft','←').replace('ArrowRight','→').replace('Escape','Esc'):'—';
function combo(e){const k=e.key;if(['Control','Shift','Alt','Meta'].includes(k))return '';
 return[e.ctrlKey&&'Ctrl',e.altKey&&'Alt',e.metaKey&&'Meta',e.shiftKey&&'Shift',k===' '?'Space':k.length===1?k.toUpperCase():k].filter(Boolean).join('+')}
let lsk='';
function groupsOf(){const L=UI.layout;return[0,1,2,3].map(c=>PANELS.map(p=>p[0]).filter(id=>L.p[id].col===c&&L.p[id].vis).sort((a,b)=>L.p[a].o-L.p[b].o))}
function applyLayout(){const L=UI.layout,G=groupsOf(),sk=JSON.stringify([G,G.map(g=>g.map(id=>L.p[id].half))]);
 if(sk!==lsk){lsk=sk;[0,1,2,3].forEach(c=>{$('#s'+c).textContent=''});$('#pool').textContent='';
  PANELS.forEach(([id])=>{if(!L.p[id].vis)$('#pool').append(PEL[id])});
  G.forEach((ids,c)=>{const s=$('#s'+c);for(let i=0;i<ids.length;i++){const a=ids[i],b=ids[i+1];
   if(b&&L.p[a].half&&L.p[b].half){const pr=mk('div','pair');pr.dataset.a=a;pr.dataset.b=b;pr.append(PEL[a],PEL[b]);s.append(pr);i++}else s.append(PEL[a])}})}
 PANELS.forEach(([id])=>{const P=L.p[id],el=PEL[id],ip=el.parentElement.classList.contains('pair');
  el.style.height=ip?'100%':P.h?P.h+'px':'';el.style.flex=!ip&&P.h?'none':'';el.classList.toggle('grow',!ip&&!P.h&&!!GROW[id])});
 document.querySelectorAll('.pair').forEach(pr=>{pr.style.height=(Math.max(L.p[pr.dataset.a].h,L.p[pr.dataset.b].h)||260)+'px'});
 [0,1,2,3].forEach(c=>{$('#s'+c).style.display=G[c].length?'flex':'none'});
 const used=G.map(g=>g.length>0),fx=used[1]?1:used.indexOf(true);
 $('#app').style.gridTemplateColumns=[0,1,2,3].filter(i=>used[i]).map(i=>i===fx?'minmax(260px,1fr)':L.cols[i]+'px').join(' ')}
function updateHint(){const k=UI.kb;$('#hint').textContent=[pretty(k.search)+' caută',pretty(k.show)+' afișează',pretty(k.prev)+'/'+pretty(k.next)+' verset',pretty(k.hide)+' ascunde',pretty(k.settings)+' setări'].join(' · ')+' · '+pretty(k.palette)+' toate comenzile'}
function applyAll(){applyTheme();applyLayout();updateHint();renderCtl();document.body.dataset.anim=UI.anim;document.body.classList.toggle('nonext',!UI.showNext);document.body.classList.toggle('nowords',!UI.showWords);setPreview()}
function reg(fn){const h=mk('div');REDRAW.push({h,fn,dirty:true});return h}
function uc(l,t,k,o){const lab=mk('label','scard');lab.append(mk('span','',l));let e;
 if(t==='select'){e=mk('select');o.forEach(([v,x])=>{const op=mk('option','',x);op.value=v;e.append(op)});e.value=UI[k];
  const f=()=>{UI[k]=e.value;applyAll();saveUI()};e.addEventListener('change',f);lab.append(e);return lab}
 if(t==='check'){e=mk('input','sw');e.type='checkbox';e.checked=!!UI[k];
  const f=()=>{UI[k]=e.checked;applyAll();saveUI()};e.addEventListener('change',f);lab.append(e);return lab}
 if(t==='range'){const w=mk('div','rng-wrap'),p=mk('span','val-pill',fmtUnit(k,UI[k]));e=mk('input');e.type='range';e.min=o[0];e.max=o[1];e.step=o[2]||1;e.value=UI[k];
  const f=()=>{UI[k]=Number(e.value);p.textContent=fmtUnit(k,e.value);applyAll();saveUI()};e.addEventListener('input',f);w.append(e,p);lab.append(w);return lab}
 e=mk('input');e.type=t;e.value=UI[k];
 const f=()=>{UI[k]=e.value;applyAll();saveUI()};e.addEventListener('input',f);lab.append(e);return lab}
