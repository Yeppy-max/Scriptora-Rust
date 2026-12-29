/* Scriptora – filele Teme, Aspect, Taste și Aranjare din setări */
function themeTab(){const w=mk('div'),g=mk('div','tgal'),ta=mk('textarea'),ex=mk('button','','Exportă tema curentă'),im=mk('button','','Importă din text');
 w.append(mk('div','sub','Teme gata făcute'),g);
 const add=(id,n,v,l)=>{const d=mk('div','tth'+(UI.theme===id?' sel':''),n);d.style.background=`linear-gradient(135deg,${v[0]} 0 38%,${v[11]} 38% 68%,${v[3]} 68%)`;
  if(l){d.style.color='#1b2540';d.style.textShadow='none'}d.onclick=()=>{UI.theme=id;UI.accent='';applyAll();saveUI();redrawAll()};g.append(d)};
 if(UI.custom){const T=derive(UI.custom.b);add('custom','✎ Personalizată',T.v,T.l)}
 Object.entries(THEMES).forEach(([id,T])=>add(id,T.n,T.v,T.l));
 w.append(mk('div','sub','Personalizează – alege-ți culorile'));const b0=curBase();
 ['Fundal pagină','Panouri','Accent','Evidențiere (versetul pe ecran)','Text','Antet panouri'].forEach((nm,i)=>{const l=mk('label','scard'),e=mk('input');l.append(mk('span','',nm));e.type='color';e.value=b0[i];
  e.oninput=()=>{const b=curBase();b[i]=e.value;UI.custom={b};UI.theme='custom';UI.accent='';applyAll();saveUI()};e.onchange=()=>redrawAll();l.append(e);w.append(l)});
 w.append(mk('div','sub','Partajare'),ta,ex,document.createTextNode(' '),im);ta.rows=3;ta.placeholder='Exportă aici tema ta sau lipește una primită…';
 ex.onclick=()=>{ta.value=JSON.stringify({nume:curTheme().n||'Personalizată',culori:curBase()});ta.select()};
 im.onclick=()=>{try{const d=JSON.parse(ta.value),c=d.culori||d.b;if(!Array.isArray(c)||c.length!==6||!c.every(x=>/^#[0-9a-f]{6}$/i.test(x)))throw 0;
  UI.custom={b:c.map(x=>x.toLowerCase())};UI.theme='custom';UI.accent='';applyAll();saveUI();redrawAll()}catch(e){ta.value='Format invalid. Exemplu: {"culori":["#0a1120","#101a2f","#3d8bff","#f5c542","#e6ebf5","#1b3a76"]}'}};
 return w}
function aspectTab(){const w=mk('div'),al=mk('label','scard'),acc=mk('input'),rs=mk('button','mini','↺');
 w.append(mk('div','sub','Text și densitate'),uc('Mărime text interfață','range','fs',[11,20,1]),
  uc('Font interfață','select','ff',[['','Implicit (sistem)'],['Georgia, serif','Georgia'],['"Trebuchet MS", sans-serif','Trebuchet'],['Verdana, sans-serif','Verdana'],['"Courier New", monospace','Monospace']]),
  uc('Densitate liste','select','dens',[['0.6','Compact'],['1','Normal'],['1.4','Aerisit']]),
  mk('div','sub','Mișcare și previzualizare'),uc('Animații în panou','select','anim',[['full','Complete'],['less','Discrete'],['off','Fără']]),uc('Previzualizare economică (consumă mult mai puțin)','check','eco'),uc('Arată ce urmează','check','showNext'),uc('Cuvintele de pe ecran, pentru evidențiere','check','showWords'),
  mk('div','sub','Panouri'),uc('Antet panouri','select','headStyle',[['gradient','Gradient'],['flat','Culoare plată'],['none','Fără fundal']]),
  uc('Umbre sub panouri','check','shadow'),uc('Rotunjire colțuri','range','radius',[0,28,1]),uc('Spațiu între panouri','range','gap',[0,24,1]),mk('div','sub','Accent'));
 al.append(mk('span','','Culoare accent (suprascrie tema)'));acc.type='color';acc.value=UI.accent||curTheme().v[3];
 acc.oninput=()=>{UI.accent=acc.value;applyAll();saveUI()};rs.title='Revino la accentul temei';rs.onclick=()=>{UI.accent='';applyAll();saveUI();redrawAll()};
 al.append(acc,rs);w.append(al);return w}
function kbTab(){const w=mk('div');
 w.append(mk('div','sub','Comportament'),uc('Deschide singură fereastra de proiecție când afișez ceva','check','autoLive'),uc('Proiectează automat la căutarea referinței','check','autoProject'),
  uc('Săgețile proiectează','select','navMode',[['ifVisible','Doar dacă e ceva pe ecran'],['live','Mereu'],['never','Niciodată (doar selectează)']]),
  uc('Click pe verset îl proiectează','check','clickProject'),uc('Tastarea merge direct în căutare','check','autoFocus'),uc('Sugestii în timp ce scrii','check','suggest'),uc('Împarte textele mai lungi de (0 = nu)','range','pageLen',[0,600,20]),mk('div','sub','Scurtături de taste'));
 w.append(mk('p','hint',kbNote||'Click pe o scurtătură, apoi apasă combinația dorită. Esc anulează; ↺ readuce valoarea implicită.'));
 ACT.forEach(([a,name])=>{const r=mk('div','kbrow'),b=mk('button','kbd',pretty(UI.kb[a])),rs=mk('button','mini','↺');
  b.onclick=()=>{capA=a;b.textContent='Apasă tastele…';b.classList.add('cap')};
  b.dataset.a=a;rs.onclick=()=>{UI.kb[a]=DEF_UI.kb[a];kbNote='';updateHint();saveUI();redrawAll()};r.append(mk('span','',name),b,rs);w.append(r)});
 return w}
function renum(){const L=UI.layout;[0,1,2,3].forEach(c=>{PANELS.map(p=>p[0]).filter(id=>L.p[id].col===c).sort((a,b)=>L.p[a].o-L.p[b].o).forEach((id,i)=>{L.p[id].o=i*10})})}
function shiftP(id,d){const L=UI.layout,ids=PANELS.map(p=>p[0]).filter(x=>L.p[x].col===L.p[id].col).sort((a,b)=>L.p[a].o-L.p[b].o),i=ids.indexOf(id),j=i+d;if(j<0||j>=ids.length)return;
 const t=L.p[id].o;L.p[id].o=L.p[ids[j]].o;L.p[ids[j]].o=t;renum();applyLayout();saveUI();redrawAll()}
function layoutTab(){const w=mk('div'),L=UI.layout,G=groupsOf(),fx=G[1].length?1:G.findIndex(g=>g.length);
 const ed=mk('button','go','◫ Aranjează direct cu mouse-ul');ed.style.maxWidth='none';ed.onclick=()=>{drawer(false);arrange(true)};w.append(ed,mk('p','hint','Mută, redimensionează sau ascunde fiecare panou. Înălțime 0 = automat. „½” = stă pe jumătate de lățime lângă panoul următor. O coloană fără panouri dispare.'),mk('div','sub','Lățimea coloanelor'));
 [0,1,2,3].forEach(i=>{const l=mk('label','scard'),wr=mk('div','rng-wrap'),e=mk('input'),sp=mk('span'),pv=mk('span','val-pill'),fl=i===fx,
  lt=()=>{sp.textContent='Coloana '+(i+1)+(fl?' (flexibilă)':'');pv.textContent=fl?'auto':L.cols[i]+' px'};
  lt();l.append(sp);e.type='range';e.min=120;e.max=700;e.step=10;e.value=L.cols[i]||300;e.disabled=fl;
  e.oninput=()=>{L.cols[i]=+e.value;lt();applyLayout();saveUI()};wr.append(e,pv);l.append(wr);w.append(l)});
 w.append(mk('div','sub','Panouri'));
 PANELS.forEach(([id,name])=>{const P=L.p[id],r=mk('div','lrow'),v=mk('input','sw'),sc=mk('select'),up=mk('button','mini','▲'),dn=mk('button','mini','▼'),hf=mk('input'),hh=mk('input'),hv=mk('span','',P.h||'auto');
  v.type='checkbox';v.checked=!!P.vis;v.onchange=()=>{P.vis=v.checked?1:0;applyLayout();saveUI();redrawAll()};
  [0,1,2,3].forEach(i=>{const o=mk('option','','Col. '+(i+1));o.value=i;sc.append(o)});sc.value=P.col;sc.onchange=()=>{P.col=+sc.value;P.o=999;renum();applyLayout();saveUI();redrawAll()};
  up.onclick=()=>shiftP(id,-1);dn.onclick=()=>shiftP(id,1);
  hf.type='checkbox';hf.checked=!!P.half;hf.title='Jumătate de lățime';hf.onchange=()=>{P.half=hf.checked?1:0;applyLayout();saveUI()};
  hh.type='range';hh.min=0;hh.max=900;hh.step=10;hh.value=P.h;hh.oninput=()=>{P.h=+hh.value;hv.textContent=P.h||'auto';applyLayout();saveUI()};
  r.append(v,mk('b','',name),sc,up,dn,hf,hh,hv);w.append(r)});
 const rb=mk('button','','↺ Resetează aranjamentul');rb.style.marginTop='10px';rb.onclick=()=>{UI.layout=mergeUI({}).layout;applyAll();saveUI();redrawAll()};w.append(rb);return w}
