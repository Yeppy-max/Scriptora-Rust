/* Scriptora – editor vizual: caseta versetului, ceasul și logo-ul se mută și se redimensionează direct pe imaginea proiecției */
let ED=null;
const EDIT={verse:{t:'Verset',set:[['maxFont','Mărime maximă','range',[4,20,0.5]],['fontWeight','Grosime','select',[[300,'Subțire'],[400,'Normal'],[600,'Semi-aldin'],[700,'Aldin']]],['align','Aliniere','select',[['center','Centru'],['left','Stânga'],['right','Dreapta']]],['valign','Pe verticală','select',[['top','Sus'],['center','Centru'],['bottom','Jos']]],['margin','Margini','range',[0,20,1]],['labelPos','Referința','select',[['bottom','Sub text'],['top','Deasupra']]],['labelSize','Mărime referință','range',[2,12,0.5]],['textColor','Culoare','color'],['boxOn','Casetă','check'],['boxOp','Opacitate casetă','range',[0,1,0.05]]]},
 clock:{t:'Ceas',set:[['clockStyle','Stil','select',[['digital','Digital'],['analog','Analogic']]],['clockSize','Mărime','range',[8,40,1]],['clockColor','Culoare','color'],['clockPos','Colț de pornire','select',POS],['showDate','Data','check'],['title','Mesaj','text'],['titleSize','Mărime mesaj','range',[2,14,1]],['daily','Versetul zilei','check']]},
 logo:{t:'Logo',set:[['logoOn','Vizibil','check'],['logoFile','Fișier','media'],['logoFile','Încarcă','upload'],['logoSize','Mărime','range',[4,60,1]],['logoPos','Poziție','select',CORN]]}};
function openEditor(m){if(ED)return;const o=mk('div','edo'),bar=mk('div','edbar'),st=mk('div','edst'),f=mk('iframe'),side=mk('div','edside'),g=mk('div','edg'),seg=mk('div','seg'),ok=mk('button','go','Gata'),un=mk('button','mini','↶ Anulează'),rs=mk('button','mini','Resetează poziția'),wrap=mk('div','edw');
 o.id='editor';f.tabIndex=-1;st.append(f,g);bar.append(seg,rs,un,ok);wrap.append(st,side);o.append(bar,wrap);document.body.append(o);ED={o,st,f,g,side,seg,mode:''};
 Object.entries(EDIT).forEach(([k,v])=>{const b=mk('button','',v.t);b.dataset.m=k;b.onclick=()=>edMode(k);seg.append(b)});
 un.onclick=()=>undo(false);ok.onclick=closeEditor;rs.onclick=()=>setS(ED.mode==='verse'?{boxX:0,boxY:0,boxW:100,boxH:100}:ED.mode==='clock'?{clockX:0,clockY:0}:{logoPos:'tr'});
 ED.ro=new ResizeObserver(edFit);ED.ro.observe(wrap);f.onload=()=>{edFit();clearInterval(ED&&ED.iv);if(ED)ED.iv=setInterval(edBox,200)};edMode(m||'verse')}
function closeEditor(){if(!ED)return;ED.ro.disconnect();clearInterval(ED.iv);ED.o.remove();ED=null;q.focus()}
function edMode(m){ED.mode=m;[...ED.seg.children].forEach(b=>b.classList.toggle('on',b.dataset.m===m));const src='/live?pv=1&demo='+(m==='verse'?'verse':'clock');if(ED.src!==src){ED.src=src;ED.f.src=src}
 ED.side.textContent='';ED.side.append(mk('p','hint',m==='verse'?'Trage caseta ca s-o muți, de colțuri ca s-o mărești. Textul se potrivește singur în ea.':m==='clock'?'Trage ceasul unde vrei; colțul îi schimbă mărimea.':'Trage logo-ul unde vrei; colțul îi schimbă mărimea.'));
 EDIT[m].set.forEach(it=>ED.side.append(ctl(it)));ED.side.querySelectorAll('.mediaSel').forEach(fillMediaSel);bindS(ED.side);applyVals(ED.side);edBox()}
