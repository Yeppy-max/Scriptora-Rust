/* Scriptora – navigarea: cărți, versete, rezultate, diapozitive de text; selecție pe interval; proiectare */
const SUP='⁰¹²³⁴⁵⁶⁷⁸⁹',sup=n=>String(n).replace(/\d/g,d=>SUP[+d]);
var many=()=>(STS.mainBibles||[]).length>0;   /* traduceri alese explicit: textul îl compune motorul */
let pages=null;   /* text lung împărțit: {label,ref,kind,list,i} */
var lab=it=>mode==='chapter'?cur.bookName+' '+cur.chapter+':'+it.v:mode==='text'?cur.title:it.bookName+' '+it.chapter+':'+it.verse;
var refOf=it=>mode==='text'?null:mode==='chapter'?{book:cur.book,chapter:cur.chapter,verse:it.v}:{book:it.book,chapter:it.chapter,verse:it.verse};
/* Selecția curentă ca element de proiectat (un verset, un interval sau un diapozitiv) */
function selItem(){const a=Math.min(idx,idx2<0?idx:idx2),b=Math.max(idx,idx2);if(!items[a])return null;const it=items[a];
 if(mode==='text')return{label:cur.title,text:it.text,kind:'text'};
 if(mode!=='chapter'||b===a||b<0)return{label:lab(it),text:it.text,ref:refOf(it)};
 const part=items.slice(a,b+1),n=STS.vnum!==false;
 return{label:cur.bookName+' '+cur.chapter+':'+it.v+'-'+part[part.length-1].v,text:part.map(x=>(n?sup(x.v)+'\u00a0':'')+x.text).join(' '),ref:{...refOf(it),to:part[part.length-1].v}}}
/* Împarte un text lung în pagini, la sfârșit de propoziție dacă se poate */
function paginate(t,max){const out=[];let s=t.trim();while(s.length>max){const w=s.slice(0,max+1);let c=Math.max(w.lastIndexOf('. '),w.lastIndexOf('; '),w.lastIndexOf('? '),w.lastIndexOf('! '))+1;if(c<max*.45)c=w.lastIndexOf(', ')+1;if(c<max*.45)c=w.lastIndexOf(' ');if(c<=0)c=max;out.push(s.slice(0,c).trim());s=s.slice(c).trim()}if(s)out.push(s);return out}
function project(it){if(!it||!(it=applyFilter('project',it)))return false;if(frozen){say('❄ Înghețat – apasă Freeze pentru a continua');return false}
 const max=UI.pageLen|0,l=max>=80&&it.kind!=='text'&&!many()?paginate(it.text,max):[it.text];pages=l.length>1?{...it,list:l,i:0}:null;
 send(it,l[0]);pushHist(it);ensureLive();emit('shown',it);return true}
function send(it,text){last={visible:true,label:it.label,text,ref:it.ref||null,kind:it.kind||'verse'};
 postJson('/api/state',{visible:true,label:it.label,text,ref:it.ref||null,kind:it.kind||'verse'});now()}
function turnPage(d){if(!pages||!last.visible||pages.label!==last.label)return false;const n=pages.i+d;if(n<0||n>=pages.list.length)return false;if(frozen)return true;pages.i=n;send(pages,pages.list[n]);say(pages.label+' · pagina '+(n+1)+' din '+pages.list.length);return true}
function hlText(el,text,spans){if(!spans||!spans.length){el.textContent=text;return}let p=0;spans.forEach(([a,b])=>{if(a<p)return;el.append(text.slice(p,a),mk('mark','',text.slice(a,b)));p=b});el.append(text.slice(p))}
function renderBooks(){const f=norm($('#bf').value),box=$('#books');box.textContent='';let sec=-1;
 books.forEach(b=>{if(f&&!norm(b.name).includes(f))return;const s=b.i<39?0:1;
  if(s!==sec){sec=s;box.append(mk('div','sec',s?'Noul Testament':'Vechiul Testament'))}
  const d=mk('div','bk'+(bk&&bk.code===b.code?' on':''),b.name);d.onclick=()=>{loadChapter(b.code,b.chs[0],1,false);q.focus()};box.append(d)})}
async function doSearch(approx){const v=$('#sq').value.trim();if(!v)return;const rg=$('#sr').value==='book'&&bk?bk.code:$('#sr').value;
 let r=approx?[]:await list('/api/search?'+new URLSearchParams({q:v,range:rg,accent:+$('#sa').checked,whole:+$('#sw').checked,wild:+$('#sx').checked}));
 if(!r.length){r=await list('/api/smart?q='+encodeURIComponent(v));if(r.length){showResults(r,'aproximative');return}}
 if(r.length)showResults(r);else say('Nicio potrivire pentru „'+v+'”',1)}
