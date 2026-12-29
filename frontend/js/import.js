/* Scriptora – importul cântărilor: un folder întreg (cu subfoldere), câteva fișiere sau orice este tras în fereastră */
/* Fișierele .txt vechi pot fi în Windows-1250, nu UTF-8 */
var plain=buf=>{try{return new TextDecoder('utf-8',{fatal:true}).decode(buf)}catch(e){return new TextDecoder('windows-1250').decode(buf)}};
var canImport=n=>IMPORTERS.some(x=>x.ext.includes(extOf(n)));
/* Tipurile de fișiere acceptate la import: cele știute și cele pentru care există un plugin în catalog */
function importExts(){return[...new Set([...IMPORTERS.flatMap(x=>x.ext),...((CATALOG&&CATALOG.items)||[]).flatMap(x=>x.imports||[])])]}
const lackFor=ext=>((CATALOG&&CATALOG.items)||[]).find(x=>(x.imports||[]).includes(ext)&&!IMPORTERS.some(y=>y.ext.includes(ext)));
async function needImporter(ext,n){if(!CATALOG)await loadCatalog(false);const c=lackFor(ext);
 if(!c){say('Nu știu să import fișiere .'+ext+'. Caută un plugin pentru ele în Setări → Pluginuri.',1);return}
 const r=await dlg({title:n>1?n+' fișiere .'+ext:'Fișiere .'+ext,body:'Pentru ele este nevoie de pluginul „'+c.name+'”. După instalare importă din nou.',buttons:[{label:'Instalează pluginul',value:1,primary:true},{label:'Anulează',value:null}]});if(r.value)installFrom(c.url)}
/* Butonul „Importă” */
async function importDialog(){if(!CATALOG)await loadCatalog(false);const know=[...new Set(IMPORTERS.flatMap(x=>x.ext))],ppt=lackFor('pptx');
 const r=await dlg({title:'Importă cântări',body:'Alege folderul în care ții cântările. Se iau toate, și din subfoldere; numele fișierului devine titlul, iar fișierele de alt fel se sar.\n\nSe citesc: '+know.map(x=>'.'+x).join(', ')+(ppt?'.\nPentru PowerPoint (.pptx, .ppt) instalează întâi pluginul „'+ppt.name+'”.':''),
  buttons:[{label:'Anulează',value:null},...(ppt?[{label:'Instalează pluginul',value:'plug'}]:[]),{label:'Alege fișiere',value:'files'},{label:'Alege folderul',value:'dir',primary:true}]});
 if(r.value==='plug')installFrom(ppt.url);else if(r.value==='dir')$('#tDirIn').click();else if(r.value==='files'){$('#tFile').accept=importExts().map(x=>'.'+x).join(',');$('#tFile').click()}}