function edFit(){if(!ED)return;const[x,y]=(STS.aspect||'16/9').split('/').map(Number),w=ED.st.parentElement,av=w.clientWidth-(innerWidth>900?300:0)-24,ah=(innerWidth>900?w.clientHeight:w.clientHeight*.55)-8,k=Math.min(av/x,ah/y);ED.st.style.width=Math.max(200,k*x)+'px';ED.st.style.height=Math.max(110,k*y)+'px';ED.f.style.height=1280*y/x+'px';ED.f.style.transform='scale('+ED.st.clientWidth/1280+')';edBox()}
/* dreptunghiul elementului, în procente din ecran */
function edRect(){const d=ED.f.contentDocument;if(ED.mode==='verse')return{x:STS.boxX,y:STS.boxY,w:STS.boxW,h:STS.boxH};if(!d||!d.body)return null;const W=ED.f.contentWindow.innerWidth,H=ED.f.contentWindow.innerHeight,
 els=ED.mode==='logo'?[d.querySelector('#logo')]:[...(d.querySelector('#clock')||d.body).children];let a=1e9,b=1e9,c=-1e9,e=-1e9;els.forEach(x=>{if(!x)return;const r=x.getBoundingClientRect();if(!r.width||!r.height)return;a=Math.min(a,r.left);b=Math.min(b,r.top);c=Math.max(c,r.right);e=Math.max(e,r.bottom)});return c<a?null:{x:a/W*100,y:b/H*100,w:(c-a)/W*100,h:(e-b)/H*100}}
function edBox(){if(!ED||ED.drag)return;const r=edRect();let b=ED.g.querySelector('.edb');if(!r){ED.g.textContent='';return}
 if(!b){b=mk('div','edb');['nw','ne','sw','se'].forEach(c=>{const h=mk('i',c);h.dataset.c=c;b.append(h)});b.onpointerdown=edDown;ED.g.append(b)}
 b.classList.toggle('one',ED.mode!=='verse');edPut(b,r)}
var edPut=(b,r)=>{b.classList.toggle('max-r',r.x+r.w>98.5);b.classList.toggle('max-b',r.y+r.h>97.5);b.style.left=r.x+'%';b.style.top=r.y+'%';b.style.width=r.w+'%';b.style.height=r.h+'%'};
var r1=v=>Math.round(v*10)/10,clamp=(v,a,b)=>Math.min(b,Math.max(a,v));
/* se prinde de margini, de centru și de treimi */
function snap(v,size,off){if(off)return[v,null];for(const t of[0,100/3,50,200/3,100])for(const p of[0,size/2,size])if(Math.abs(v+p-t)<1.1)return[t-p,t];return[v,null]}
function edGuide(x,y){ED.g.querySelectorAll('.eg').forEach(e=>e.remove());if(x!==null){const l=mk('div','eg v');l.style.left=x+'%';ED.g.append(l)}if(y!==null){const l=mk('div','eg h');l.style.top=y+'%';ED.g.append(l)}}
function edDown(e){e.preventDefault();const b=e.currentTarget,c=e.target.dataset.c,r0=edRect(),X=e.clientX,Y=e.clientY,W=ED.g.clientWidth,H=ED.g.clientHeight,s0={...STS};if(!r0)return;ED.drag=true;b.setPointerCapture(e.pointerId);
 b.onpointermove=m=>{const dx=(m.clientX-X)/W*100,dy=(m.clientY-Y)/H*100,r={...r0};let gx=null,gy=null;
  if(!c){[r.x,gx]=snap(r0.x+dx,r0.w,m.altKey);[r.y,gy]=snap(r0.y+dy,r0.h,m.altKey);
   if(ED.mode==='verse'){r.x=clamp(r.x,0,100-r.w);r.y=clamp(r.y,0,100-r.h);setS({boxX:r1(r.x),boxY:r1(r.y)})}
   else if(ED.mode==='clock')setS({clockX:r1(s0.clockX+r.x-r0.x),clockY:r1(s0.clockY+r.y-r0.y)});else setS({logoPos:'free',logoX:r1(r.x),logoY:r1(r.y)})}
  else if(ED.mode==='verse'){if(c.includes('w')){r.x=clamp(r0.x+dx,0,r0.x+r0.w-15);r.w=r0.x+r0.w-r.x}else r.w=clamp(r0.w+dx,15,100-r0.x);if(c.includes('n')){r.y=clamp(r0.y+dy,0,r0.y+r0.h-12);r.h=r0.y+r0.h-r.y}else r.h=clamp(r0.h+dy,12,100-r0.y);setS({boxX:r1(r.x),boxY:r1(r.y),boxW:r1(r.w),boxH:r1(r.h)})}
  else{const k=clamp(1+(c.includes('w')?-dx:dx)/r0.w,.2,5);if(ED.mode==='clock')setS({clockSize:Math.round(clamp(s0.clockSize*k,8,40))});else setS({logoSize:Math.round(clamp(s0.logoSize*k,4,60))});r.w=r0.w*k;r.h=r0.h*k;if(c.includes('w'))r.x=r0.x+r0.w-r.w;if(c.includes('n'))r.y=r0.y+r0.h-r.h}
  edPut(b,r);edGuide(gx,gy)};
 b.onpointerup=b.onpointercancel=()=>{b.onpointermove=null;ED.drag=false;edGuide(null,null);setTimeout(edBox,120)}}
