/* Scriptora – schema setărilor: fonturi, tranziții, unități, file, presetări */
const FONTS=[['Georgia, serif','Georgia'],['system-ui, sans-serif','Sistem'],["'Times New Roman', serif",'Times'],['Arial, sans-serif','Arial'],["'Courier New', monospace",'Courier']];
const POS=[['c','Centru'],['tl','Stânga sus'],['tr','Dreapta sus'],['bl','Stânga jos'],['br','Dreapta jos'],['bc','Jos centru'],['tc','Sus centru']];
const CORN=[['tl','Stânga sus'],['tr','Dreapta sus'],['bl','Stânga jos'],['br','Dreapta jos'],['free','Liber (din Editor)']];
const TRANS=[
 ['fade','Fade','◐'],
 ['slide-up','Slide sus','↑'],
 ['slide-down','Slide jos','↓'],
 ['slide-left','Slide stânga','←'],
 ['slide-right','Slide dreapta','→'],
 ['push-up','Push sus','⤒'],
 ['push-left','Push stânga','⇤'],
 ['push-right','Push dreapta','⇥'],
 ['zoom-in','Zoom in','⊕'],
 ['zoom-out','Zoom out','⊖'],
 ['pop','Pop elastic','✦'],
 ['shrink','Shrink','⊡'],
 ['blur','Blur','◌'],
 ['blur-zoom','Blur + Zoom','◎'],
 ['reveal-h','Reveal oriz.','↔'],
 ['reveal-v','Reveal vert.','↕'],
 ['cinema','Cinema','▬'],
 ['flip-x','Flip 3D X','⇅'],
 ['flip-y','Flip 3D Y','⇄'],
 ['tilt','Tilt 3D','◰'],
 ['rotate','Rotate','↻'],
 ['swing','Swing',' pendulum'],
 ['drop','Drop','⤓'],
 ['none','Fără','⊘']
];
const UNITS={lineH:'',letterSp:' em',shadow:'',stroke:' em',labelSize:'%',boxOp:'',boxRad:'%',boxBlur:' px',readWpm:' cuv/min',pageLen:' lit.',margin:'%',maxFont:'%',fade:' ms',animSpeed:'×',angle:'°',overlay:'',clockSize:'%',titleSize:'%',tickSpeed:'',logoSize:'%',fs:' px',radius:' px',gap:' px'};
const TABS=[
 {t:'Afișare',ico:'🖥',post:['transitions'],items:[
  ['aspect','Raport ecran (previzualizare)','select',[['16/9','16:9'],['16/10','16:10'],['4/3','4:3'],['21/9','21:9']]],
  ['margin','Margini ecran','range',[0,20,1]],['align','Aliniere text','select',[['center','Centru'],['left','Stânga'],['right','Dreapta']]],
  ['maxFont','Mărime maximă font','range',[4,20,0.5]],['valign','Așezare pe verticală','select',[['top','Sus'],['center','Centru'],['bottom','Jos']]],['autoContrast','Contrast automat (întunecă fundalul doar cât trebuie)','check'],['idleMode','Când nu e verset','select',[['clock','Ceas / widgeturi'],['black','Black screen']]],
  ['fade','Durată tranziție','range',[100,2000,50]],
  ['obsPos','OBS: poziția benzii','select',[['bottom','Jos'],['top','Sus'],['full','Tot ecranul']]],['obsBox','OBS: fundal sub text','check']]},
 {t:'Fundal',ico:'🌌',custom:()=>reg(bgTab)},
 {t:'Text',ico:'🔤',items:[['fontFamily','Font verset','select',FONTS],['fontFile','Font propriu','media'],['fontFile','Încarcă font (.ttf, .otf, .woff)','upload'],
  ['fontWeight','Grosime','select',[[300,'Subțire'],[400,'Normal'],[500,'Mediu'],[600,'Semi-aldin'],[700,'Aldin'],[900,'Foarte gros']]],
  ['italic','Cursiv','check'],['upper','Majuscule','check'],['quotes','Ghilimele „ ” în jurul versetului','check'],['vnum','Numerele versetelor la intervale','check'],
  ['lineH','Spațiu între rânduri','range',[0.9,2,0.05]],['letterSp','Spațiu între litere','range',[-0.05,0.3,0.01]],['textColor','Culoare text','color'],
  ['shadow','Umbră text','range',[0,1,0.05]],['stroke','Contur text','range',[0,0.12,0.005]],['strokeColor','Culoare contur','color'],
  ['showLabel','Referință vizibilă','check'],['labelPos','Poziția referinței','select',[['bottom','Sub text'],['top','Deasupra textului']]],['labelSize','Mărime referință','range',[2,12,0.5]],['labelColor','Culoare referință','color'],
  ['boxOn','Casetă în spatele textului','check'],['boxColor','Culoare casetă','color'],['boxOp','Opacitate casetă','range',[0,1,0.05]],['boxRad','Rotunjire casetă','range',[0,8,0.5]],['boxBlur','Estompare sub casetă','range',[0,30,1]],
  ['hlStyle','Evidențierea cuvintelor','select',[['mark','Marker'],['color','Culoare'],['underline','Subliniere'],['glow','Strălucire']]],['hlColor','Culoarea evidențierii','color'],['readWpm','Ritmul citirii împreună','range',[40,220,5]],
  ['liveCss','CSS propriu pentru proiecție (avansat)','area']]},
 {t:'Ceas',ico:'🕒',items:[
  ['clockStyle','Stil ceas','select',[['digital','Digital'],['analog','Analogic']]],['format24','Format 24 de ore','check'],['showSeconds','Arată secundele','check'],
  ['blinkColon','Două puncte pâlpâitoare','check'],['clockSize','Mărime ceas','range',[8,40,1]],['clockColor','Culoare ceas','color'],
  ['clockFont','Font ceas','select',[['','Ca textul'],...FONTS]],['clockPos','Poziție ceas','select',POS],
  ['showDate','Arată data','check'],['dateStyle','Format dată','select',[['long','Lung'],['short','Scurt'],['num','Numeric']]]]},
 {t:'Widgeturi',ico:'🧩',items:[
  ['idleLogo','Logo Scriptora pe ecranul de așteptare','check'],['daily','Versetul zilei','check'],['feast','Sărbători creștine','select',[['off','Fără'],['nou','Calendar nou (25 dec., Paște ortodox)'],['vechi','Calendar vechi (7 ian.)'],['apus','Apusean (Paște catolic/protestant)']]],
  ['title','Mesaj deasupra ceasului','text'],['titleSize','Mărime mesaj','range',[2,14,1]],
  ['cdOn','Numărătoare inversă','check'],['cdTime','Ora țintă','time'],['cdLabel','Etichetă','text'],
  ['tickOn','Banner derulant','check'],['tickText','Text banner','text'],['tickSpeed','Viteză banner','range',[1,10,1]],
  ['logoOn','Logo','check'],['logoFile','Fișier logo','media'],['logoFile','Încarcă logo','upload'],['logoPos','Colț logo','select',CORN],['logoSize','Mărime logo','range',[4,30,1]]]}];
