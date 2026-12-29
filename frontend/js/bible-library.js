/* Scriptora – importul și gestionarea Bibliei, ecranul de bun venit */
/* un plugin poate transforma alt format de Biblie în Zefania XML */
var bibleAccept=()=>['.xml',...BIMPORTERS.flatMap(x=>x.ext.map(e=>'.'+e))].join(',');
async function bibleStage(file){const im=BIMPORTERS.find(x=>x.ext.includes(extOf(file.name)));if(im){const x=await im.read(file);if(typeof x!=='string')throw new Error('Pluginul nu a întors o Biblie în format Zefania XML.');file=new File([x],file.name.replace(/\.[^.]+$/,'')+'.xml')}const fd=new FormData();fd.append('file',file,file.name);let j;
 try{j=await(await fetch('/api/bible/stage',{method:'POST',body:fd,headers:{}})).json()}catch(e){throw new Error('Nu am putut trimite fișierul către aplicație.')}
 if(!j.ok)throw new Error(j.error||'Importul a eșuat.');return j}
async function bibleCommit(token,activate){const j=await postJson('/api/bible/commit',{token,activate});if(!j.ok)throw new Error(j.error||'Importul a eșuat.');return j}
async function refreshLib(){let r;try{r=await api('/api/bible/library')}catch(e){return}if(!r||!r.bibles)return;LIB=r;redrawAll()}
/* ---- fila Biblie */
function setMsg(m,t){bibleMsg=m?{m,t:t||'info'}:null;redrawAll()}
async function reloadBible(){books=await list('/api/books');bk=null;cur=null;items=[];idx=-1;mode='chapter';renderBooks();renderList();
 const i=await api('/api/info');$('#verName').textContent=i.hasBible?i.name:'—';
 if(books.length){bk=books[0];await loadChapter(bk.code,bk.chs[0],1,false)}else{$('#vh').textContent='Versete';$('#nch').value=1;$('#nv').value=1}
 say(i.hasBible?'Biblie: '+i.name+' · '+fmtN(i.verses)+' versete':'Nicio Biblie instalată')}
function showWelcome(on){const w=$('#welcome');welcomeOn=on;
 if(on){$('#werr').style.display='none';setWBusy(false);w.classList.remove('out');w.classList.add('show')}else{w.classList.add('out');setTimeout(()=>w.classList.remove('show','out'),350)}}
function setWBusy(b){$('#wbusy').style.display=b?'flex':'none';$('#wimp').disabled=b}
async function welcomeImport(file){if(!file)return;$('#werr').style.display='none';setWBusy(true);
 try{const s=await bibleStage(file);await bibleCommit(s.token,true);await reloadBible();showWelcome(false);await refreshLib();say('Biblia «'+s.info.name+'» a fost importată.')}
 catch(e){const b=$('#werr');b.textContent=e.message;b.style.display='block';$('#wfile').value=''}finally{setWBusy(false)}}
async function doImport(file){if(!file)return;setMsg('Se validează «'+file.name+'»…','info');
 try{const s=await bibleStage(file),i=s.info,sum='«'+i.name+'» · '+i.books+' cărți · '+fmtN(i.verses)+' versete';
  if(!LIB||!LIB.hasBible){await bibleCommit(s.token,true);await reloadBible();setMsg('Biblia '+sum+' a fost importată și activată.','ok')}
  else{const r=await dlg({title:'Biblie validă',body:sum+'. Dorești să o activezi acum? Biblia curentă rămâne instalată și o poți reactiva oricând.',
    buttons:[{label:'Activează',value:'act',primary:true},{label:'Doar salvează',value:'save'},{label:'Anulează',value:null}]});
   if(r.value===null){await postJson('/api/bible/cancel',{token:s.token});setMsg('Import anulat. Biblia activă nu a fost modificată.','info')}
   else{await bibleCommit(s.token,r.value==='act');if(r.value==='act')await reloadBible();setMsg(r.value==='act'?'Biblia '+sum+' este acum activă.':'Biblia '+sum+' a fost salvată în bibliotecă.','ok')}}
 }catch(e){setMsg(e.message,'err')}finally{await refreshLib()}}
