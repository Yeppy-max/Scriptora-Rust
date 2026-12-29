/* Scriptora – cântări și anunțuri: un rând gol începe un diapozitiv nou; [Refren] dă nume diapozitivului */
let TEXTS=[],tSel='';
async function loadTexts(){const r=await api('/api/store/texts');TEXTS=Array.isArray(r.data)?r.data.filter(t=>t&&t.id&&typeof t.title==='string'&&typeof t.body==='string'):[];renderTexts()}
/* Colecții mari: lista sortată se ține minte, iar rândurile se adaugă pe măsură ce derulezi */
const COL=new Intl.Collator('ro',{numeric:true,sensitivity:'base'}),HAY=new WeakMap();let TSORT=null,tDir='';
const sortedTexts=()=>{if(!TSORT||TSORT.src!==TEXTS||TSORT.length!==TEXTS.length){TSORT=TEXTS.slice().sort((x,y)=>COL.compare(x.title,y.title));TSORT.src=TEXTS}return TSORT};
const hay=t=>{let h=HAY.get(t);if(!h||h.a!==t.title||h.b!==t.body){h={a:t.title,b:t.body,t:norm(t.title),v:norm(t.title+' '+t.body)};HAY.set(t,h)}return h};
var saveTexts=async()=>{TSORT=null;renderTexts();const r=await postJson('/api/store/texts',{data:TEXTS});if(!r.ok)say(r.error||'Cântările nu au putut fi salvate',1);return r};
function slides(body){return body.replace(/\r/g,'').split(/\n[ \t]*\n+/).map(s=>s.replace(/^\n+|\s+$/g,'')).filter(Boolean).map(s=>{const m=/^\[([^\]\n]{1,40})\][ \t]*\n?/.exec(s);return{part:m?m[1]:'',text:m?s.slice(m[0].length):s}}).filter(s=>s.text)}
var findText=v=>{const n=norm(v);return n.length>1&&(TEXTS.find(t=>norm(t.title)===n)||TEXTS.find(t=>norm(t.title).startsWith(n)))};
function openText(t,proj){fresh=false;const s=slides(t.body);if(!s.length){say('„'+t.title+'” nu are conținut');return}mode='text';cur={title:t.title,id:t.id};items=s;idx=0;idx2=-1;tSel=t.id;renderList();markText();say('♪ '+t.title+' · '+s.length+(s.length===1?' diapozitiv':' diapozitive'));if(proj)showSel()}
const markText=()=>$('#texts').querySelectorAll('.pi').forEach(d=>d.classList.toggle('on',d.dataset.id===tSel));
function textRow(t){const d=mk('div','pi'+(t.id===tSel?' on':'')),n=mk('span','',t.title),b=mk('span','ib'),e=mk('button','mini','✎'),p=mk('button','mini','+');d.dataset.id=t.id;n.title=t.dir?t.title+' · '+t.dir:t.title;e.title='Editează';p.title='Adaugă în program';
 e.onclick=x=>{x.stopPropagation();editText(t)};p.onclick=x=>{x.stopPropagation();const s=slides(t.body);if(s.length)addProg({label:t.title,text:s[0].text,kind:'text',tid:t.id})};b.append(p,e);d.append(n,b);d.onclick=()=>openText(t);return d}
/* Întâi potrivirile din titlu, apoi cele din versuri */
function renderTexts(){const l=$('#texts'),f=norm($('#tf').value.trim()),key=f+'|'+tDir,same=l.dataset.key===key,top=same?l.scrollTop:0,had=same?l.querySelectorAll('.pi').length:0;l.dataset.key=key;
 const dirs=new Map();TEXTS.forEach(t=>{if(t.dir)dirs.set(t.dir,(dirs.get(t.dir)||0)+1)});if(tDir&&!dirs.has(tDir))tDir='';const s=$('#tdir');s.hidden=!dirs.size;
 if(dirs.size){s.textContent='';[['','Toate folderele ('+fmtN(TEXTS.length)+')'],...[...dirs].sort((x,y)=>COL.compare(x[0],y[0])).map(([d,n])=>[d,d+' ('+fmtN(n)+')'])].forEach(([v,n])=>{const o=mk('option','',n);o.value=v;s.append(o)});s.value=tDir}
 $('#tf').placeholder=TEXTS.length>1?'Caută în '+fmtN(TEXTS.length)+' titluri și versuri…':'Caută în titluri și versuri…';
 let a=sortedTexts();if(tDir)a=a.filter(t=>t.dir===tDir);if(f){const ti=[],ve=[];a.forEach(t=>{const h=hay(t);if(h.t.includes(f))ti.push(t);else if(h.v.includes(f))ve.push(t)});a=[...ti,...ve]}
 l.textContent='';if(!a.length)l.append(mk('p','hint pad',TEXTS.length?'Nimic găsit.':'Adaugă o cântare cu „Nou” sau importă tot folderul cu „Importă”. Poți și să tragi folderul aici.'));
 let n=0;const more=k=>{const fr=document.createDocumentFragment();a.slice(n,n+k).forEach(t=>fr.append(textRow(t)));n+=k;l.append(fr)};more(Math.max(120,had));l.scrollTop=top;
 l.onscroll=()=>{if(n<a.length&&l.scrollTop+l.clientHeight>l.scrollHeight-500)more(120)}}
var newId=()=>Date.now().toString(36)+Math.random().toString(36).slice(2,6);
function editText(t){const isNew=!t,o=mk('div','dlgo'),d=mk('div','dlg wide'),ti=mk('input'),ta=mk('textarea'),info=mk('span','hint'),row=mk('div','drow'),sv=mk('button','go','Salvează'),cl=mk('button','','Anulează');
 ti.type='text';ti.placeholder='Titlu';ti.id='txTitle';ta.id='txBody';ta.rows=14;ta.placeholder='Strofa 1, rândul 1\nStrofa 1, rândul 2\n\n[Refren]\nUn rând gol începe un diapozitiv nou.';ti.value=t?t.title:'';ta.value=t?t.body:'';
 const upd=()=>{info.textContent=slides(ta.value).length+' diapozitive'};ta.oninput=upd;upd();const close=()=>o.remove();
 sv.onclick=()=>{const title=ti.value.trim()||slides(ta.value)[0]?.text.split('\n')[0].slice(0,60);if(!title){ti.focus();return}if(isNew){t={id:newId(),title,body:ta.value};TEXTS.push(t)}else Object.assign(t,{title,body:ta.value});tSel=t.id;saveTexts();close();openText(t);say('Text salvat: '+title)};
 cl.onclick=close;row.append(info);if(!isNew){const del=mk('button','stop','Șterge');del.onclick=async()=>{const r=await dlg({title:'Șterge textul',body:'Ștergi „'+t.title+'”?',buttons:[{label:'Șterge',value:1,danger:true},{label:'Anulează',value:null}]});if(r.value){TEXTS=TEXTS.filter(x=>x!==t);saveTexts();close()}};row.append(del)}
 row.append(cl,sv);d.append(mk('h3','',isNew?'Text nou':'Editează textul'),ti,ta,row);o.append(d);document.body.append(o);setTimeout(()=>(isNew?ti:ta).focus(),50)}