const PRE=[
 {n:'Noapte',s:{bgType:'gradient',color1:'#0b1d3a',color2:'#000000'}},{n:'Aur',s:{bgType:'gradient',color1:'#3a2a0b',color2:'#0c0802'}},
 {n:'Pădure',s:{bgType:'gradient',color1:'#0f3a2a',color2:'#030d09'}},{n:'Vișiniu',s:{bgType:'gradient',color1:'#3a0f1e',color2:'#0d0307'}},
 {n:'Negru',s:{bgType:'solid',color1:'#000000',color2:'#000000'}},{n:'Aurora ▶',s:{bgType:'animated',anim:'aurora',color1:'#050b1a',color2:'#2a6cff',color3:'#19c9a5'}},
 {n:'Stele ▶',s:{bgType:'animated',anim:'stars',color1:'#050816',color2:'#0b1d3a',color3:'#ffffff'}},{n:'Bokeh ▶',s:{bgType:'animated',anim:'bokeh',color1:'#1a0b2e',color2:'#0b0b1a',color3:'#f5c542'}},
 {n:'Viu ▶',s:{bgType:'animated',anim:'shift',color1:'#0b1d3a',color2:'#3d1f6b',color3:'#0f6b6b'}}];
function fmtUnit(k,v){return v+(UNITS[k]??'')}

/* o valoare din listă își păstrează tipul (număr sau text), altfel motorul o respinge */
var typed=(k,v)=>typeof STS[k]==='number'?Number(v):v;
var evVal=el=>el.type==='checkbox'?el.checked:el.type==='range'?Number(el.value):typed(el.dataset.s,el.value);
