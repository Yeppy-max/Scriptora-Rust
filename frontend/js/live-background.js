/* Scriptora – fundaluri: culoare, gradient, imagine, video, animații */
function canvas(kind,s,own){cancelAnimationFrame(raf);const c=$('#cv'),x=c.getContext('2d'),spd=s.animSpeed;c.width=innerWidth;c.height=innerHeight;
 if(own){let l0=0;(function f(t){if(!PV)raf=requestAnimationFrame(f);if(t-l0<33&&!PV)return;l0=t;x.clearRect(0,0,c.width,c.height);x.save();own(x,c.width,c.height,t,s);x.restore()})(performance.now());return}
 const st=kind==='stars',P=Array.from({length:st?140:26},()=>({x:Math.random(),y:Math.random(),r:st?Math.random()*1.6+.4:Math.random()*60+20,v:Math.random()*.6+.2,p:Math.random()*6}));let last=0;
 (function f(t){if(!PV)raf=requestAnimationFrame(f);if(t-last<33&&!PV)return;last=t;x.clearRect(0,0,c.width,c.height);
  P.forEach(p=>{p.y-=p.v*.0004*spd*(st?.4:1);if(p.y<-.1)p.y=1.1;x.globalAlpha=st?.4+.6*Math.abs(Math.sin(t/1000*spd+p.p)):.12;
   x.fillStyle=st?'#fff':s.color3;x.beginPath();x.arc(p.x*c.width,p.y*c.height,p.r,0,7);x.fill()})})(performance.now())}
function paintBg(s){const bg=$('#bg'),kind=s.bgType==='animated'?s.anim:'',own=BGX[kind];let isVid=false;const b=document.body.style;
 b.setProperty('--c1',s.color1);b.setProperty('--c2',s.color2);b.setProperty('--c3',s.color3);b.setProperty('--dur',(20/s.animSpeed)+'s');b.setProperty('--fade',(s.fade??500)+'ms');
 bg.className=kind==='shift'?'shift':'';
 if(s.bgType==='gradient'||kind==='stars'||kind==='bokeh'||own)bg.style.background=`linear-gradient(${s.angle}deg,${s.color1},${s.color2})`;
 else if(kind==='shift')bg.style.background=`linear-gradient(${s.angle}deg,${s.color1},${s.color2},${s.color3},${s.color1})`;
 else if(s.bgType==='media'&&s.media){const u='/media/'+encodeURIComponent(s.media);
  if(/\.(mp4|webm|ogv|mkv|mov)$/i.test(s.media)){isVid=true;bg.style.background='#000';if(vid.dataset.src!==u){vid.src=u+(PV?'#t=0.1':'');vid.dataset.src=u;if(!PV)vid.play().catch(()=>{})}}
  else bg.style.background=`#000 center/cover no-repeat url("${u}")`}
 else bg.style.background=s.color1;
 $('#au').style.display=kind==='aurora'?'block':'none';
 if(kind==='stars'||kind==='bokeh'||own){const k=kind+s.color3+s.animSpeed+(own&&PV?JSON.stringify([s.plug,s.color1,s.color2]):'');if(k!==ckey){ckey=k;canvas(kind,s,own)}$('#cv').style.display='block'}
 else{cancelAnimationFrame(raf);ckey='';$('#cv').style.display='none'}
 vid.style.display=isVid?'block':'none';if(!isVid&&vid.dataset.src){vid.removeAttribute('src');vid.load();vid.dataset.src=''}
 $('#ov').style.background=`rgba(0,0,0,${s.overlay})`;fixContrast(s)}
function applyBg(s,vis){const I=!vis&&s.idleBg,g=k=>I?s['i'+k]:s[k],
 c={...s,bgType:g('bgType'),anim:g('anim'),animSpeed:g('animSpeed'),color1:g('color1'),color2:g('color2'),color3:g('color3'),angle:g('angle'),media:g('media'),overlay:g('overlay')},
 sig=JSON.stringify([c.bgType,c.anim,c.animSpeed,c.color1,c.color2,c.color3,c.angle,c.media]),box=$('#bgs'),tok=++bgTok;
 if(bgFirst||sig===bgSig||!(s.fade>0)){bgFirst=false;paintBg(c);bgSig=sig;box.style.opacity=1;return}
 box.style.opacity=0;setTimeout(()=>{if(tok!==bgTok)return;paintBg(c);bgSig=sig;box.style.opacity=1},s.fade/2)}
