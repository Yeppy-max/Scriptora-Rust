/* Scriptora – aranjarea panoului cu mouse-ul: coloanele se lățesc trăgând de spațiul dintre ele; în modul „Aranjează” panourile se mută, se înalță și se ascund */
let arr=false,dragP='';
const app=$('#app');
function arrange(on){arr=on===undefined?!arr:on;document.body.classList.toggle('arr',arr);$('#bArr').classList.toggle('on',arr);$('#arrBar')?.remove();
 PANELS.forEach(([id])=>{const el=PEL[id];el.draggable=arr;el.querySelectorAll(':scope>.ah').forEach(x=>x.remove());if(!arr)return;const h=mk('div','ah'),x=mk('button','mini','Ascunde'),s=mk('i','as');x.onclick=e=>{e.stopPropagation();UI.layout.p[id].vis=0;applyLayout();saveUI();arrange(true)};s.title='Trage pentru înălțime · dublu-click = automat';
  s.onpointerdown=e=>{e.preventDefault();e.stopPropagation();el.draggable=false;const y=e.clientY,h0=el.offsetHeight;s.setPointerCapture(e.pointerId);s.onpointermove=m=>{const v=Math.max(70,Math.round(h0+m.clientY-y)),pr=el.parentElement.classList.contains('pair')?[el.parentElement.dataset.a,el.parentElement.dataset.b]:[id];pr.forEach(k=>{UI.layout.p[k].h=v});applyLayout()};s.onpointerup=()=>{s.onpointermove=null;el.draggable=true;saveUI()}};
  s.ondblclick=()=>{UI.layout.p[id].h=DEF_UI.layout.p[id].h||0;applyLayout();saveUI()};h.append(mk('b','',PANELS.find(p=>p[0]===id)[1]),x,s);el.append(h)});
 if(!arr)return;const b=mk('div');b.id='arrBar';b.append(mk('span','','Trage panourile unde vrei. Marginea de jos schimbă înălțimea.'));
 PANELS.filter(([id])=>!UI.layout.p[id].vis).forEach(([id,n])=>{const c=mk('button','chip','+ '+n);c.onclick=()=>{UI.layout.p[id].vis=1;applyLayout();saveUI();arrange(true)};b.append(c)});
 const rs=mk('button','mini','Resetează'),ok=mk('button','go','Gata');rs.onclick=()=>{UI.layout=mergeUI({}).layout;applyAll();saveUI();arrange(true)};ok.onclick=()=>arrange(false);b.append(rs,ok);document.body.append(b)}
function hookPanel(id){const el=PEL[id];
 el.addEventListener('dragstart',e=>{if(!arr)return;dragP=id;e.dataTransfer.effectAllowed='move';e.dataTransfer.setData('text/plain',id);el.classList.add('moving')});
 el.addEventListener('dragend',()=>{dragP='';el.classList.remove('moving');document.querySelectorAll('.drop').forEach(x=>x.classList.remove('drop'))})}
PANELS.forEach(([id])=>hookPanel(id));
document.querySelectorAll('.stack').forEach((s,c)=>{
 s.addEventListener('dragover',e=>{if(!dragP)return;e.preventDefault();document.querySelectorAll('.drop').forEach(x=>x.classList.remove('drop'));(e.target.closest('.pnl')||s).classList.add('drop')});
 s.addEventListener('drop',e=>{if(!dragP)return;e.preventDefault();const L=UI.layout,over=e.target.closest('.pnl'),oid=over&&over.id.slice(2),P=L.p[dragP];if(oid===dragP)return;P.col=c;
  if(oid){const r=over.getBoundingClientRect(),after=e.clientY>r.top+r.height/2;P.o=L.p[oid].o+(after?1:-1)}else P.o=999;P.half=0;renum();applyLayout();saveUI();redrawAll()})});
/* lățimea coloanelor: oricând, trăgând de spațiul dintre coloane */
app.addEventListener('pointermove',e=>{if(e.buttons)return;app.style.cursor=e.target===app&&gutter(e.clientX)?'col-resize':''});
function gutter(x){const vis=[0,1,2,3].filter(c=>$('#s'+c).style.display!=='none'),fx=vis.includes(1)?1:vis[0];for(let i=0;i<vis.length-1;i++){const a=$('#s'+vis[i]).getBoundingClientRect(),b=$('#s'+vis[i+1]).getBoundingClientRect();if(x>=a.right-3&&x<=b.left+3)return{col:vis[i]<fx?vis[i]:vis[i+1],dir:vis[i]<fx?1:-1}}return null}
app.addEventListener('pointerdown',e=>{if(e.target!==app)return;const g=gutter(e.clientX);if(!g)return;e.preventDefault();const x=e.clientX,w=$('#s'+g.col).offsetWidth;app.setPointerCapture(e.pointerId);
 const mv=m=>{UI.layout.cols[g.col]=Math.max(150,Math.min(900,Math.round(w+(m.clientX-x)*g.dir)));applyLayout()},up=()=>{app.removeEventListener('pointermove',mv);app.removeEventListener('pointerup',up);saveUI()};app.addEventListener('pointermove',mv);app.addEventListener('pointerup',up)});
