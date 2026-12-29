/* Scriptora – macro-uri: mai mulți pași la o singură apăsare, de ex. „Începe slujba” = scenă + titlu + pornirea programului.
   Un pas pe rând: „scena Nume”, „vers ps 23 1”, „text Titlu”, „pauza 5” sau numele unei acțiuni (freeze, read, autoplay…). */
var newMid=()=>Math.random().toString(36).slice(2,8);
var wait=ms=>new Promise(r=>setTimeout(r,ms));
let macRun=0;
async function macroStep(s){const m=/^(\S+)\s*(.*)$/.exec(s.trim());if(!m)return'';const k=norm(m[1]),a=m[2].trim();
 if(k==='scena'||k==='layout'){const l=(LAYS||[]).find(x=>norm(x.name)===norm(a));if(!l)return'nu există scena „'+a+'”';await applyScene(l);return''}
 if(k==='text'||k==='cantare'){const t=findText(a);if(!t)return'nu există textul „'+a+'”';openText(t,true);return''}
 if(k==='vers'||k==='verset'){const r=await api('/api/lookup?q='+encodeURIComponent(a));if(r.type!=='ref')return'nu găsesc „'+a+'”';setChapter(r,true,true);return''}
 if(k==='pauza'){await wait(Math.min(600,Math.max(0,parseFloat(a.replace(',','.'))||1))*1000);return''}
 const id=Object.keys(ACTIONS).find(x=>x.toLowerCase()===k);if(!id||id==='palette')return'pas necunoscut „'+s+'”';await ACTIONS[id]();return''}
async function runMacro(m){const me=++macRun;say('⚡ '+m.name);for(const s of m.steps){if(me!==macRun)return;const e=await macroStep(s);if(e){say('Macro „'+m.name+'”: '+e,1);return}}}
function macroBox(){const w=mk('div'),add=mk('button','','+ Macro nou');w.append(mk('div','sub','Macro-uri'),mk('p','hint','Un macro face mai mulți pași la o apăsare. Scrie câte un pas pe rând: scena Nume · vers ps 23 1 · text Titlul cântării · pauza 5 · sau o acțiune: '+Object.keys(ACTIONS).filter(a=>!['palette','focusSearch','search'].includes(a)).join(', ')+'.'));
 UI.macros.forEach(m=>{const r=mk('div','mbox'),n=mk('input'),k=mk('button','kbd',pretty(m.key)),t=mk('textarea'),row=mk('div','brow'),go=mk('button','mini go','Rulează'),del=mk('button','mini stop','Șterge');n.type='text';n.value=m.name;n.maxLength=30;t.rows=3;t.value=m.steps.join('\n');t.placeholder='scena Slujbă\ntext Bun venit';
  n.onchange=()=>{m.name=n.value.trim()||'Macro';applyAll();saveUI()};t.onchange=()=>{m.steps=t.value.split('\n').map(x=>x.trim()).filter(Boolean).slice(0,40);saveUI()};k.dataset.a='m:'+m.id;k.title='Scurtătură';k.onclick=()=>{capA='m:'+m.id;k.textContent='Apasă tastele…';k.classList.add('cap')};
  go.onclick=()=>{t.onchange();runMacro(m)};del.onclick=()=>{UI.macros=UI.macros.filter(x=>x!==m);UI.btns=UI.btns.filter(x=>x!=='m:'+m.id);applyAll();saveUI();redrawAll()};row.append(n,k,go,del);r.append(row,t);w.append(r)});
 add.id='macAdd';add.onclick=()=>{const m={id:newMid(),name:'Macro '+(UI.macros.length+1),key:'',steps:[]};UI.macros=[...UI.macros,m];UI.btns=[...UI.btns,'m:'+m.id];applyAll();saveUI();redrawAll()};w.append(add);return w}
