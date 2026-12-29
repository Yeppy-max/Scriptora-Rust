/* Scriptora – layouturi (aranjare) și scene (tot aspectul proiecției). Alt+1…9 aplică primele nouă, iar butoanele lor stau în antet. */
let LAYS=null,layMsg=null,layEdit=null;
async function refreshLayouts(){const r=await api('/api/layouts');if(!r.ok)return;LAYS=r.layouts;renderScenes();redrawAll()}
async function flushUI(){if(uiTimer){clearTimeout(uiTimer);uiTimer=0;setS({ui:JSON.parse(JSON.stringify(UI))})}await flushS()}
async function layCall(path,body){await flushUI();const r=await postJson(path,body);if(!r.ok){layMsg={t:'err',m:r.error||'Operațiune eșuată.'};redrawAll();return null}if(r.layouts)LAYS=r.layouts;renderScenes();return r}
/* Aplicarea intră și ea în lista de anulări */
async function applyScene(l){const before=JSON.parse(JSON.stringify(STS)),x=await layCall('/api/layouts/apply',{id:l.id});if(!x)return;const st=await api('/api/state'),b={},a={};
 if(st.settings){Object.keys(st.settings).forEach(k=>{if(!same(before[k],st.settings[k])){b[k]=before[k];a[k]=st.settings[k]}});if(Object.keys(a).length){UNDO.push({before:b,after:a,t:0});REDO.length=0}sync(st)}
 curScene=l.id;renderScenes();say('Aplicat: '+l.name)}
let curScene='';
function renderScenes(){const h=$('#scenes');h.textContent='';(LAYS||[]).slice(0,9).forEach((l,i)=>{const b=mk('button','chip'+(l.id===curScene?' on':''),l.name);b.title=(l.full?'Scenă':'Layout')+' · Alt+'+(i+1);b.onclick=()=>applyScene(l);h.append(b)})}
function layoutsTab(){const w=mk('div');
 if(!LAYS){w.append(mk('p','hint','Se încarcă layouturile…'));refreshLayouts();return w}
 w.append(mk('p','hint','Layoutul păstrează aranjarea panoului și pozițiile din proiecție. Scena păstrează în plus tot aspectul: culori, fundal, font, tranziție, traduceri. Primele nouă se aplică și cu Alt+1 … Alt+9.'));
 if(layMsg)w.append(mk('div','bmsg '+(layMsg.t==='err'?'err':'ok'),layMsg.m));
 const f=mk('div','ucreate'),n=mk('input'),go=mk('button','go','Salvează ca layout'),gs=mk('button','go','Salvează ca scenă');n.type='text';n.id='layName';n.placeholder='Nume (opțional)';n.maxLength=40;
 const save=full=>async()=>{const r=await layCall('/api/layouts',{name:n.value,full});if(r){layMsg={t:'ok',m:full?'Scenă salvată.':'Layout salvat.'};redrawAll()}};go.onclick=save(false);gs.id='saveScene';gs.onclick=save(true);f.append(n,go,gs);w.append(f,mk('div','sub','Salvate ('+LAYS.length+')'));
 if(!LAYS.length)w.append(mk('p','hint','Nu ai salvat încă nimic.'));
 LAYS.forEach((l,i)=>{const r=mk('div','urow');r.dataset.id=l.id;
  if(layEdit===l.id){const t=mk('input'),ok=mk('button','go','Salvează');t.type='text';t.value=l.name;t.maxLength=40;t.onkeydown=e=>{if(e.key==='Enter')ok.click()};ok.onclick=async()=>{const x=await layCall('/api/layouts/rename',{id:l.id,name:t.value});if(x){layEdit=null;layMsg=null;redrawAll()}};r.append(t,ok)}
  else{const a=mk('div','uact'),ap=mk('button','mini go','Aplică'),ov=mk('button','mini','Suprascrie'),rn=mk('button','mini','Redenumește'),del=mk('button','mini stop','Șterge');
   ap.onclick=()=>applyScene(l);ov.title='Înlocuiește conținutul cu aspectul de acum';ov.onclick=async()=>{const x=await layCall('/api/layouts/overwrite',{id:l.id});if(x){layMsg={t:'ok',m:'Actualizat: '+l.name};redrawAll()}};
   rn.onclick=()=>{layEdit=l.id;redrawAll()};del.onclick=async()=>{const x=await layCall('/api/layouts/delete',{id:l.id});if(x){layMsg=null;redrawAll()}};a.append(ap,ov,rn,del);
   r.append(mk('b','',l.name),mk('span','tag',(l.full?'Scenă':'Layout')+(i<9?' · Alt+'+(i+1):'')),a)}
  w.append(r)});return w}
