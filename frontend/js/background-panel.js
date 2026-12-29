/* Scriptora – panoul rapid Teme și fundaluri */
function renderThemes(s){const g=$('#themes'),idle=UI.bgTarget==='idle',P=idle?'i':'',pick=k=>s[P+k],on=idle?{idleBg:true}:{};g.textContent='';
 PRE.forEach(p=>{const d=mk('div','tt'),x=p.s;d.style.background=`linear-gradient(160deg,${x.color1},${x.color2})`;d.append(mk('b','',p.n));
  if(x.bgType==='animated')d.append(mk('i','','✦'));d.onclick=()=>{post({settings:{...on,...pfx({angle:160,...x},P)}});q.focus()};g.append(d)});
 mediaFiles.forEach(f=>{const v=/\.(mp4|webm|ogv|mkv|mov)$/i.test(f),d=mk('div','tt'+(pick('bgType')==='media'&&pick('media')===f?' sel':''));d.title=f;
  d.style.background=v?'#16213a':`#000 center/cover url("/media/${encodeURIComponent(f)}")`;if(v)d.append(mk('b','','▶ '+f));
  d.onclick=()=>{post({settings:{...on,...pfx({bgType:'media',media:f},P)}});q.focus()};g.append(d)})}
