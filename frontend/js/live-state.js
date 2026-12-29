/* Scriptora – starea ecranului de proiecție și modurile lui:
   ?pv=1 previzualizare economică (fără animații continue) · ?demo=verse|clock pentru editorul vizual · ?obs=1 fundal transparent pentru OBS */
var $=s=>document.querySelector(s),txt=$('#txt'),box=$('#box'),vid=$('#vid'),vEl=$('#verse'),cEl=$('#clock');
const QS=new URLSearchParams(location.search),PV=QS.get('pv')==='1',DEMO=QS.get('demo'),OBS=QS.get('obs')==='1';
let S=null,raf=0,ckey='',lastKey='',bgSig='',bgTok=0,bgFirst=true,seq=0,hid;
const DS={long:{weekday:'long',day:'numeric',month:'long',year:'numeric'},short:{weekday:'short',day:'numeric',month:'short'},num:{day:'2-digit',month:'2-digit',year:'numeric'}};
const POS={c:['center','center'],tl:['flex-start','flex-start'],tr:['flex-end','flex-start'],bl:['flex-start','flex-end'],br:['flex-end','flex-end'],bc:['center','flex-end'],tc:['center','flex-start']};
const DEMO_V={label:'Ioan 3:16',text:'Fiindcă atât de mult a iubit Dumnezeu lumea, că a dat pe singurul Lui Fiu, pentru ca oricine crede în El să nu piară, ci să aibă viața veșnică.'};
document.documentElement.classList.toggle('obs',OBS);document.body.classList.toggle('pv',PV);document.body.classList.toggle('obs',OBS);
