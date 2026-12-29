/* Scriptora – teme ale interfeței (derivate din 6 culori) */
const KEYS=['--bg','--pn','--ln','--ac','--gd','--tx','--mu','--in','--el','--elh','--elb','--h1','--h2','--h3t','--card','--cardb','--cardh','--verbg','--vert','--glow','--mu2'];
const THEMES={
 noapte:{n:'Albastru noapte',v:['#0a1120','#101a2f','#22314f','#3d8bff','#f5c542','#e6ebf5','#8190ae','#0a1120','#1b2b4b','#25396a','#2c4170','#1b3a76','#14264a','#cfe0ff','#14213b','#1d2d4d','#192b4d','#0d2a52','#bcd7ff','#14254a','#b9c3d9']},
 amoled:{n:'Negru AMOLED',v:['#000000','#0b0b0b','#262626','#3d8bff','#f5c542','#eeeeee','#8a8a8a','#000000','#1a1a1a','#2a2a2a','#333333','#1a1a1a','#0b0b0b','#dddddd','#121212','#222222','#1b1b1b','#101010','#cfd8ff','#111111','#b0b0b0']},
 violet:{n:'Violet',v:['#120b22','#1a1233','#3a2a66','#9b6bff','#ffcf5c','#eee9ff','#9a8fc4','#0e0820','#2a1f4d','#3a2c6a','#4a3a82','#4a2f9a','#2a1a5c','#e3d8ff','#231a45','#33265e','#2c2155','#2a1a5c','#d8c9ff','#2a1a5c','#c9bfe8']},
 padure:{n:'Verde pădure',v:['#08140f','#0f2119','#1f4033','#2fbf7a','#f0c850','#e6f3ec','#7fa393','#07100b','#17342a','#1f4a3b','#2a5c49','#1d6b4a','#11402d','#d4f5e4','#12281f','#1b3a2d','#183327','#11402d','#bff0d8','#0f3a28','#a9cdbb']},
 visiniu:{n:'Vișiniu',v:['#170a0d','#241015','#4a1f2a','#e5484d','#f5b942','#f6e9ea','#b08990','#12070a','#3a1822','#4e2230','#62303e','#8a2a3a','#4e1621','#ffd9de','#2d1219','#44202a','#381823','#4e1621','#ffc9d0','#3a1018','#d9b4ba']},
 luminos:{n:'Luminos',l:1,v:['#edf1f8','#ffffff','#cdd6e6','#2f6df6','#b7791f','#1b2540','#66738f','#f4f7fc','#e6ecf7','#d7e1f3','#c3cfe6','#dbe7ff','#c7d8fb','#1c3566','#f4f7fc','#dbe3f1','#e9eefa','#dbe7ff','#1c3566','#ffffff','#4d5a78']}};
var hx=h=>[1,3,5].map(i=>parseInt(h.slice(i,i+2),16));
var mix=(a,b,t)=>{const x=hx(a),y=hx(b);return '#'+x.map((v,i)=>Math.round(v+(y[i]-v)*t).toString(16).padStart(2,'0')).join('')};
var isLight=h=>{const[r,g,b]=hx(h);return (r*299+g*587+b*114)/1000>150};
function derive([bg,pn,ac,gd,tx,hd],o){const L=isLight(bg),h3=L?mix(hd,'#000000',.65):mix(tx,ac,.15),h2=mix(hd,bg,.45);
 const v=[bg,pn,mix(pn,tx,.16),ac,gd,tx,mix(tx,bg,.45),L?mix(pn,bg,.4):mix(bg,'#000000',.25),mix(pn,tx,.10),mix(pn,tx,.18),mix(pn,tx,.24),hd,h2,h3,
  mix(pn,tx,.05),mix(pn,tx,.11),mix(pn,tx,.08),h2,L?h3:mix(tx,ac,.3),L?'#ffffff':mix(bg,ac,.18),mix(tx,bg,.25)];
 if(o)Object.entries(o).forEach(([k,c])=>{v[KEYS.indexOf(k)]=c});return{l:L,v}}
const NEWT={ardezie:['Ardezie',['#0f1419','#171d25','#6aa9ff','#e8c36a','#dfe6ee','#2b3a4d']],ocean:['Ocean',['#06151a','#0c2229','#20c5d6','#ffd166','#e2f4f6','#0f5766']],
 apus:['Apus',['#1a0f0a','#2a1810','#ff7a3d','#ffc857','#fbeee4','#8a3a1c']],cafea:['Cafea',['#140e0a','#1f1610','#c58b55','#e8c07a','#f1e6da','#5a3b24']],
 nord:['Nord',['#242933','#2e3440','#88c0d0','#ebcb8b','#eceff4','#434c5e']],dracula:['Dracula',['#1e1f29','#282a36','#bd93f9','#f1fa8c','#f8f8f2','#44475a']],
 solarized:['Solarized',['#002b36','#073642','#268bd2','#b58900','#eee8d5','#0e4a59']],sakura:['Sakura (luminos)',['#fbeef2','#ffffff','#e0457b','#b5651d','#3a1f2b','#f7cfdc']],
 sepia:['Sepia (luminos)',['#efe6d3','#faf4e6','#a8602a','#8a5a12','#3b2f1e','#e6d5b0']],
 contrast:['Contrast ridicat',['#000000','#000000','#1ea7ff','#ffe14d','#ffffff','#1a1a1a'],{'--ln':'#ffffff','--elb':'#ffffff'}]};
Object.entries(NEWT).forEach(([id,[n,b,o]])=>{const d=derive(b,o);THEMES[id]={n,l:d.l?1:0,v:d.v}});
Object.values(THEMES).forEach(T=>{T.b=[T.v[0],T.v[1],T.v[3],T.v[4],T.v[5],T.v[11]]});
function curTheme(){return UI.theme==='custom'&&UI.custom?derive(UI.custom.b):(THEMES[UI.theme]||THEMES.noapte)}
function curBase(){return(UI.theme==='custom'&&UI.custom?UI.custom.b:(THEMES[UI.theme]||THEMES.noapte).b).slice()}
function applyTheme(){const T=curTheme(),r=document.documentElement.style;
 KEYS.forEach((k,i)=>r.setProperty(k,T.v[i]));if(UI.accent)r.setProperty('--ac',UI.accent);
 r.setProperty('--r',UI.radius+'px');r.setProperty('--gap',UI.gap+'px');r.colorScheme=T.l?'light':'dark';document.documentElement.classList.toggle('light',!!T.l);
 r.setProperty('--fs',UI.fs+'px');r.setProperty('--ff',UI.ff||'"Segoe UI",system-ui,-apple-system,sans-serif');r.setProperty('--dens',parseFloat(UI.dens)||1);
 r.setProperty('--air1',mix(T.v[4],'#ffffff',T.l?.68:.25));r.setProperty('--air2',T.l?mix(T.v[4],'#ffffff',.45):mix(T.v[4],'#000000',.12));
 r.setProperty('--hbg',UI.headStyle==='flat'?'var(--h2)':UI.headStyle==='none'?'transparent':'linear-gradient(90deg,var(--h1),var(--h2))');
 r.setProperty('--bw',{s:'84px',m:'104px',l:'150px'}[UI.btnSize]||'104px');r.setProperty('--bh',{s:'30px',m:'36px',l:'52px'}[UI.btnSize]||'36px');r.setProperty('--sh',!UI.shadow?'none':T.l?'0 1px 5px #1b254018':'0 6px 24px #0005')}