const pathOf=f=>f.webkitRelativePath||f.path_||'',JUNK=/^(\.|~\$|thumbs\.db$|desktop\.ini$)/i;
/* Subfolderul față de folderul ales: „Cantari/Tineret/x.pptx” → „Tineret” */
const dirOf=f=>pathOf(f).split('/').filter(Boolean).slice(1,-1).join('/').slice(0,120);
/* Ce s-a tras în fereastră: fișiere și foldere, cu tot ce este în ele */
async function dropped(items){const out=[],walk=async e=>{if(e.isFile){const f=await new Promise((ok,no)=>e.file(ok,no)).catch(()=>null);if(f){const p=e.fullPath.replace(/^\//,'');if(p.includes('/'))f.path_=p;out.push(f)}}
   else{const rd=e.createReader();for(;;){const part=await new Promise((ok,no)=>rd.readEntries(ok,no)).catch(()=>[]);if(!part.length)break;for(const x of part)await walk(x)}}};
 for(const e of items)await walk(e);return out}
function progressBox(total){const o=mk('div','dlgo'),d=mk('div','dlg'),p=mk('p'),b=mk('div','ibar'),f=mk('i'),r=mk('div','drow'),x=mk('button','','Oprește'),st={stop:false,set(n,name){p.textContent=n+' din '+total+'\n'+name;f.style.width=n/total*100+'%'},end(){o.remove()}};x.onclick=()=>{st.stop=true};b.append(f);r.append(x);d.append(mk('h3','','Import cântările'),p,b,r);o.append(d);document.body.append(o);return st}
const some=(l,n=30)=>l.slice(0,n).join('\n')+(l.length>n?'\n… și încă '+(l.length-n):''),plural=(n,one,many)=>fmtN(n)+' '+(n===1?one:many);
let importing=false;
async function importTexts(files){if(importing)return;if(!CATALOG)await loadCatalog(false);const all=[...files].filter(f=>!JUNK.test(f.name)&&!/(^|\/)(__MACOSX|\.[^/]+)\//.test(pathOf(f))),F=all.filter(f=>canImport(f.name)),other=all.filter(f=>!canImport(f.name)),many=all.length>1||!!pathOf(all[0]||{}),miss={};
 other.forEach(f=>{const e=extOf(f.name);miss[e]=(miss[e]||0)+1});const need=Object.keys(miss).filter(lackFor).sort((a,b)=>miss[b]-miss[a])[0];
 /* cele mai multe fișiere cer un plugin neinstalat: îl propunem înainte, nu după */
 if(need&&miss[need]>=F.length){await needImporter(need,miss[need]);return}
 if(!F.length){if(!many&&other[0])say('Nu știu să import fișiere .'+extOf(other[0].name)+'. Caută un plugin pentru ele în Setări → Pluginuri.',1);else await dlg({title:'Nu am găsit cântări',body:(all.length?'În folder sunt doar fișiere pe care nu le pot citi: '+Object.keys(miss).map(e=>(e?'.'+e:'fără extensie')+' ('+miss[e]+')').join(', ')+'.\n\n':'Folderul este gol.\n\n')+'Se citesc: '+importExts().map(x=>'.'+x).join(', ')+'.',buttons:[{label:'Am înțeles',value:null,primary:true}]});return}
 importing=true;const box=F.length>8?progressBox(F.length):null,got=[],bad=[];let seen=0,next=0,paint=performance.now();
 const work=async()=>{while(next<F.length&&!(box&&box.stop)){const i=next++,f=F[i],name=f.name.replace(/\.[^.]+$/,'').replace(/_/g,' ').replace(/\s+/g,' ').trim();
   try{const r=await IMPORTERS.find(x=>x.ext.includes(extOf(f.name))).read(f),l=(Array.isArray(r)?r:[r]).map(x=>typeof x==='string'?{title:name,body:x}:{title:String(x.title||name).trim(),body:String(x.body??x.text??'')}).filter(x=>slides(x.body).length);
    if(l.length)got[i]=l.map(x=>({...x,dir:dirOf(f)}));else bad.push(f.name+': nu conține text')}catch(e){bad.push(f.name+': '+(e.message||'nu a putut fi citit'))}
   seen++;if(box&&performance.now()-paint>60){box.set(seen,f.name);paint=performance.now();await new Promise(ok=>setTimeout(ok))}}};
 try{await Promise.all([work(),work(),work()])}finally{importing=false;if(box)box.end()}
 /* aceleași cântări nu se dublează; cele cu același titlu, dar alt text, se hotărăsc o dată pentru toate */
 const by=new Map();TEXTS.forEach(t=>{const k=norm(t.title);by.set(k,[...(by.get(k)||[]),t])});const fresh=[],clash=[];let same=0,last1=null;const now1=new Set();
 got.flat().filter(Boolean).forEach(x=>{const k=norm(x.title),old=by.get(k)||[],eq=old.find(t=>t.body===x.body);if(eq){same++;if(x.dir&&!eq.dir)eq.dir=x.dir;last1=eq;return}const id=k+'\n'+x.body;if(now1.has(id)){same++;return}now1.add(id);if(old.length===1)clash.push([old[0],x]);else fresh.push(x)});
 const add=l=>l.forEach(x=>{last1={id:newId(),title:x.title,body:x.body,...(x.dir?{dir:x.dir}:{})};TEXTS.push(last1)});add(fresh);let swapped=0,kept=0;
 if(clash.length){const r=await dlg({title:plural(clash.length,'cântare există deja, cu alt text','cântări există deja, cu alt text'),body:some(clash.map(c=>c[1].title),12),buttons:[{label:'Păstrează-le pe ale mele',value:'old',primary:true},{label:'Înlocuiește-le',value:'new'},{label:'Ține-le pe amândouă',value:'both'}]});
  if(r.value==='new'){clash.forEach(([o,x])=>{o.body=x.body;if(x.dir)o.dir=x.dir;last1=o});swapped=clash.length}else if(r.value==='both'){add(clash.map(c=>c[1]))}else kept=clash.length}
 const n=fresh.length+(clash.length&&!swapped&&!kept?clash.length:0);if(n||swapped||same){const r=await saveTexts();if(!r.ok){await dlg({title:'Cântările nu au putut fi salvate',body:r.error||'Încearcă din nou.',buttons:[{label:'Am înțeles',value:null,primary:true}]});return}}
 if(!many){if(last1)openText(last1);if(bad.length)await dlg({title:'Importul nu a reușit',body:bad.join('\n'),buttons:[{label:'Am înțeles',value:null,primary:true}]});else say(n?'Importat: '+last1.title+' · '+plural(slides(last1.body).length,'diapozitiv','diapozitive'):swapped?'Înlocuit: '+last1.title:'Cântarea era deja importată');return}
 const L=[];if(swapped)L.push(plural(swapped,'înlocuită','înlocuite'));if(same)L.push(plural(same,'era deja','erau deja'));if(kept)L.push(plural(kept,'lăsată cum era','lăsate cum erau'));if(box&&box.stop)L.push('Oprit la '+seen+' din '+F.length);
 const sk=Object.keys(miss).map(e=>(e?'.'+e:'fără extensie')+' ('+miss[e]+')');if(sk.length)L.push('Sărite, de alt fel: '+sk.slice(0,12).join(', '));
 if(need)L.push('Pentru .'+need+' există pluginul „'+lackFor(need).name+'”, în Setări → Pluginuri.');
 if(bad.length||sk.length||(box&&box.stop)||!n)await dlg({title:n?plural(n,'cântare importată','cântări importate'):swapped?'Cântări actualizate':'Nimic nou de importat',body:L.join('\n'),pre:bad.length?plural(bad.length,'fișier necitit','fișiere necitite')+':\n'+some(bad,400):'',buttons:[{label:'Gata',value:null,primary:true}]});
 else say(plural(n,'cântare importată','cântări importate')+(L.length?' · '+L.join(' · '):''))}
