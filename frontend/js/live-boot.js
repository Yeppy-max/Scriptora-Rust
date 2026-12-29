/* Scriptora – pornirea ecranului de proiecție (rulează ultimul) */
livePlugins().then(()=>{const es=new EventSource('/api/events'+(QS.has('pv')||OBS||DEMO?'':'?live=1'));es.onmessage=e=>render(JSON.parse(e.data));es.addEventListener('plugins',()=>location.reload());es.addEventListener('plug',e=>{const m=JSON.parse(e.data);if(!m.rid)emitTo(m.id,'message',m.data,m.phone)})});
addEventListener('resize',()=>{ckey='';if(S){applyBg(S.settings,!!S.visible);fit()}});
document.fonts&&document.fonts.ready.then(fit);
setInterval(()=>{if(S&&cEl.classList.contains('on')){tick();daily()}},1000);
function fs(){document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen().catch(()=>{})}
$('#fsb').onclick=fs;
/* ecranul nu intră în repaus cât timp proiecția se vede (în Electron se ocupă aplicația) */
var awake=()=>{if(!PV&&navigator.wakeLock&&document.visibilityState==='visible')navigator.wakeLock.request('screen').catch(()=>{})};awake();document.addEventListener('visibilitychange',awake);
if(!PV){addEventListener('dblclick',fs);addEventListener('keydown',e=>{if(e.key==='f'||e.key==='F')fs()});
 addEventListener('mousemove',()=>{document.body.classList.remove('idle');clearTimeout(hid);hid=setTimeout(()=>document.body.classList.add('idle'),2000)})}
