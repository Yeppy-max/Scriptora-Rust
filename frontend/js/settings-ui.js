/* Scriptora – controale de setări, încărcări, tranziții, fereastra de setări (file, căutare) */
function ctl([k,l,t,o]){const lab=mk('label','scard');lab.append(mk('span','',l));let e;
 if(t==='upload'){e=mk('input');e.type='file';const fnt=k==='fontFile';e.accept=fnt?'.ttf,.otf,.woff,.woff2':'image/*,video/*';
  e.onchange=async()=>{const f=e.files[0];if(!f)return;const r=await upload(f);if(r.ok)setS({[k]:r.name,...(k==='media'?{bgType:'media'}:k==='imedia'?{ibgType:'media',idleBg:true}:k==='logoFile'?{logoOn:true}:{})});e.value=''};lab.append(e,mk('span','fbtn','Alege fișierul…'));return lab}
 if(t==='area'){lab.classList.add('wide1');e=mk('textarea');e.rows=4;e.spellcheck=false;e.dataset.s=k;e.placeholder='#txt { letter-spacing: .02em }';lab.append(e);return lab}
 if(t==='select'){e=mk('select');o.forEach(([v,x])=>{const op=mk('option','',x);op.value=v;e.append(op)});e.dataset.s=k;lab.append(e);return lab}
 if(t==='media'){e=mk('select','mediaSel');e.dataset.s=k;lab.append(e);return lab}
 if(t==='check'){e=mk('input','sw');e.type='checkbox';e.dataset.s=k;lab.append(e);return lab}
 if(t==='range'){const w=mk('div','rng-wrap'),p=mk('span','val-pill','—');e=mk('input');e.type='range';e.min=o[0];e.max=o[1];e.step=o[2]||1;e.dataset.s=k;
  e.addEventListener('input',()=>{p.textContent=fmtUnit(k,e.value)});w.append(e,p);lab.append(w);return lab}
 e=mk('input');e.type={color:'color',text:'text',time:'time'}[t];e.dataset.s=k;lab.append(e);return lab}
async function upload(f){const fd=new FormData();fd.append('file',f,f.name);say('Se încarcă '+f.name+'…');const r=await api('/api/upload',{method:'POST',body:fd});if(r.ok){await loadMedia();say('Încărcat: '+r.name)}else say(r.error||'Încărcarea a eșuat',1);return r}
/* leagă un control de setarea lui: mișcarea cursorului este grupată în core.js */
var bindS=root=>root.querySelectorAll('[data-s]').forEach(el=>{if(!el.dataset.b){el.dataset.b=1;el.addEventListener('input',()=>setS({[el.dataset.s]:evVal(el)}))}});
function triggerPreview(tr){
 post({settings:{transition:tr}});
 const f=ifr.contentWindow;
 if(f&&f.previewTransition)f.previewTransition(tr);
}
function transitionsBox(){const box=mk('div','tr-box full'),hd=mk('div','tr-head'),grid=mk('div','tr-grid'),btn=mk('button','mini','▶ Testează');
 hd.append(mk('b','','Stil tranziție (click = aplică + previzualizare)'),btn);
 btn.onclick=()=>{const curTr=document.querySelector('.tr-card.sel')?.dataset.tr||'fade';triggerPreview(curTr)};
 TRANS.forEach(([id,name,ic])=>{const c=mk('button','tr-card');c.type='button';c.dataset.tr=id;
  c.append(mk('i','',ic===' pendulum'?'◡':ic),mk('span','',name));
  c.onclick=()=>{document.querySelectorAll('.tr-card').forEach(x=>x.classList.toggle('sel',x.dataset.tr===id));triggerPreview(id)};
  grid.append(c)});
 box.append(hd,grid);return box}
let tabI=0,BUILT=false;
function addTabEl(T){if(!TABS.includes(T))TABS.push(T);const i=TABS.indexOf(T),b=mk('button','tab'),p=mk('div','pane');b.append(mk('span','ico',T.ico),mk('span','',T.t),mk('span','num',i<10?String((i+1)%10):''));b.onclick=()=>openTab(i);$('#tabs').append(b);
 p.dataset.title=T.t;(T.items||[]).forEach(it=>p.append(ctl(it)));if(T.custom)p.append(T.custom());(T.post||[]).forEach(k=>{if(k==='transitions')p.append(transitionsBox())});$('#panes').append(p)}
function openTab(i){tabI=i;$('#setSearch').value='';filterSettings('');
 const tb=$('#tabs'),btns=[...tb.querySelectorAll('.tab')];btns.forEach((b,j)=>b.classList.toggle('on',i===j));
 [...$('#panes').children].forEach((p,j)=>{p.classList.remove('searching');p.classList.toggle('on',i===j)});
 drawVisible();const b=btns[i],n=tb.querySelector('.ind');
 if(b&&n){n.style.top=b.offsetTop+'px';n.style.height=b.offsetHeight+'px'}
 $('#tabBadge').textContent=TABS[i]?.t||''}
function filterSettings(raw){const f=norm(raw.trim()),panes=[...$('#panes').children];
 if(!f){panes.forEach((p,j)=>{p.classList.remove('searching');p.classList.toggle('on',j===tabI);
  p.querySelectorAll('label.scard,.tr-box,.gal,.lrow,.kbrow,.tgal,.sub,.bcard,.binst,.brow,.bmsg,.urow').forEach(el=>el.style.display='')});return}
 $('#tabBadge').textContent='Căutare: „'+raw.trim()+'”';drawAll();
 panes.forEach(p=>{p.classList.remove('on');let hits=0;
  p.querySelectorAll('label.scard,.lrow,.kbrow,.binst,.urow').forEach(el=>{const ok=norm(el.textContent).includes(f);el.style.display=ok?'':'none';if(ok)hits++});
  p.querySelectorAll('.tr-box,.gal,.tgal,.sub,.bcard,.brow,.bmsg').forEach(el=>{const ok=norm(el.textContent).includes(f);el.style.display=ok?'':'none';if(ok)hits++});
  p.classList.toggle('searching',hits>0)})}
function openTabNamed(n,find){const i=TABS.findIndex(t=>t.t===n);if(i<0)return;tabI=i;drawer(true);if(find)setTimeout(()=>{$('#setSearch').value=find;filterSettings(find)},80)}
function drawer(o){document.body.classList.toggle('open',o);if(o){refreshLib();setTimeout(()=>{openTab(tabI);$('#setSearch').focus()},50)}else{capA=null;q.focus()}}
