/* Scriptora – mai multe traduceri pe același ecran (până la 4), în ordinea dorită, una sub alta sau pe coloane */
var setTrans=async(b,m)=>{await setS({mainBibles:b,mainMulti:m});redrawAll()};
function transTab(){const w=mk('div'),lib=(LIB&&LIB.bibles)||[],ids=(STS.mainBibles||[]).filter(id=>lib.some(b=>b.id===id)),multi=STS.mainMulti||'stack',nm=id=>lib.find(b=>b.id===id).name;
 w.append(mk('p','hint','Alege traducerile care apar pe ecran. Fără nicio alegere se folosește Biblia activă. Prima din listă este cea principală.'));
 if(LIB===null){refreshLib();return w}
 if(!ids.length)w.append(mk('div','bmsg info','Pe ecran apare Biblia activă: '+(lib.find(b=>b.active)?.name||'—')));
 ids.forEach((id,i)=>{const r=mk('div','urow'),a=mk('div','uact'),up=mk('button','mini','▲'),dn=mk('button','mini','▼'),x=mk('button','mini stop','Scoate'),sw=d=>{const n=ids.slice(),j=i+d;if(j<0||j>=n.length)return;[n[i],n[j]]=[n[j],n[i]];setTrans(n,multi)};
  up.disabled=!i;dn.disabled=i===ids.length-1;up.onclick=()=>sw(-1);dn.onclick=()=>sw(1);x.onclick=()=>setTrans(ids.filter(b=>b!==id),multi);a.append(up,dn,x);r.append(mk('span','num2',String(i+1)),mk('b','',nm(id)),a);w.append(r)});
 const av=lib.filter(b=>!ids.includes(b.id));
 if(ids.length<4&&av.length){const l=mk('label','scard'),s=mk('select'),o=mk('option','','Alege…');s.id='trAdd';o.value='';s.append(o);av.forEach(b=>{const p=mk('option','',b.name);p.value=b.id;s.append(p)});s.onchange=()=>s.value&&setTrans([...ids,s.value],multi);l.append(mk('span','','+ Adaugă o traducere'),s);w.append(l)}
 if(lib.length<2)w.append(mk('p','hint','Ai o singură Biblie instalată. Importă altă traducere din fila Biblie ca să le poți afișa împreună.'));
 if(ids.length>1){const l=mk('label','scard'),s=mk('select');s.id='trMode';[['stack','Una sub alta'],['columns','Una lângă alta (coloane)']].forEach(([v,t])=>{const o=mk('option','',t);o.value=v;s.append(o)});s.value=multi;s.onchange=()=>setTrans(ids,s.value);l.append(mk('span','','Așezare'),s);w.append(l)}
 return w}
