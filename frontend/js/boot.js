/* Scriptora – pornire: construiește filele, leagă evenimentele și inițializează aplicația (rulează ultimul) */
$('#setSearch').oninput=e=>filterSettings(e.target.value);
/* captarea unei scurtături noi (acțiune sau macro) */
addEventListener('keydown',e=>{if(!capA)return;e.preventDefault();e.stopImmediatePropagation();const c=combo(e);if(!c)return;
 if(c==='Escape'&&capA!=='hide'){capA=null;redrawAll();return}
 const nm=Object.fromEntries(ACT),dup=Object.keys(UI.kb).find(a=>a!==capA&&UI.kb[a]===c),dm=UI.macros.find(m=>'m:'+m.id!==capA&&m.key===c);
 if(dup)UI.kb[dup]='';if(dm)dm.key='';if(capA.startsWith('m:')){const m=UI.macros.find(x=>'m:'+x.id===capA);if(m)m.key=c}else UI.kb[capA]=c;
 kbNote=dup||dm?'Atenție: '+pretty(c)+' era folosită la „'+(dup?nm[dup]:dm.name)+'” – acea scurtătură a fost dezactivată.':'';
 capA=null;updateHint();saveUI();redrawAll()},true);
/* Se construiește după pornirea pluginurilor, ca tot ce adaugă ele să apară la locul lui */
function buildUI(){const own=TABS.splice(5);TRANS.forEach(([v,x])=>{const op=mk('option','',x);op.value=v;$('#apTr').append(op)});
 TABS.unshift({t:'Biblie',ico:'📖',custom:()=>reg(bibleTab)},{t:'Traduceri',ico:'🌐',custom:()=>reg(transTab)});
 TABS.push({t:'Scene',ico:'🗂',custom:()=>reg(layoutsTab)},{t:'Pluginuri',ico:'🧩',custom:()=>reg(pluginsTab)},{t:'Teme',ico:'🎨',custom:()=>reg(themeTab)},{t:'Aspect',ico:'✨',custom:()=>reg(aspectTab)},{t:'Butoane',ico:'⏺',custom:()=>reg(buttonsTab)},{t:'Taste',ico:'⌨',custom:()=>reg(kbTab)},{t:'Aranjare',ico:'📐',custom:()=>reg(layoutTab)},{t:'Date',ico:'💾',custom:()=>reg(dataTab)},...own);
 TABS.forEach(addTabEl);bindS(document);applyAll();BUILT=true;$('#wfile').accept=bibleAccept()}
