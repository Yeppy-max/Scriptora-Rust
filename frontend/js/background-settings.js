/* Scriptora – fila Fundal: fundal pe moduri (afișare / idle) */
const BGKEYS=[['bgType','Tip fundal','select',[['solid','Culoare'],['gradient','Gradient'],['animated','Animat'],['media','Imagine/video/GIF']]],
 ['anim','Animație','select',[['aurora','Aurora'],['shift','Gradient viu'],['stars','Stele'],['bokeh','Bokeh']]],['animSpeed','Viteză animație','range',[0.2,3,0.1]],
 ['color1','Culoare 1','color'],['color2','Culoare 2','color'],['color3','Culoare accent','color'],['angle','Unghi gradient','range',[0,360,5]],
 ['media','Fișier media','media'],['media','Încarcă fișier','upload'],['overlay','Întunecare (overlay)','range',[0,0.9,0.05]]];
function sctl(P,it){const[k,l,t,o]=it,lab=ctl([P+k,l,t,o]);bindS(lab);return lab}
function bgTgtSync(){const idle=UI.bgTarget==='idle';$('#tgMain').classList.toggle('on',!idle);$('#tgIdle').classList.toggle('on',idle);renderThemes(STS)}
function bgTab(){const w=mk('div'),idle=UI.bgTarget==='idle',P=idle?'i':'',seg=mk('div','seg bgseg');
 [['main','Când se afișează un verset'],['idle','Când nu e afișat nimic']].forEach(([v,l])=>{const b=mk('button',(idle?v==='idle':v==='main')?'on':'',l);
  b.onclick=()=>{UI.bgTarget=v;saveUI();redrawAll();bgTgtSync()};seg.append(b)});
 w.append(seg,mk('p','hint',idle?'Fundalul de aici apare când nu e afișat niciun verset (după Esc / Ascunde), împreună cu ceasul și widgeturile.'
  :'Fundalul de aici apare cât timp un verset e pe ecran. Îl poți schimba oricând, chiar în timpul afișării – se aplică imediat.'));
 if(idle)w.append(sctl('',['idleBg','Folosește un fundal separat când nu e nimic afișat','check']));
 const body=mk('div','bgbody');if(idle&&!STS.idleBg)body.style.opacity='.5';
 const g=mk('div','gal');PRE.forEach(p=>{const d=mk('div','pre',p.n),s=p.s;d.style.background=`linear-gradient(160deg,${s.color1},${s.color2})`;if(s.bgType==='animated')d.append(mk('i','','✦'));
  d.onclick=()=>{post({settings:{...(idle?{idleBg:true}:{}),...pfx({angle:160,...s},P)}});q.focus()};g.append(d)});body.append(g);
 BGKEYS.forEach(it=>body.append(sctl(P,it)));w.append(body);w.querySelectorAll('.mediaSel').forEach(fillMediaSel);applyVals(w);return w}
