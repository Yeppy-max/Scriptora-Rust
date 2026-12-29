/* Scriptora – acțiuni, scurtături și butoanele panoului Control (alese și ordonate de utilizator) */
var idle=m=>{setS({idleMode:m});if(last.visible)hide()};
/* Proiecția se deschide pe proiector (ecranul al doilea). Fără proiector: o fereastră mai mică, în colțul din dreapta jos, ca să nu acopere panoul.
   Browserul poate cere voie să afle ecranele; nu așteptăm la nesfârșit răspunsul. */
async function projector(){const s=screen,small=()=>{const w=Math.round(Math.min(1280,Math.max(480,s.availWidth*.5))),h=Math.round(w*9/16);return{x:(s.availLeft||0)+s.availWidth-w-16,y:(s.availTop||0)+s.availHeight-h-48,w,h,full:false}};
 try{if(!window.getScreenDetails||!s.isExtended)return small();const d=await Promise.race([getScreenDetails(),new Promise((_,no)=>setTimeout(no,6000))]),p=d.screens.find(x=>x!==d.currentScreen&&!x.isPrimary)||d.screens.find(x=>x!==d.currentScreen);
  return p?{x:p.left,y:p.top,w:p.width,h:p.height,full:true}:small()}catch(e){say('Mută fereastra pe proiector, apoi dublu click pe ea pentru tot ecranul');return small()}}
/* LIVE: câte ferestre de proiecție sunt deschise acum (spune motorul); butonul „Proiecție” o deschide sau o închide */
let LIVE=0,liveAt=0;
function onLiveCount(n){LIVE=n;if(n)liveAt=0;$('#bLive').classList.toggle('on-btn',n>0)}
async function openLive(only){if(HOST&&HOST.live){only&&HOST.show?HOST.show():HOST.live();return}
 if(INFO.canWindow&&LIVE&&!only){const c=await postJson('/api/window',{live:false});if(c.closed){onLiveCount(0);return}}
 liveAt=Date.now();const r=await projector();
 /* dacă motorul nu poate porni browserul, fereastra o deschide panoul */
 const own=INFO.canWindow&&(await postJson('/api/window',{live:true,...r})).ok;
 if(!own&&!window.open('/live','bsLive',`popup,left=${r.x},top=${r.y},width=${r.w},height=${r.h}`)){liveAt=0;say('Browserul a blocat fereastra de proiecție. Permite ferestrele pop-up pentru această pagină sau apasă „Proiecție”.',1);return}
 const t=liveAt;setTimeout(()=>{if(liveAt===t&&!LIVE){liveAt=0;say('Fereastra de proiecție nu s-a deschis. Încearcă butonul „Proiecție” sau verifică dacă browserul folosit de Scriptora mai pornește.',1)}},12000)}
/* La afișarea unui verset, proiecția închisă se deschide singură */
function ensureLive(){if(!UI.autoLive||LIVE||liveAt)return;openLive(true)}
let INFO={};
const ACTIONS={focusSearch:()=>{q.focus();q.select()},
 /* ai scris ceva nou în căutare: Ctrl+Enter îl caută și, dacă e o referință, îl proiectează */
 show:()=>fresh&&q.value.trim()&&document.activeElement===q?(sugOff(),submit(true)):showSel(),hide:()=>{hide();apStop()},prev:()=>move(-1),next:()=>move(1),prevChap:()=>chap(-1),nextChap:()=>chap(1),
 extUp:()=>extend(-1),extDown:()=>extend(1),freeze:()=>toggleFreeze(),resync:()=>resync(),settings:()=>drawer(true),read:()=>readTogether(),mem:()=>memorize(),progPrev:()=>stepProg(-1),progNext:()=>stepProg(1),
 autoplay:()=>ap.t?apStop():apStart(),addProg:()=>{const it=selItem();if(it)addProg(it);else say('Nimic selectat')},clock:()=>idle('clock'),black:()=>idle('black'),live:()=>openLive(),editor:()=>openEditor(),palette:()=>openPalette(),undo:()=>undo(false),redo:()=>undo(true)};
/* Butoanele există o singură dată și doar se mută între panou și „pool”, deci starea lor (Freeze, Citire) nu se pierde */
const BID={prev:'bPrev',next:'bNext',freeze:'bFreeze',hide:'bHide',show:'bShow',read:'bRead',mem:'bMem'},BTN={};
const CTL_ACTS=ACTS.filter(a=>a[3]);
function makeButton([id,name,,label,cls]){const b=mk('button',cls||'',label);b.id=BID[id]||'b_'+id;b.title=name;b.onclick=()=>ACTIONS[id]();BTN[id]=b;$('#pool').append(b)}
CTL_ACTS.forEach(makeButton);
/* butonul unui plugin apare singur în Control prima dată; după aceea contează ce alege utilizatorul */
function addButton(a){CTL_ACTS.push(a);makeButton(a);if(!(UI.seen||[]).includes(a[0])){UI.seen=[...(UI.seen||[]),a[0]];UI.btns=[...UI.btns,a[0]];saveUI()}}
function renderCtl(){const c=$('#ctl'),want=UI.btns.filter(id=>BTN[id]||UI.macros.some(m=>'m:'+m.id===id));
 Object.values(BTN).forEach(b=>$('#pool').append(b));c.querySelectorAll('.mac').forEach(x=>x.remove());
 want.forEach(id=>{if(BTN[id])c.append(BTN[id]);else{const m=UI.macros.find(x=>'m:'+x.id===id),b=mk('button','mac','⚡ '+m.name);b.title='Macro: '+m.steps.length+' pași';b.onclick=()=>runMacro(m);c.append(b)}})}
function buttonsTab(){const w=mk('div'),ids=UI.btns.filter(id=>BTN[id]||UI.macros.some(m=>'m:'+m.id===id)),nm=id=>BTN[id]?ACTS.find(a=>a[0]===id)[1]:'⚡ '+UI.macros.find(m=>'m:'+m.id===id).name,set=b=>{UI.btns=b;applyAll();saveUI();redrawAll()};
 w.append(mk('p','hint','Alege ce butoane apar în panoul Control și în ce ordine. Mărimea lor rămâne aceeași oricât de mare este panoul.'),uc('Mărimea butoanelor','select','btnSize',[['s','Mici'],['m','Medii'],['l','Mari (ecran tactil)']]));
 ids.forEach((id,i)=>{const r=mk('div','urow'),a=mk('div','uact'),up=mk('button','mini','▲'),dn=mk('button','mini','▼'),x=mk('button','mini stop','Scoate'),sw=d=>{const n=ids.slice(),j=i+d;if(j<0||j>=n.length)return;[n[i],n[j]]=[n[j],n[i]];set(n)};up.disabled=!i;dn.disabled=i===ids.length-1;up.onclick=()=>sw(-1);dn.onclick=()=>sw(1);x.onclick=()=>set(ids.filter(k=>k!==id));a.append(up,dn,x);r.append(mk('b','',nm(id)),a);w.append(r)});
 const rest=[...CTL_ACTS.map(a=>[a[0],a[1]]),...UI.macros.map(m=>['m:'+m.id,'⚡ '+m.name])].filter(([id])=>!ids.includes(id));
 if(rest.length){const g=mk('div','chips');rest.forEach(([id,n])=>{const b=mk('button','chip','+ '+n);b.onclick=()=>set([...ids,id]);g.append(b)});w.append(mk('div','sub','Adaugă'),g)}
 w.append(macroBox());return w}
