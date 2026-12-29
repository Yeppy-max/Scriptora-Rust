/* Scriptora – formatare și ajutoare pentru controale */
var fmtN=n=>Number(n||0).toLocaleString('ro-RO');
var fmtDate=s=>{try{return new Date(s).toLocaleString('ro-RO',{dateStyle:'medium',timeStyle:'short'})}catch(e){return s||'—'}};
var pfx=(o,P)=>Object.fromEntries(Object.entries(o).map(([k,v])=>[P+k,v]));
var isFont=f=>/\.(ttf|otf|woff2?)$/i.test(f);
function fillMediaSel(s){const font=s.dataset.s==='fontFile',v=s.value;s.textContent='';const a=mk('option','',font?'— (fontul de mai sus)':'—');a.value='';s.append(a);mediaFiles.filter(f=>isFont(f)===font).forEach(f=>s.append(mk('option','',f)));s.value=v}
function applyVals(root){root.querySelectorAll('[data-s]').forEach(el=>{if(el===document.activeElement)return;const v=STS[el.dataset.s];if(v===undefined)return;if(el.type==='checkbox')el.checked=!!v;else if(el.value!==String(v))el.value=v;
  if(el.type==='range'&&el.nextElementSibling&&el.nextElementSibling.classList.contains('val-pill'))el.nextElementSibling.textContent=fmtUnit(el.dataset.s,v)})}
