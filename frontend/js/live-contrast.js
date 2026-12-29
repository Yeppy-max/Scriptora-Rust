/* Scriptora – contrast automat: măsoară luminozitatea fundalului și întunecă (sau luminează) doar cât trebuie ca textul să fie lizibil */
var lin=v=>{v/=255;return v<=.03928?v/12.92:Math.pow((v+.055)/1.055,2.4)};
var lum=([r,g,b])=>.2126*lin(r)+.7152*lin(g)+.0722*lin(b);
var rgb=h=>[1,3,5].map(i=>parseInt(h.slice(i,i+2),16)||0);
var ratio=(a,b)=>(Math.max(a,b)+.05)/(Math.min(a,b)+.05);
/* Opacitatea minimă a stratului (pornind de la cea aleasă de utilizator) pentru raportul de contrast cerut */
function neededOverlay(textRgb,bgRgb,min,target=5.5){const L=lum(textRgb),light=L>.35;for(let a=min;a<=.92;a+=.02){const c=bgRgb.map(v=>light?v*(1-a):v+(255-v)*a);if(ratio(L,lum(c))>=target)return{a:Math.round(a*100)/100,light}}return{a:.92,light}}
let ctTimer=0,ctTok=0;
function sample(src){const c=document.createElement('canvas');c.width=32;c.height=18;const x=c.getContext('2d',{willReadFrequently:true});x.drawImage(src,0,0,32,18);const d=x.getImageData(0,0,32,18).data,p=[];for(let i=0;i<d.length;i+=4)p.push([d[i],d[i+1],d[i+2]]);return p}
/* Cazul cel mai greu: al 85-lea procent dintre pixelii cei mai apropiați de culoarea textului */
function worst(pixels,textRgb){const L=lum(textRgb),s=pixels.map(p=>[ratio(L,lum(p)),p]).sort((a,b)=>b[0]-a[0]);return s[Math.floor(s.length*.85)][1]}
function putOverlay(s,px){const t=rgb(s.textColor),o=neededOverlay(t,worst(px,t),s.overlay);$('#ov').style.background=o.light?`rgba(0,0,0,${o.a})`:`rgba(255,255,255,${o.a})`;document.body.dataset.overlay=o.a}
function fixContrast(s){clearInterval(ctTimer);const tok=++ctTok;if(!s.autoContrast){delete document.body.dataset.overlay;return}
 if(s.bgType==='media'&&s.media){
  if(vid.dataset.src){const f=()=>{try{if(vid.readyState>=2)putOverlay(s,sample(vid))}catch(e){}};f();ctTimer=setInterval(f,1500);return}
  const im=new Image();im.onload=()=>{if(tok===ctTok)try{putOverlay(s,sample(im))}catch(e){}};im.src='/media/'+encodeURIComponent(s.media);return}
 putOverlay(s,(s.bgType==='solid'?[s.color1]:s.bgType==='animated'?[s.color1,s.color2,s.color3]:[s.color1,s.color2]).map(rgb))}
