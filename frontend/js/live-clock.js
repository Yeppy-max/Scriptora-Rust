/* Scriptora – ceas digital/analogic, numărătoare inversă */
(function(){let h='';for(let i=0;i<12;i++)h+=`<line x1="0" y1="-88" x2="0" y2="${i%3?-80:-72}" stroke-width="${i%3?2:4}" transform="rotate(${i*30})"/>`;
 $('#an').innerHTML=h+'<line id="hh" y2="-48" stroke-width="7"/><line id="mh" y2="-72" stroke-width="5"/><line id="sh" y2="-80" stroke-width="2"/>'})();
function tick(){if(!S)return;const s=S.settings,d=new Date(),o={hour:s.format24?'2-digit':'numeric',minute:'2-digit',hour12:!s.format24};
 if(s.showSeconds)o.second='2-digit';let t=d.toLocaleTimeString('ro-RO',o);if(s.blinkColon&&d.getSeconds()%2)t=t.replace(':',' ');
 $('#time').textContent=t;$('#date').textContent=d.toLocaleDateString('ro-RO',DS[s.dateStyle]||DS.long);
 const sec=d.getSeconds(),m=d.getMinutes(),r=(id,a)=>$(id).setAttribute('transform','rotate('+a+')');
 r('#hh',(d.getHours()%12+m/60)*30);r('#mh',(m+sec/60)*6);r('#sh',sec*6);$('#sh').style.display=s.showSeconds?'':'none';
 let cd='';if(s.cdOn&&/^\d\d:\d\d$/.test(s.cdTime)){const[h,mm]=s.cdTime.split(':').map(Number),g=new Date(d);g.setHours(h,mm,0,0);const ms=g-d;
  if(ms>0){const n=Math.floor(ms/1000),H=Math.floor(n/3600),M=Math.floor(n%3600/60),p=x=>String(x).padStart(2,'0');cd=(s.cdLabel?s.cdLabel+' ':'')+(H?H+':':'')+p(M)+':'+p(n%60)}}
 $('#cd').textContent=cd;const fm=s.feast!=='off'?feastMessage(d,s.feast):'';$('#feast').textContent=fm;$('#feast').style.display=fm?'block':'none'}
/* Versetul zilei pe ecranul de așteptare: se schimbă la miezul nopții, din Biblia activă */
let dailyKey='';
async function daily(){const s=S.settings,el=$('#daily');el.style.display=s.daily?'block':'none';if(!s.daily)return;const k=new Date().toDateString();if(k===dailyKey)return;dailyKey=k;
 try{const r=await(await fetch('/api/lookup?q='+encodeURIComponent(dailyRef(new Date())))).json();if(r.type!=='ref'){el.textContent='';dailyKey='';return}
  el.textContent='„'+r.verses.filter(v=>v[0]>=r.verse&&v[0]<=(r.to||r.verse)).map(v=>v[1]).join(' ')+'” — '+r.bookName.replace(/ /g,'\u00a0')+'\u00a0'+r.chapter+':'+r.verse+(r.to?'-'+r.to:'')}catch(e){dailyKey=''}}