function hide(){last.visible=false;postJson('/api/state',{visible:false});now();emit('hidden')}
function resync(){postJson('/api/state',{visible:last.visible,label:last.label,text:last.text,ref:last.ref||null,kind:last.kind||'verse'});say('Resincronizat cu ecranul de proiecție')}
/* Este acest rând pe ecran acum? */
function isOn(it){if(!last.visible||!it)return false;const r=last.ref;
 if(mode==='chapter')return!!(r&&cur&&r.book===cur.book&&r.chapter===cur.chapter&&it.v>=r.verse&&it.v<=(r.to||r.verse));
 if(mode==='text')return last.kind==='text'&&last.label===cur.title&&last.text===it.text;return!!(r&&r.book===it.book&&r.chapter===it.chapter&&r.verse===it.verse)}
function marks(){const a=Math.min(idx,idx2<0?idx:idx2),b=Math.max(idx,idx2);[...$('#list').children].forEach((c,i)=>{c.classList.toggle('sel',i>=a&&i<=b&&idx>=0);c.classList.toggle('on',isOn(items[i]))})}
function scrollSel(){$('#list').children[idx]?.scrollIntoView({block:'nearest'})}
function now(){$('#dot').classList.toggle('on',!!last.visible);$('#liveTxt').textContent=last.visible?(last.label?last.label+' — ':'')+last.text:'Ascuns';marks();renderFocus();renderNext()}
/* Ce urmează: operatorul vede dinainte ce apare la următoarea apăsare */
function renderNext(){const el=$('#nextTxt');let t='';if(pages&&last.visible&&pages.i<pages.list.length-1)t='pagina '+(pages.i+2)+': '+pages.list[pages.i+1];else{const it=items[Math.max(idx,idx2)+1];if(it&&idx>=0)t=(mode==='text'?it.text.split('\n')[0]:lab(it)+' — '+it.text)}
 el.textContent=t?'Urmează: '+t:''}
function showSel(){const it=selItem();if(!it){say('Nimic selectat – caută mai întâi o referință');return}project(it);marks();scrollSel()}
var navProj=()=>UI.navMode==='live'||(UI.navMode==='ifVisible'&&last.visible);
function renderList(){const l=$('#list');l.textContent='';l.scrollTop=0;$('#cPrev').hidden=$('#cNext').hidden=mode!=='chapter';l.classList.toggle('song',mode==='text');
 $('#vh').textContent=mode==='chapter'?(cur?cur.bookName+' '+cur.chapter:'Versete'):mode==='text'?'♪ '+cur.title:'Rezultate ('+items.length+')';
 const fr=document.createDocumentFragment();
 items.forEach((it,i)=>{const d=mk('div','card'),n=mk('div','cn'),cb=mk('div','cb'),b1=mk('button','pl','▶'),b2=mk('button','','+'),t=mk('div','ct'+(mode==='text'?' lines':''));
  const go=(proj,ext)=>{if(mode==='search'){loadChapter(it.book,it.chapter,it.verse,true,proj);return}if(ext&&idx>=0&&mode==='chapter')idx2=i;else{idx=i;idx2=-1}if(proj)showSel();else{marks();renderNext()}if(mode==='chapter')related()};
  b1.title='Proiectează';b2.title='Adaugă în program';cb.append(b1,b2);n.append(mk('div','cl',mode==='chapter'?cur.chapter+' : '+it.v:mode==='text'?(it.part||String(i+1)):it.bookName+' '+it.chapter+':'+it.verse),cb);
  if(it.score)n.append(mk('div','score',it.score+'%'));hlText(t,it.text,it.spans);
  b1.onclick=e=>{e.stopPropagation();go(true)};b2.onclick=e=>{e.stopPropagation();addProg(mode==='text'?{label:cur.title,text:it.text,kind:'text'}:{label:lab(it),text:it.text,ref:refOf(it)})};
  d.onclick=e=>{if(e.shiftKey)getSelection().removeAllRanges();go(UI.clickProject&&!e.shiftKey,e.shiftKey)};d.ondblclick=()=>go(true);d.append(n,t);fr.append(d)});l.append(fr);marks();renderNext();emit('list')}
