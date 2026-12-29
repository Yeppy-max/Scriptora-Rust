/* Scriptora – cuvinte: evidențiere live, citire împreună (cuvintele se aprind în ritm) și mod memorare (cuvinte ascunse treptat).
   Textul simplu rămâne text simplu; se împarte în <span>-uri doar când una dintre funcții este folosită. */
var isNum=w=>/^[⁰¹²³⁴⁵⁶⁷⁸⁹]+$/.test(w);
var hiddenAt=(i,mask)=>((Math.imul(i+1,2654435761)>>>0)%100)<mask;
let readRaf=0;
function fillWords(el,text,st){
 const on=st&&((st.hl||[]).length||st.mask||st.read);
 if(!on){el.textContent=text;return}
 el.textContent='';let i=0;const hl=new Set(st.hl||[]);
 text.split(/(\s+)/).forEach(t=>{if(!t)return;if(/^\s+$/.test(t)){el.append(t);return}
  const s=document.createElement('span');s.className='w';s.textContent=t;if(hl.has(i))s.classList.add('hl');if(st.mask&&!isNum(t)&&hiddenAt(i,st.mask))s.classList.add('mk');i++;el.append(s)});
}
function startRead(el,st){
 cancelAnimationFrame(readRaf);el.classList.remove('reading');if(!st.read)return;
 const ws=[...el.querySelectorAll('.w')];if(!ws.length)return;
 /* durata fiecărui cuvânt ține de lungimea lui, deci ritmul sună natural */
 const w=ws.map(x=>isNum(x.textContent)?0:x.textContent.length+3+(/[.,;:!?]$/.test(x.textContent)?4:0)),sum=w.reduce((a,b)=>a+b,0)||1,total=ws.length/st.read.wpm*60000;
 let acc=0;const end=w.map(v=>(acc+=v/sum*total));el.classList.add('reading');
 (function step(){const t=Date.now()-st.read.t0;ws.forEach((x,i)=>{const from=i?end[i-1]:0;x.classList.toggle('rd',t>=from);x.classList.toggle('now',t>=from&&t<end[i])});
  if(t>total+1200){el.classList.remove('reading');return}readRaf=requestAnimationFrame(step)})();
}
