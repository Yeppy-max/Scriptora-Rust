/* Scriptora – programul slujbei: versete și texte, ordonate prin tragere; programe salvate cu nume; AutoPlay */
let PROGS={},dragI=-1;
function saveProg(){postJson('/api/store/prog',{data:prog});renderProg()}
var cleanItems=a=>Array.isArray(a)?a.filter(x=>x&&typeof x.label==='string'&&typeof x.text==='string').map(x=>({label:x.label,text:x.text,...(x.ref?{ref:x.ref}:{}),...(x.kind==='text'?{kind:'text'}:{}),...(x.tid?{tid:x.tid}:{})})):[];
async function loadProg(){const r=await api('/api/store/prog'),old=ls.get('prog');prog=cleanItems(r.data);if(!r.data&&Array.isArray(old)&&old.length){prog=cleanItems(old);saveProg()}
 const p=await api('/api/store/programs');PROGS=p.data&&typeof p.data==='object'&&!Array.isArray(p.data)?p.data:{};renderProg()}
function addProg(it){if(!it)return;prog.push(it);saveProg();say('Adăugat în program: '+it.label)}
function runProg(i){const p=prog[i];if(!p)return;ap.i=i;const t=p.tid&&TEXTS.find(x=>x.id===p.tid);if(t)openText(t,true);else{project(p);if(p.ref)loadChapter(p.ref.book,p.ref.chapter,p.ref.verse,true,false,p.ref.to)}renderProg()}
function stepProg(d){if(!prog.length){say('Programul e gol');return}runProg(Math.min(prog.length-1,Math.max(0,ap.i<0?(d>0?0:prog.length-1):ap.i+d)))}
function renderProg(){const l=$('#prog');l.textContent='';if(!prog.length)l.append(mk('p','hint pad','Adaugă versete și texte cu +, apoi trage-le în ordinea dorită.'));
 prog.forEach((p,i)=>{const d=mk('div','pi'+(i===ap.i?' on':'')),x=mk('button','mini','✕');d.draggable=true;d.title=p.text;
  d.ondragstart=e=>{dragI=i;e.dataTransfer.effectAllowed='move';e.dataTransfer.setData('text/plain','prog')};d.ondragover=e=>{if(dragI<0)return;e.preventDefault();d.classList.add('over')};d.ondragleave=()=>d.classList.remove('over');
  d.ondrop=e=>{if(dragI<0)return;e.preventDefault();e.stopPropagation();const[m]=prog.splice(dragI,1);prog.splice(i,0,m);ap.i=-1;dragI=-1;saveProg()};d.ondragend=()=>{dragI=-1;d.classList.remove('over')};
  x.title='Scoate din program';x.onclick=e=>{e.stopPropagation();prog.splice(i,1);if(ap.i>=i)ap.i--;saveProg()};d.append(mk('span','',(p.kind==='text'||p.tid?'♪ ':'')+p.label),x);d.onclick=()=>runProg(i);l.append(d)})}
async function saveNamed(){const n=await ask('Salvează programul','Numele programului',new Date().toLocaleDateString('ro-RO',{weekday:'long',day:'numeric',month:'long'}));if(!n)return;PROGS[n]=prog;await postJson('/api/store/programs',{data:PROGS});say('Program salvat: '+n)}
async function openNamed(){const ks=Object.keys(PROGS);const r=await dlg({title:'Programe salvate',body:ks.length?'':'Nu ai salvat încă niciun program. Poți încărca unul dintr-un fișier.',choices:ks.length?ks.map(k=>({label:k,sub:PROGS[k].length+' elemente',value:k})):null,
  buttons:[...(ks.length?[{label:'Deschide',value:'open',primary:true,needs:true},{label:'Șterge',value:'del',danger:true,needs:true}]:[]),{label:'Din fișier…',value:'file'},{label:'Exportă în fișier',value:'exp'},{label:'Închide',value:null}]});
 if(r.value==='open'){prog=cleanItems(PROGS[r.choice]);ap.i=-1;saveProg();say('Program deschis: '+r.choice)}
 if(r.value==='del'){delete PROGS[r.choice];await postJson('/api/store/programs',{data:PROGS});openNamed()}
 if(r.value==='file')$('#pFile').click();if(r.value==='exp')download('program.json',prog)}
function download(name,obj){const a=mk('a');a.href=URL.createObjectURL(new Blob([typeof obj==='string'?obj:JSON.stringify(obj,null,1)],{type:'application/json'}));a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),4000)}
function apStop(){clearTimeout(ap.t);ap.t=null;$('#apPlay').textContent='▶ Play';renderProg()}
function apStep(){if(!prog.length)return apStop();ap.k++;
 if(ap.k>=ap.order.length){if(!$('#apLoop').checked)return apStop();ap.k=0}
 ap.i=ap.order[ap.k];renderProg();project(prog[ap.i]);ap.t=setTimeout(apStep,Math.max(1,+$('#apDur').value||8)*1000)}
function apStart(){if(!prog.length){say('Programul e gol – adaugă versete cu +');return}ap.order=[...prog.keys()];
 if($('#apShuf').checked)for(let i=ap.order.length-1;i>0;i--){const j=Math.floor(Math.random()*(i+1));[ap.order[i],ap.order[j]]=[ap.order[j],ap.order[i]]}
 ap.k=-1;$('#apPlay').textContent='■ Stop';apStep()}