async function activateId(id){try{const j=await postJson('/api/bible/activate',{id});if(!j.ok)throw new Error(j.error);await reloadBible();setMsg('Biblia activă a fost schimbată.','ok')}catch(e){setMsg(e.message,'err')}finally{await refreshLib()}}
async function doSwitch(){const others=(LIB.bibles||[]).filter(b=>!b.active);
 if(!others.length){setMsg('Nu ai alte Biblii instalate. Folosește „Importă Biblia” pentru a adăuga una.','info');return}
 const r=await dlg({title:'Schimbă Biblia',body:'Alege Biblia pe care vrei s-o folosești.',choices:others.map(b=>({label:b.name,sub:b.books+' cărți · '+fmtN(b.verses)+' versete',value:b.id})),
  buttons:[{label:'Activează',value:'ok',primary:true,needs:true},{label:'Anulează',value:null}]});
 if(r.value==='ok'&&r.choice)await activateId(r.choice)}
async function doRemove(){const c=(LIB.bibles||[]).find(b=>b.active);if(!c)return;const last=LIB.bibles.length===1;
 const r=await dlg({title:'Elimină Biblia',body:'Biblia «'+c.name+'» va fi ștearsă de pe acest calculator.'+(last?' Este singura Biblie instalată: aplicația va reveni la ecranul de import.':' Va fi activată automat următoarea Biblie instalată.'),
  buttons:[{label:'Elimină',value:'ok',danger:true},{label:'Anulează',value:null}]});
 if(r.value!=='ok')return;
 try{const j=await postJson('/api/bible/remove',{id:c.id});if(!j.ok)throw new Error(j.error);await reloadBible();await refreshLib();
  if(!j.hasBible){drawer(false);showWelcome(true)}else setMsg('Biblia a fost eliminată.','ok')}catch(e){setMsg(e.message,'err')}}
function bibleTab(){const w=mk('div');
 if(LIB===null){w.append(mk('p','hint','Se încarcă informațiile despre Biblie…'));refreshLib();return w}
 const act=LIB.bibles.find(b=>b.active),cur=act||(LIB.locked&&LIB.hasBible?{name:LIB.loaded.name,original:LIB.loaded.file,format:'setată prin SCRIPTORA_BIBLE',books:LIB.loaded.books,verses:LIB.loaded.verses}:null);
 w.append(mk('div','sub','Biblia instalată'));const card=mk('div','bcard');
 if(cur){card.append(mk('h4','',cur.name));const g=mk('div','bgrid');
  [['Fișier original',cur.original||'—'],['Format',cur.format||'—'],['Cărți',cur.books],['Capitole',cur.chapters!=null?fmtN(cur.chapters):'—'],['Versete',fmtN(cur.verses)],['Importată',cur.imported?fmtDate(cur.imported):'—']]
   .forEach(([a,b])=>g.append(mk('span','k',a),mk('span','v',String(b))));card.append(g)}
 else card.append(mk('h4','','Nicio Biblie instalată'),mk('p','hint','Importă o Biblie în format Zefania XML pentru a putea folosi Scriptora.'));
 w.append(card);
 const row=mk('div','brow'),fi=mk('input'),bi=mk('button','go','Importă Biblia'),bs=mk('button','','Schimbă Biblia'),br=mk('button','stop','Elimină Biblia');
 fi.type='file';fi.accept=bibleAccept();fi.hidden=true;fi.onchange=()=>{const f=fi.files[0];fi.value='';doImport(f)};
 bi.onclick=()=>fi.click();bs.onclick=doSwitch;br.onclick=doRemove;br.disabled=!act;if(LIB.locked)[bi,bs,br].forEach(b=>{b.disabled=true});
 row.append(bi,bs,br,fi);w.append(row);
 if(LIB.locked)w.append(mk('div','bmsg info','Biblia este fixată prin variabila de mediu SCRIPTORA_BIBLE (mod dezvoltare); gestionarea din aplicație este dezactivată.'));
 if(bibleMsg)w.append(mk('div','bmsg '+bibleMsg.t,bibleMsg.m));
 if(LIB.bibles.length>1){w.append(mk('div','sub','Biblii instalate'));
  LIB.bibles.forEach(b=>{const r=mk('div','binst'+(b.active?' on':'')),t=mk('div','bit');t.append(mk('div','bi1',b.name),mk('div','bi2',b.books+' cărți · '+fmtN(b.verses)+' versete · '+b.format));r.append(t);
   if(b.active)r.append(mk('span','badge','Activă'));else{const a=mk('button','mini','Activează');a.onclick=()=>activateId(b.id);if(LIB.locked)a.disabled=true;r.append(a)}w.append(r)})}
 w.append(mk('p','hint','Format acceptat: Zefania XML (.xml), cu toate cele 66 de cărți. Biblia se păstrează în: '+LIB.dir));
 return w}
