/* Scriptora – paleta de comenzi (Ctrl+P): orice acțiune, scenă, text, program sau setare, din câteva litere */
function palItems(){const out=ACTS.filter(a=>!['search','palette'].includes(a[0])).map(a=>({n:a[1],k:pretty(UI.kb[a[0]]),g:'Acțiune',f:ACTIONS[a[0]]}));
 (LAYS||[]).forEach((l,i)=>out.push({n:l.name,g:l.full?'Scenă':'Layout',k:i<9?'Alt+'+(i+1):'',f:()=>applyScene(l)}));
 UI.macros.forEach(m=>out.push({n:m.name,g:'Macro',k:pretty(m.key),f:()=>runMacro(m)}));TEXTS.forEach(t=>out.push({n:t.title,g:'Text',f:()=>openText(t)}));
 Object.keys(PROGS).forEach(k=>out.push({n:k,g:'Program',f:()=>{prog=cleanItems(PROGS[k]);ap.i=-1;saveProg();say('Program deschis: '+k)}}));
 TABS.forEach((T,i)=>{out.push({n:T.t,g:'Setări',f:()=>{tabI=i;drawer(true)}});(T.items||[]).forEach(it=>{if(it[2]!=='upload')out.push({n:it[1],g:'Setări · '+T.t,f:()=>openTabNamed(T.t,it[1])})})});
 Object.entries(THEMES).forEach(([id,T])=>out.push({n:'Tema '+T.n,g:'Aspect',f:()=>{UI.theme=id;UI.accent='';applyAll();saveUI()}}));return out}
/* potrivire: începutul cuvintelor întâi, apoi literele în ordine */
function palScore(n,f){if(!f)return 1;const i=n.indexOf(f);if(i===0)return 100;if(i>0)return n[i-1]===' '?80:60;let p=0;for(const c of f.replace(/\s/g,'')){p=n.indexOf(c,p)+1;if(!p)return 0}return 20}
function openPalette(){if($('#pal'))return;const o=mk('div','dlgo'),d=mk('div','palb'),i=mk('input'),l=mk('div','pall'),all=palItems().map(x=>({...x,s:norm(x.n)}));o.id='pal';i.type='text';i.placeholder='Scrie ce vrei să faci…';let cur=[],k=0;
 const close=()=>o.remove(),run=x=>{close();q.focus();if(x)x.f()},mark=()=>{[...l.children].forEach((c,j)=>c.classList.toggle('on',j===k));l.children[k]?.scrollIntoView({block:'nearest'})};
 const draw=()=>{const f=norm(i.value.trim());cur=all.map(x=>[palScore(x.s,f),x]).filter(x=>x[0]).sort((a,b)=>b[0]-a[0]).slice(0,40).map(x=>x[1]);k=0;l.textContent='';cur.forEach(x=>{const r=mk('div','palr');r.append(mk('b','',x.n),mk('span','',x.g),mk('kbd','',x.k&&x.k!=='—'?x.k:''));r.onclick=()=>run(x);l.append(r)});if(!cur.length)l.append(mk('p','hint pad','Nimic găsit.'));mark()};
 i.oninput=draw;i.onkeydown=e=>{e.stopPropagation();if(e.key==='Escape'){e.preventDefault();close();q.focus()}else if(e.key==='Enter'){e.preventDefault();run(cur[k])}else if(e.key==='ArrowDown'||e.key==='ArrowUp'){e.preventDefault();k=clamp(k+(e.key==='ArrowDown'?1:-1),0,cur.length-1);mark()}};
 o.onclick=e=>{if(e.target===o)close()};d.append(i,l);o.append(d);document.body.append(o);draw();i.focus()}
