/* Scriptora – istoricul sesiunii (doar în memorie) și capitolele pentru transmisia video */
let JR=null;   /* {t0, list:[{t,label}]} cât timp transmisia este pornită */
try{JR=JSON.parse(sessionStorage.getItem('jurnal'))}catch(e){}
var keepJR=()=>{try{JR?sessionStorage.setItem('jurnal',JSON.stringify(JR)):sessionStorage.removeItem('jurnal')}catch(e){}};
async function loadHist(){const r=await api('/api/history');HIST=r.items||[];renderHist()}
function renderHist(){const l=$('#hist');l.textContent='';if(!HIST.length)l.append(mk('p','hint pad','Ce proiectezi apare aici, până închizi aplicația.'));
 HIST.forEach(h=>{const d=mk('div','pi',(h.kind==='text'?'♪ ':'')+(h.label||h.text.split('\n')[0]));d.title=h.text;d.onclick=()=>project(h);l.append(d)});
 $('#jrBtn').classList.toggle('on',!!JR);$('#jrBtn').textContent=JR?'⏺ '+JR.list.length+' cap.':'⏱ Capitole'}
function pushHist(it){const h={label:it.label,text:it.text,...(it.ref?{ref:it.ref}:{}),...(it.kind==='text'?{kind:'text'}:{})};HIST=[h,...HIST.filter(x=>x.label!==h.label||x.text!==h.text)].slice(0,60);
 if(JR&&JR.list[JR.list.length-1]?.label!==it.label){JR.list.push({t:Date.now()-JR.t0,label:it.label});keepJR()}renderHist();postJson('/api/history',h)}
async function clearHist(){await postJson('/api/history/clear');HIST=[];renderHist();say('Istoricul a fost șters.')}
/* Capitole YouTube: primul la 0:00, fiecare de cel puțin 10 secunde (cerința platformei) */
function chapters(j){const f=t=>{const s=Math.floor(t/1000),h=Math.floor(s/3600),m=Math.floor(s%3600/60),p=x=>String(x).padStart(2,'0');return h?h+':'+p(m)+':'+p(s%60):m+':'+p(s%60)},out=[{t:0,label:'Început'}];
 j.list.forEach(x=>{const l=out[out.length-1];if(x.t-l.t<10000){if(out.length>1||x.t<10000)l.label=x.label}else out.push({...x})});return out.map(x=>f(x.t)+' '+x.label).join('\n')}
async function journal(){if(!JR){JR={t0:Date.now(),list:[]};keepJR();renderHist();say('Transmisie pornită: apasă din nou la final pentru capitolele video');return}
 const txt=chapters(JR),r=await dlg({title:'Capitole pentru video',body:'Lipește-le în descrierea transmisiei; YouTube le transformă în capitole.',pre:txt,buttons:[{label:'Copiază',value:'c',primary:true},{label:'Încheie transmisia',value:'x',danger:true},{label:'Închide',value:null}]});
 if(r.value==='c'){try{await navigator.clipboard.writeText(txt);say('Capitole copiate')}catch(e){say('Selectează textul și copiază-l manual',1)}}if(r.value==='x'){JR=null;keepJR();renderHist()}}
