/* Scriptora – dialoguri de confirmare/alegere */
function dlg({title,body,choices,buttons,pre}){return new Promise(res=>{
 const o=mk('div','dlgo'),d=mk('div','dlg'),row=mk('div','drow'),btns=[];let sel=null;
 const close=v=>{o.classList.add('out');setTimeout(()=>o.remove(),200);res({value:v,choice:sel})};
 d.append(mk('h3','',title));if(body)d.append(mk('p','',body));if(pre){const t=mk('textarea','dpre');t.value=pre;t.readOnly=true;t.rows=Math.min(12,pre.split('\n').length+1);d.append(t)}
 if(choices){const l=mk('div','dchoices');choices.forEach(c=>{const r=mk('div','dch');r.append(mk('b','',c.label),mk('span','',c.sub||''));
  r.onclick=()=>{sel=c.value;[...l.children].forEach(x=>x.classList.toggle('on',x===r));btns.forEach(b=>{if(b.needs)b.el.disabled=false})};l.append(r)});d.append(l)}
 buttons.forEach(b=>{const e=mk('button',b.primary?'go':b.danger?'stop':'',b.label);if(choices&&b.needs)e.disabled=true;e.onclick=()=>close(b.value);btns.push({el:e,needs:b.needs,primary:b.primary});row.append(e)});
 d.append(row);o.append(d);o.onclick=e=>{if(e.target===o)close(null)};document.body.append(o);
 setTimeout(()=>{const p=btns.find(x=>x.primary&&!x.el.disabled);if(p)p.el.focus()},60)})}
/* Întrebare scurtă cu un câmp de text; întoarce textul sau null */
function ask(title,ph,val){return new Promise(res=>{const o=mk('div','dlgo'),d=mk('div','dlg'),i=mk('input'),r=mk('div','drow'),ok=mk('button','go','Salvează'),no=mk('button','','Anulează'),end=v=>{o.remove();res(v)};
 i.type='text';i.id='askIn';i.placeholder=ph;i.value=val||'';i.maxLength=80;ok.onclick=()=>end(i.value.trim()||null);no.onclick=()=>end(null);i.onkeydown=e=>{e.stopPropagation();if(e.key==='Enter')ok.click();if(e.key==='Escape')no.click()};r.append(no,ok);d.append(mk('h3','',title),i,r);o.append(d);document.body.append(o);setTimeout(()=>i.select(),50)})}