const on=(id,f)=>{$(id).onclick=f};
on('#bSet',()=>drawer(!document.body.classList.contains('open')));on('#dx',()=>drawer(false));on('#shade',()=>drawer(false));
on('#bLive',()=>openLive());on('#bMore',()=>openTabNamed('Fundal'));on('#bEdit',()=>openEditor());on('#bPal',openPalette);on('#bArr',()=>arrange());
on('#sClock',()=>setS({idleMode:'clock'}));on('#sBlack',()=>setS({idleMode:'black'}));on('#bView',view);on('#bSearch',()=>doSearch());on('#bApx',()=>doSearch(true));on('#cPrev',()=>chap(-1));on('#cNext',()=>chap(1));
on('#apPlay',ACTIONS.autoplay);on('#pAdd',ACTIONS.addProg);on('#pNew',()=>{prog=[];ap.i=-1;saveProg()});on('#pSave',saveNamed);on('#pLoad',openNamed);on('#tNew',()=>editText(null));on('#tImp',importDialog);$('#tdir').onchange=e=>{tDir=e.target.value;renderTexts()};
on('#bClearHist',clearHist);on('#jrBtn',journal);on('#uUndo',()=>undo(false));on('#uRedo',()=>undo(true));
$('#bf').oninput=renderBooks;$('#tf').oninput=renderTexts;
$('#pFile').onchange=async e=>{const f=e.target.files[0];e.target.value='';try{const d=cleanItems(JSON.parse(await f.text()));if(!d.length)throw 0;prog=d;ap.i=-1;saveProg();say('Program încărcat: '+d.length+' elemente')}catch(err){say('Fișier de program invalid',1)}};
['#tFile','#tDirIn'].forEach(i=>{$(i).onchange=e=>{const l=[...e.target.files];e.target.value='';if(l.length||i==='#tDirIn')importTexts(l)}});
/* Fișierele trase oriunde în fereastră: cântările se importă; restul nu înlocuiesc pagina */
addEventListener('dragover',e=>{if([...e.dataTransfer.types].includes('Files')&&!e.defaultPrevented)e.preventDefault()});
addEventListener('drop',async e=>{if(!e.dataTransfer.files.length||e.defaultPrevented)return;e.preventDefault();if(welcomeOn)return;const ent=[...e.dataTransfer.items||[]].map(x=>x.webkitGetAsEntry&&x.webkitGetAsEntry()).filter(Boolean);if(ent.some(x=>x.isDirectory)){importTexts(await dropped(ent));return}const F=[...e.dataTransfer.files],pk=F.find(f=>/\.scriptora$/i.test(f.name));if(pk){pk.arrayBuffer().then(installPackage);return}if(F.some(f=>/\.xml$/i.test(f.name))){say('Bibliile se importă din Setări → Biblie',1);return}importTexts(F)});
$('#hlw').onclick=e=>{const i=e.target.dataset.i;if(i!==undefined)toggleWord(+i,e.shiftKey)};
[['#tgMain','main'],['#tgIdle','idle']].forEach(([b,v])=>on(b,()=>{UI.bgTarget=v;saveUI();redrawAll();bgTgtSync()}));
new ResizeObserver(fitPv).observe(pv);
/* Sugestii în timp ce scrii: arată ce va găsi Enter, fără să schimbe nimic pe ecran */
let sgT=0,sgN=0;const sug=$('#sug'),sugOff=()=>{sgN++;clearTimeout(sgT);sug.hidden=true};
q.oninput=()=>{fresh=true;clearTimeout(sgT);const v=q.value.trim(),n=++sgN;if(!UI.suggest||v.length<2){sug.hidden=true;return}sgT=setTimeout(async()=>{const r=await api('/api/lookup?q='+encodeURIComponent(v));if(n!==sgN||document.activeElement!==q)return;sug.textContent='';
 const row=(a,b,f)=>{const d=mk('div','sgr');d.append(mk('b','',a),mk('span','',b));d.onmousedown=e=>{e.preventDefault();sugOff();f()};sug.append(d)};
 const t=findText(v);if(t)row('♪ '+t.title,slides(t.body)[0]?.text||'',()=>openText(t));
 if(r.type==='ref'){const x=r.verses.find(y=>y[0]===r.verse);row(r.bookName+' '+r.chapter+':'+r.verse+(r.to?'-'+r.to:''),x?x[1]:'',()=>submit())}
 else(r.results||[]).slice(0,6).forEach(x=>row(x.bookName+' '+x.chapter+':'+x.verse,x.text,()=>loadChapter(x.book,x.chapter,x.verse,true,UI.autoProject)));sug.hidden=!sug.children.length},70)};
q.addEventListener('blur',sugOff);
addEventListener('keydown',e=>{if(welcomeOn||e.defaultPrevented||$('.dlgo'))return;const c=combo(e);if(!c)return;const open=document.body.classList.contains('open'),t=e.target,inp=t.matches('input,select,textarea'),txtIn=t.matches('textarea,input[type=text],input[type=number],input[type=search],#bf,#tf,#q'),
  act=Object.keys(UI.kb).find(a=>UI.kb[a]&&UI.kb[a]===c);
 if((act==='undo'||act==='redo')&&txtIn)return;   /* în câmpuri, Ctrl+Z rămâne al textului */
 if(ED){if(c==='Escape'){e.preventDefault();closeEditor()}else if(act==='undo'||act==='redo'){e.preventDefault();ACTIONS[act]()}return}
 if(arr&&c==='Escape'){e.preventDefault();arrange(false);return}
 const alt=/^Alt\+([1-9])$/.exec(c);if(alt&&LAYS&&LAYS[+alt[1]-1]){e.preventDefault();applyScene(LAYS[+alt[1]-1]);return}
 if(open){if(c==='Escape'||act==='settings'){e.preventDefault();drawer(false)}else if(act==='undo'||act==='redo'){e.preventDefault();ACTIONS[act]()}
  else if(!inp&&/^[0-9]$/.test(e.key)&&c===e.key){const n=(+e.key+9)%10;if(n<TABS.length){e.preventDefault();openTab(n)}}return}
 const mac=UI.macros.find(m=>m.key&&m.key===c);if(mac){e.preventDefault();runMacro(mac);return}
 const mod=e.ctrlKey||e.altKey||e.metaKey,prt=e.key.length===1&&!mod;
 if(e.key==='Enter'&&!mod){if(t.id==='sq'){e.preventDefault();doSearch();return}if(t.id==='nch'||t.id==='nv'){e.preventDefault();view();return}}
 if(!act){if(UI.autoFocus&&!inp&&prt)q.focus();return}
 if(inp&&t!==q&&!mod&&e.key!=='Escape'&&!/^F\d+$/.test(e.key))return;
 if(t===q&&prt)return;
 if(act==='search'){if(t===q){e.preventDefault();sugOff();submit()}return}
 e.preventDefault();sugOff();ACTIONS[act]&&ACTIONS[act]()});
