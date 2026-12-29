/* Scriptora – potrivirea textului și randarea stării */
function fit(){if(!S)return;let lo=8,hi=innerHeight*S.settings.maxFont/100;
 for(let i=0;i<14;i++){const m=(lo+hi)/2;txt.style.fontSize=m+'px';
  if(txt.offsetHeight<=box.clientHeight&&txt.scrollWidth<=box.clientWidth)lo=m;else hi=m}
 txt.style.fontSize=lo+'px'}
/* Stilul textului: font propriu, grosime, contur, umbră, casetă în spatele textului */
let fontKey='';
function textStyle(s){const v=vEl.style,b=document.body.style;
 if(s.fontFile!==fontKey){fontKey=s.fontFile;$('#fontcss').textContent=s.fontFile?`@font-face{font-family:"ScriptoraFont";src:url("/media/${encodeURIComponent(s.fontFile)}")}`:'';if(s.fontFile&&document.fonts)document.fonts.load('40px ScriptoraFont').then(fit).catch(()=>{})}
 if($('#usercss').textContent!==s.liveCss)$('#usercss').textContent=s.liveCss;
 v.color=s.textColor;v.fontFamily=(s.fontFile?'"ScriptoraFont",':'')+s.fontFamily;v.flexDirection=s.labelPos==='top'?'column-reverse':'column';
 v.textShadow=s.shadow>0?`0 .04em .14em rgba(0,0,0,${s.shadow}),0 0 .5em rgba(0,0,0,${s.shadow*.35})`:'none';
 const t=txt.style;t.fontWeight=s.fontWeight;t.fontStyle=s.italic?'italic':'';t.textTransform=s.upper?'uppercase':'';t.lineHeight=s.lineH;t.letterSpacing=s.letterSp+'em';
 t.webkitTextStroke=s.stroke>0?s.stroke+'em '+s.strokeColor:'';t.paintOrder='stroke fill';
 txt.classList.toggle('boxed',s.boxOn);box.classList.toggle('boxed',s.boxOn);const c=rgb(s.boxColor).join();b.setProperty('--bx1',`rgba(${c},${s.boxOp})`);b.setProperty('--bx2',`rgba(${c},.72)`);b.setProperty('--bxr',s.boxRad+'vh');b.setProperty('--bxb',s.boxBlur+'px');
 box.style.alignItems={top:'flex-start',bottom:'flex-end'}[s.valign]||'center';$('#ref').style.fontSize=s.labelSize+'vh';
 b.setProperty('--hl',s.hlColor);document.body.dataset.hl=s.hlStyle;document.body.dataset.obs=s.obsPos;document.body.classList.toggle('obsbox',s.obsBox)}
