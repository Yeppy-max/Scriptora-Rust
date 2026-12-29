/* Scriptora – previzualizare Monitor, media și sincronizarea stării */
const pv=$('#pv'),ifr=$('#pvf');
let asp='16/9',pvSrc='';
function setPreview(){const u='/live?pv='+(UI.eco?1:0);if(u!==pvSrc){pvSrc=u;ifr.src=u}}
function fitPv(){const[x,y]=asp.split('/').map(Number);pv.style.aspectRatio=x+'/'+y;ifr.style.height=(1280*y/x)+'px';ifr.style.transform='scale('+pv.clientWidth/1280+')'}
async function loadMedia(){mediaFiles=await list('/api/media');tk='';document.querySelectorAll('.mediaSel').forEach(fillMediaSel);if(STS.bgType)renderThemes(STS)}
function sync(st){last={visible:st.visible,label:st.label,text:st.text,ref:st.ref,kind:st.kind};focusFrom(st);now();
 const flip=!!st.settings.idleBg!==!!STS.idleBg,s=STS=Object.assign({},st.settings,sPend||{});
 $('#sClock').classList.toggle('on',s.idleMode==='clock');$('#sBlack').classList.toggle('on',s.idleMode==='black');
 if(s.aspect!==asp){asp=s.aspect;fitPv()}
 const k=s.bgType+s.media+s.ibgType+s.imedia+UI.bgTarget+mediaFiles.join();if(k!==tk){tk=k;renderThemes(s)}
 let ch=flip;if(!uiTimer&&!(sPend&&sPend.ui)){const inc=mergeUI(s.ui);if(!same(inc,UI)){UI=inc;applyAll();ch=true}}
 document.querySelectorAll('.tr-card').forEach(c=>c.classList.toggle('sel',c.dataset.tr===(s.transition||'fade')));
 applyVals(document);if(ch)softRedraw();emit('settings',STS);emit('state',st)}