function setChapter(r,sel,proj){fresh=false;mode='chapter';cur=r;items=r.verses.map(([v,text])=>({v,text}));idx=sel?Math.max(0,items.findIndex(i=>i.v===r.verse)):-1;idx2=sel&&r.to?items.findIndex(i=>i.v===r.to):-1;
 bk=books.find(b=>b.code===r.book)||bk;$('#nch').value=r.chapter;$('#nv').value=r.verse;renderBooks();renderList();
 if(sel){if(proj)showSel();$('#list').children[idx]?.scrollIntoView({block:'center'});related()}say(r.bookName+' '+r.chapter+' · '+items.length+' versete')}
async function loadChapter(book,ch,v,sel,proj,to){const r=await api(`/api/chapter?book=${book}&chapter=${ch}&verse=${v}`);if(r.type==='ref'){if(to)r.to=to;setChapter(r,sel,proj);return true}say(r.msg||r.error,1);return false}
function showResults(r,kind){fresh=false;mode='search';items=r;idx=-1;idx2=-1;renderList();say(r.length+' rezultate'+(kind?' '+kind+' – cele mai apropiate de ce ai scris':'')+' – ↑/↓ sau click')}
/* Căutarea din bara principală: referință, cuvinte, citat aproximativ, titlu de text */
async function submit(show){const v=q.value.trim();if(!v)return;fresh=false;show=show===true||UI.autoProject;const own=await applyFilterAsync('search',null,v);if(own===true)return;const r=own&&own.type?own:await api('/api/lookup?q='+encodeURIComponent(v));
 if(r.type==='ref'){setChapter(r,true,show);q.select();
  if(!show)say('Găsit: '+r.bookName+' '+r.chapter+':'+r.verse+(r.to?'-'+r.to:'')+' – apasă „Proiectează” / '+pretty(UI.kb.show))}
 else{const tx=findText(v);if(tx&&(r.type!=='search'||norm(tx.title)===norm(v))){openText(tx);q.select()}else if(r.type==='search'||r.type==='smart'){showResults(r.results,r.type==='smart'?'aproximative':'');q.select()}else say(r.msg||r.error,1)}}
function view(){if(bk)loadChapter(bk.code,+$('#nch').value||1,+$('#nv').value||1,true,true)}
function move(d){fresh=false;if(turnPage(d)){renderNext();return}if(!items.length)return;const from=d>0?Math.max(idx,idx2):Math.min(idx,idx2<0?idx:idx2),ni=from+d;
 if(ni>=0&&ni<items.length){idx=ni;idx2=-1;if(navProj()&&mode!=='search')showSel();else{marks();scrollSel();renderNext()}if(mode==='chapter')related()}
 else if(mode==='chapter')chap(d);else if(mode==='text')say(d>0?'Sfârșitul textului':'Începutul textului')}
function extend(d){if(mode!=='chapter'||idx<0)return;const e=(idx2<0?idx:idx2)+d;if(e<0||e>=items.length)return;idx2=e===idx?-1:e;marks();$('#list').children[e]?.scrollIntoView({block:'nearest'});const s=selItem();say('Selectat: '+s.label)}
function chap(d){if(mode!=='chapter'||!cur||!bk)return;const n=cur.chapter+d;if(n>=bk.chs[0]&&n<=bk.chs[bk.chs.length-1])loadChapter(cur.book,n,d>0?1:-1,true,navProj())}
function toggleFreeze(){frozen=!frozen;const b=$('#bFreeze');b.classList.toggle('on-btn',frozen);b.textContent=frozen?'❄ Înghețat':'❄ Freeze';say(frozen?'Înghețat – proiecția nu se schimbă':'Freeze oprit')}
/* Versete înrudite, pe măsură ce navighezi (fără internet) */
let relT=0;
function related(){clearTimeout(relT);if(!UI.layout.p.rel.vis)return;relT=setTimeout(async()=>{const it=items[idx];if(mode!=='chapter'||!it)return;const r=await list(`/api/related?book=${cur.book}&chapter=${cur.chapter}&verse=${it.v}`),l=$('#rel');l.textContent='';
 if(!r.length){l.append(mk('p','hint','Niciun verset apropiat.'));return}
 r.forEach(x=>{const d=mk('div','ri'),b=mk('button','mini','▶'),t=mk('div','rt');t.append(mk('b','',x.bookName+' '+x.chapter+':'+x.verse),mk('span','',x.text));b.title='Proiectează';b.onclick=e=>{e.stopPropagation();project({label:x.bookName+' '+x.chapter+':'+x.verse,text:x.text,ref:{book:x.book,chapter:x.chapter,verse:x.verse}})};d.append(t,b);d.onclick=()=>loadChapter(x.book,x.chapter,x.verse,true,false);l.append(d)})},140)}