async function render(st){if(DEMO){st={...st,visible:DEMO==='verse',...(DEMO==='verse'&&!st.visible?DEMO_V:{}),settings:{...st.settings,idleMode:'clock'}}}
 st=applyFilter('content',st);S=st;emit('settings',st.settings);const s=st.settings,an=$('#an'),lg=$('#logo'),tk=$('#tick'),sp=$('#tk'),tickOn=s.tickOn&&s.tickText;applyBg(s,!!st.visible);
 document.body.classList.toggle('black',!st.visible&&s.idleMode==='black');
 const wantClock=!st.visible&&s.idleMode==='clock',wantVerse=!!st.visible;
 textStyle(s);
 const k=s.boxW/100,kh=s.boxH/100;if(!OBS){vEl.style.left=s.boxX+'vw';vEl.style.top=s.boxY+'vh';vEl.style.width=s.boxW+'vw';vEl.style.height=s.boxH+'vh';
  vEl.style.padding=`${s.margin*.8*kh}vh ${s.margin*k}vw ${s.margin*.8*kh+(tickOn&&s.boxY+s.boxH>93?7:0)}vh`}
 txt.style.textAlign=$('#ref').style.textAlign=s.align;
 $('#ref').style.color=s.labelColor;$('#ref').style.display=s.showLabel?'block':'none';
 cEl.style.color=s.clockColor;cEl.style.fontFamily=s.clockFont||s.fontFamily;const P=POS[s.clockPos]||POS.c;cEl.style.alignItems=P[0];cEl.style.justifyContent=P[1];cEl.style.translate=s.clockX+'vw '+s.clockY+'vh';
 const al=s.clockStyle==='analog';$('#time').style.display=al?'none':'block';$('#time').style.fontSize=s.clockSize+'vh';
 an.style.display=al?'block':'none';an.style.width=an.style.height=(s.clockSize*1.8)+'vh';
 $('#date').style.fontSize=Math.max(3,s.clockSize*.19)+'vh';$('#date').style.display=s.showDate?'block':'none';
 $('#cd').style.fontSize=Math.max(3.5,s.clockSize*.22)+'vh';
 $('#brand').style.display=s.idleLogo?'block':'none';$('#title').textContent=s.title;$('#title').style.display=s.title?'block':'none';$('#title').style.fontSize=s.titleSize+'vh';
 if(s.logoOn&&s.logoFile){lg.src='/media/'+encodeURIComponent(s.logoFile);lg.style.display='block';lg.style.height=s.logoSize+'vh';
  lg.style.top=s.logoPos[0]==='t'?'3vh':'auto';lg.style.bottom=s.logoPos[0]==='b'?(tickOn?'9vh':'3vh'):'auto';
  lg.style.left=s.logoPos[1]==='l'?'3vw':'auto';lg.style.right=s.logoPos[1]==='r'?'3vw':'auto';
  if(s.logoPos==='free'){lg.style.top=s.logoY+'vh';lg.style.left=s.logoX+'vw';lg.style.bottom=lg.style.right='auto'}}else lg.style.display='none';
 if(tickOn){tk.style.display='flex';if(sp.textContent!==s.tickText||sp.dataset.v!=s.tickSpeed){sp.textContent=s.tickText;sp.dataset.v=s.tickSpeed;
  sp.style.animation='none';void sp.offsetWidth;sp.style.animation='mq '+(innerWidth+sp.offsetWidth)/(s.tickSpeed*40)+'s linear infinite'}}else tk.style.display='none';

 const fx=FX[s.transition]||FX.fade,dur=s.transition==='none'?0:(s.fade??500);
 const key=wantVerse?(st.label+'\n'+st.text+'\n'+JSON.stringify(st.texts||[])+(st.multi||'')+st.kind):'';
 const wasVerse=vEl.classList.contains('on'),wasClock=cEl.classList.contains('on');
 const mySeq=++seq;

 if(wantVerse&&wasVerse&&lastKey!==key){
  lastKey=key;
  if(fx&&dur>0)await runAnim(vEl,fx.out,Math.round(dur*0.42),'ease-in');
  if(mySeq!==seq)return;
  setVerseContent(st);
  if(fx&&dur>0)runAnim(vEl,fx.in,Math.round(dur*0.65),fx.ease);
 }else if(wantVerse&&!wasVerse){
  lastKey=key;
  if(wasClock){cEl.classList.remove('on');if(fx&&dur>0)runAnim(cEl,fx.out,Math.round(dur*0.4),'ease-in')}
  setVerseContent(st);
  vEl.classList.add('on');
  if(fx&&dur>0)runAnim(vEl,fx.in,dur,fx.ease);
 }else if(!wantVerse&&wasVerse){
  lastKey='';
  if(fx&&dur>0)await runAnim(vEl,fx.out,Math.round(dur*0.45),'ease-in');
  if(mySeq!==seq)return;
  vEl.classList.remove('on');
  if(wantClock&&!wasClock){cEl.classList.add('on');if(fx&&dur>0)runAnim(cEl,fx.in,dur,fx.ease)}
 }else{
  lastKey=key;
  if(wantVerse)setVerseContent(st);
  vEl.classList.toggle('on',wantVerse);
  if(wantClock&&!wasClock){cEl.classList.add('on');if(fx&&dur>0)runAnim(cEl,fx.in,dur,fx.ease)}
  else cEl.classList.toggle('on',wantClock);
 }
 tick();daily();emit('render',st)}
