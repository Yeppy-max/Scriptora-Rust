/* Scriptora – pluginurile de pe ecranul de proiecție: animații de fundal, tranziții, straturi, filtre pe conținut */
const BGX={},LSET={};   /* animații adăugate; setările înainte de prima stare */
function liveApp(p){const id=p.id;return withGet(plugBase(p,()=>S?S.settings:LSET),{preview:PV,demo:DEMO,obs:OBS,get state(){return S},
 addTransition:o=>{FX[id+'.'+o.id]={ease:o.ease,in:o.in,out:o.out}},
 /* draw(ctx, lățime, înălțime, ms, setări) – cel mult 30 de cadre pe secundă; în previzualizarea economică un singur cadru */
 addAnimation:o=>{BGX[id+'.'+o.id]=(...a)=>{try{o.draw(...a)}catch(e){plugErr(id,e);delete BGX[id+'.'+o.id]}}},
 /* un element propriu peste fundal: z 'back' (sub text) sau 'front' (peste tot) */
 layer(o={}){const d=document.createElement('div');d.className='plug-layer';d.dataset.plugin=id;d.style.zIndex=o.z==='front'?8:0;o.z==='front'?document.body.append(d):$('#bgs').after(d);return d}})}
async function livePlugins(){const l=(await plugList()).filter(p=>p.manifest.live||p.manifest.liveCss||p.manifest.transitions);if(!l.length)return;try{Object.assign(LSET,(await(await fetch('/api/state')).json()).settings)}catch(e){}
 for(const p of l){const app=liveApp(p);(Array.isArray(p.manifest.transitions)?p.manifest.transitions:[]).forEach(t=>{if(t&&t.id&&t.in&&t.out)app.addTransition(t)});await plugStart(p,app,p.manifest.live,p.manifest.liveCss)}}
