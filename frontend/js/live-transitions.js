/* Scriptora – tranziții pentru verse (Web Animations API) și previzualizare */
const FX={
 'fade':       {in:{opacity:[0,1]},out:{opacity:[1,0]}},
 'slide-up':   {in:{opacity:[0,1],transform:['translateY(44px)','none']},out:{opacity:[1,0],transform:['none','translateY(-32px)']}},
 'slide-down': {in:{opacity:[0,1],transform:['translateY(-44px)','none']},out:{opacity:[1,0],transform:['none','translateY(32px)']}},
 'slide-left': {in:{opacity:[0,1],transform:['translateX(60px)','none']},out:{opacity:[1,0],transform:['none','translateX(-45px)']}},
 'slide-right':{in:{opacity:[0,1],transform:['translateX(-60px)','none']},out:{opacity:[1,0],transform:['none','translateX(45px)']}},
 'push-up':    {in:{opacity:[0,1],transform:['translateY(18vh)','none']},out:{opacity:[1,0],transform:['none','translateY(-18vh)']}},
 'push-left':  {in:{opacity:[0,1],transform:['translateX(18vw)','none']},out:{opacity:[1,0],transform:['none','translateX(-18vw)']}},
 'push-right': {in:{opacity:[0,1],transform:['translateX(-18vw)','none']},out:{opacity:[1,0],transform:['none','translateX(18vw)']}},
 'zoom-in':    {in:{opacity:[0,1],transform:['scale(.86)','none']},out:{opacity:[1,0],transform:['none','scale(1.08)']}},
 'zoom-out':   {in:{opacity:[0,1],transform:['scale(1.16)','none']},out:{opacity:[1,0],transform:['none','scale(.9)']}},
 'pop':        {ease:'cubic-bezier(.34,1.56,.64,1)',in:{opacity:[0,1],transform:['scale(.76)','none']},out:{opacity:[1,0],transform:['none','scale(.86)']}},
 'shrink':     {in:{opacity:[0,1],transform:['scale(1.3)','none']},out:{opacity:[1,0],transform:['none','scale(.75)']}},
 'blur':       {in:{opacity:[0,1],filter:['blur(18px)','blur(0px)']},out:{opacity:[1,0],filter:['blur(0px)','blur(14px)']}},
 'blur-zoom':  {in:{opacity:[0,1],filter:['blur(16px)','blur(0px)'],transform:['scale(.92)','none']},out:{opacity:[1,0],filter:['blur(0px)','blur(14px)'],transform:['none','scale(1.06)']}},
 'reveal-h':   {in:{opacity:[0,1],clipPath:['inset(0 50% 0 50%)','inset(0 0% 0 0%)']},out:{opacity:[1,0],clipPath:['inset(0 0% 0 0%)','inset(0 50% 0 50%)']}},
 'reveal-v':   {in:{opacity:[0,1],clipPath:['inset(50% 0 50% 0)','inset(0% 0 0% 0)']},out:{opacity:[1,0],clipPath:['inset(0% 0 0% 0)','inset(50% 0 50% 0)']}},
 'cinema':     {in:{opacity:[0,1],clipPath:['inset(46% 0 46% 0)','inset(0% 0 0% 0)'],transform:['scale(1.05)','none']},out:{opacity:[1,0],clipPath:['inset(0% 0 0% 0)','inset(46% 0 46% 0)']}},
 'flip-x':     {in:{opacity:[0,1],transform:['perspective(1000px) rotateX(70deg)','perspective(1000px) rotateX(0deg)']},out:{opacity:[1,0],transform:['perspective(1000px) rotateX(0deg)','perspective(1000px) rotateX(-60deg)']}},
 'flip-y':     {in:{opacity:[0,1],transform:['perspective(1000px) rotateY(-70deg)','perspective(1000px) rotateY(0deg)']},out:{opacity:[1,0],transform:['perspective(1000px) rotateY(0deg)','perspective(1000px) rotateY(60deg)']}},
 'tilt':       {in:{opacity:[0,1],transform:['perspective(900px) rotateX(24deg) translateY(34px) scale(.94)','none']},out:{opacity:[1,0],transform:['none','perspective(900px) rotateX(-18deg) translateY(-24px)']}},
 'rotate':     {in:{opacity:[0,1],transform:['rotate(-5deg) scale(.92)','none']},out:{opacity:[1,0],transform:['none','rotate(4deg) scale(.94)']}},
 'swing':      {ease:'cubic-bezier(.25,1.45,.5,1)',in:{opacity:[0,1],transformOrigin:['50% 0','50% 0'],transform:['rotate(8deg)','rotate(0deg)']},out:{opacity:[1,0],transform:['none','translateY(20px)']}},
 'drop':       {ease:'cubic-bezier(.34,1.45,.64,1)',in:{opacity:[0,1],transform:['translateY(-70px) scale(.95)','none']},out:{opacity:[1,0],transform:['none','translateY(50px)']}},
 'none':       null
};
function runAnim(el,kf,ms,ease){
 if(!el.animate||ms<=0||!kf)return Promise.resolve();
 return el.animate(kf,{duration:ms,easing:ease||'cubic-bezier(.22,1,.36,1)',fill:'none'}).finished.catch(()=>{});
}
function setVerseContent(st){const q=S&&S.settings.quotes&&st.kind!=='text',Q=x=>q?'„'+x+'”':x,many=st.texts&&st.texts.length>1;
 txt.textContent='';txt.className=(many?'multi '+(st.multi==='columns'?'cols':'rows'):'')+(st.kind==='text'?' pre':'');let first=txt;
 if(many)st.texts.forEach((t,i)=>{const d=document.createElement('div'),n=document.createElement('small'),p=document.createElement('div');d.className='tv';n.textContent=t.name;p.className='tt';d.append(n,p);txt.append(d);
  if(i)p.textContent=Q(t.text);else{first=p;fillWords(p,Q(t.text),st)}});
 else fillWords(txt,Q(st.text),st);
 $('#ref').textContent=st.label;fit();startRead(first,st)}
window.previewTransition=async function(tr){
 if(!S)return;const fx=FX[tr]||FX.fade,dur=tr==='none'?0:(S.settings.fade??500);
 if(S.visible&&vEl.classList.contains('on')){
  if(fx&&dur>0){await runAnim(vEl,fx.out,Math.round(dur*0.42),'ease-in');runAnim(vEl,fx.in,Math.round(dur*0.65),fx.ease)}
 }else{
  const wasC=cEl.classList.contains('on');cEl.classList.remove('on');
  setVerseContent(DEMO_V);
  vEl.classList.add('on');
  if(fx&&dur>0)await runAnim(vEl,fx.in,dur,fx.ease);
  await new Promise(r=>setTimeout(r,650));
  if(S.visible)return;
  if(fx&&dur>0)await runAnim(vEl,fx.out,Math.round(dur*0.45),'ease-in');
  vEl.classList.remove('on');
  if(wasC||S.settings.idleMode==='clock'){cEl.classList.add('on');if(fx&&dur>0)runAnim(cEl,fx.in,dur,fx.ease)}
 }
};