if(HOST&&HOST.onLive)HOST.onLive(v=>onLiveCount(v?1:0));
on('#wimp',()=>$('#wfile').click());
$('#wfile').onchange=e=>{const f=e.target.files[0];e.target.value='';welcomeImport(f)};
{const c=$('#wcard');['dragenter','dragover'].forEach(n=>c.addEventListener(n,e=>{e.preventDefault();c.classList.add('drag')}));
 ['dragleave','drop'].forEach(n=>c.addEventListener(n,e=>{e.preventDefault();c.classList.remove('drag')}));
 c.addEventListener('drop',e=>{const f=e.dataTransfer.files[0];if(f)welcomeImport(f)})}
/* Comenzile de pe telefon le execută un singur panou: ultimul folosit */
const PID=Math.random().toString(36).slice(2),lead=()=>ls.set('panel',PID);lead();addEventListener('focus',lead);addEventListener('pointerdown',lead);
async function onCmd(c){if(ls.get('panel')&&ls.get('panel')!==PID)return;if(!(c=applyFilter('command',c)))return;
 if(c.cmd==='show'&&c.ref)await loadChapter(c.ref.book,c.ref.chapter,c.ref.verse,true,true,c.ref.to);else if(c.cmd==='show')showSel();
 else if(c.cmd==='next'||c.cmd==='prev'){move(c.cmd==='next'?1:-1);if(!last.visible&&mode!=='search')showSel()}
 else ({hide:ACTIONS.hide,read:readTogether,mask:memorize,black:ACTIONS.black,clock:ACTIONS.clock})[c.cmd]?.()}
(async()=>{try{localStorage.removeItem('hist')}catch(e){}
 const[st,i,b,pl]=await Promise.all([api('/api/state'),api('/api/info'),list('/api/books'),plugList()]);INFO=i;onLiveCount(i.live|0);books=b;if(st.settings){UI=mergeUI(st.settings.ui);STS=st.settings;applyTheme()}
 await plugAll(pl);buildUI();if(st.settings)sync(st);
 renderBooks();$('#verName').textContent=i.hasBible?i.name:'—';say(i.hasBible?'Biblie: '+i.name+' · '+fmtN(i.verses)+' versete':'Nicio Biblie instalată');showWelcome(i.hasBible===false);
 if(books.length){bk=books[0];await loadChapter(bk.code,bk.chs[0],1,false)}q.focus();
 await Promise.all([loadMedia(),loadHist(),loadTexts(),refreshLib(),refreshLayouts()]);await loadProg();
 const es=new EventSource('/api/events?panel=1');es.onmessage=e=>sync(JSON.parse(e.data));es.addEventListener('cmd',e=>onCmd(JSON.parse(e.data)));es.addEventListener('live',e=>{if(!HOST||!HOST.onLive)onLiveCount(JSON.parse(e.data).n)});es.addEventListener('plugins',plugReload);es.addEventListener('plug',e=>onPlug(JSON.parse(e.data)));
 es.onerror=()=>say('Legătura cu motorul s-a întrerupt; se reconectează…',1);let first=true;es.onopen=()=>{if(!first)say('Reconectat');first=false};
 document.body.dataset.ready='1';emit('ready');if(pl.length)postJson('/api/plugins/ok');plugAfter();await loadCatalog(false);plugAuto()})();
