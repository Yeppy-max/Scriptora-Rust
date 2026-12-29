/* Scriptora – ajutoare globale ($, api, post, mk), starea aplicației, setări cu anulare (undo) */
var $=s=>document.querySelector(s),q=$('#q'),norm=s=>s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
var mk=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x!==undefined)e.textContent=x;return e};
var say=(m,bad)=>{const s=$('#status');s.textContent=m;s.classList.toggle('bad',!!bad);s.classList.remove('flash');void s.offsetWidth;s.classList.add('flash')};
/* Orice cerere întoarce un obiect, chiar dacă motorul nu răspunde: interfața nu rămâne blocată pe o eroare */
var api=async(u,o)=>{let r;try{r=await fetch(u,o)}catch(e){say('Motorul Scriptora nu răspunde.',1);return{ok:false,type:'error',error:'Motorul nu răspunde.',msg:'Motorul nu răspunde.'}}
 try{return await r.json()}catch(e){return{ok:false,type:'error',error:'Răspuns invalid de la aplicație.',msg:'Răspuns invalid.'}}};
var postJson=(u,o)=>api(u,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o||{})});
var list=async u=>{const r=await api(u);return Array.isArray(r)?r:[]};
const ls={get:k=>{try{return JSON.parse(localStorage.getItem(k))}catch(e){return null}},set:(k,v)=>{try{localStorage.setItem(k,JSON.stringify(v))}catch(e){}}};
const HOST=window.scriptora||null;   /* prezent doar în Electron */
let books=[],bk=null,mode='chapter',cur=null,items=[],idx=-1,idx2=-1,last={visible:false,label:'',text:''},frozen=false,mediaFiles=[],tk='',fresh=false; /* fresh: textul din căutare s-a schimbat și încă nu a fost căutat */
let HIST=[],prog=[],ap={t:null,i:-1,k:-1,order:[]},LIB=null,welcomeOn=false,bibleMsg=null,STS={};

/* ---- setări: mișcarea unui cursor trimite cel mult ~30 de actualizări pe secundă; fiecare schimbare se poate anula */
let sPend=null,sTimer=0,sWait=[];const UNDO=[],REDO=[];let undoing=false;
var same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
function setS(o){
 if(!undoing){const before={},after={};Object.keys(o).forEach(k=>{if(!same(STS[k],o[k])){before[k]=STS[k];after[k]=o[k]}});const ks=Object.keys(after),t=Date.now(),u=UNDO[UNDO.length-1];
  if(ks.length){if(u&&t-u.t<900&&same(Object.keys(u.after),ks)){Object.assign(u.after,after);u.t=t}else{UNDO.push({before,after,t});if(UNDO.length>200)UNDO.shift()}REDO.length=0}}
 Object.assign(STS,o);emit('settings',STS);sPend=Object.assign(sPend||{},o);
 return new Promise(res=>{sWait.push(res);if(!sTimer)sTimer=setTimeout(flushS,32)})}
async function flushS(){clearTimeout(sTimer);sTimer=0;const o=sPend,w=sWait;sPend=null;sWait=[];if(!o)return;const r=await postJson('/api/state',{settings:o});w.forEach(f=>f(r));return r}
var post=o=>o.settings&&Object.keys(o).length===1?setS(o.settings):postJson('/api/state',o);
async function undo(redo){const from=redo?REDO:UNDO,to=redo?UNDO:REDO,u=from.pop();if(!u){say(redo?'Nimic de refăcut':'Nimic de anulat');return}
 to.push(u);undoing=true;try{await setS(redo?u.after:u.before);await flushS()}finally{undoing=false}say(redo?'Refăcut':'Anulat: ultima schimbare de setări')}
