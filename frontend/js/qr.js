/* Scriptora – cod QR (mod octet, corecție M, versiunile 1–6: până la 106 caractere), fără biblioteci */
const QR=(()=>{
 const EXP=[],LOG=[];for(let i=0,x=1;i<255;i++){EXP[i]=x;LOG[x]=i;x<<=1;if(x&256)x^=285}const mul=(a,b)=>a&&b?EXP[(LOG[a]+LOG[b])%255]:0;
 const DATA=[0,16,28,44,64,86,108],ECC=[0,10,16,26,18,24,16],BLK=[0,1,1,1,2,2,4];
 const gen=n=>{let g=[1];for(let i=0;i<n;i++){const r=Array(g.length+1).fill(0);g.forEach((c,j)=>{r[j]^=c;r[j+1]^=mul(c,EXP[i])});g=r}return g};
 const ecc=(d,n)=>{const g=gen(n),r=[...d,...Array(n).fill(0)];for(let i=0;i<d.length;i++){const c=r[i];if(c)g.forEach((x,j)=>{r[i+j]^=mul(x,c)})}return r.slice(d.length)};
 const MASK=[(r,c)=>(r+c)%2===0,r=>r%2===0,(r,c)=>c%3===0,(r,c)=>(r+c)%3===0,(r,c)=>((r>>1)+Math.floor(c/3))%2===0,(r,c)=>(r*c)%2+(r*c)%3===0,(r,c)=>((r*c)%2+(r*c)%3)%2===0,(r,c)=>((r+c)%2+(r*c)%3)%2===0];
 function penalty(m){const n=m.length;let p=0,dark=0;const line=f=>{for(let a=0;a<n;a++){let run=1;const s=[];for(let b=0;b<n;b++){const v=f(a,b);s.push(v?1:0);if(b&&v===f(a,b-1)){run++;if(run===5)p+=3;else if(run>5)p++}else run=1}const t=s.join('');for(const k of['10111010000','00001011101']){let i=-1;while((i=t.indexOf(k,i+1))>=0)p+=40}}};
  line((a,b)=>m[a][b]);line((a,b)=>m[b][a]);for(let r=0;r<n;r++)for(let c=0;c<n;c++){if(m[r][c])dark++;if(r&&c&&m[r][c]===m[r-1][c]&&m[r][c]===m[r][c-1]&&m[r][c]===m[r-1][c-1])p+=3}return p+Math.floor(Math.abs(dark*20/(n*n)-10))*10}
 return function(text){const b=[...new TextEncoder().encode(text)];let v=1;while(v<=6&&b.length+2>DATA[v])v++;if(v>6)throw new Error('Text prea lung pentru codul QR.');
  const bits=[],put=(x,n)=>{for(let i=n-1;i>=0;i--)bits.push(x>>i&1)};put(4,4);put(b.length,8);b.forEach(x=>put(x,8));const cap=DATA[v]*8;for(let i=0;i<4&&bits.length<cap;i++)bits.push(0);while(bits.length%8)bits.push(0);
  const d=[];for(let i=0;i<bits.length;i+=8)d.push(parseInt(bits.slice(i,i+8).join(''),2));for(let i=0;d.length<DATA[v];i++)d.push(i%2?17:236);
  const len=DATA[v]/BLK[v],bl=[],ec=[];for(let i=0;i<BLK[v];i++){bl.push(d.slice(i*len,(i+1)*len));ec.push(ecc(bl[i],ECC[v]))}const out=[];for(let i=0;i<len;i++)bl.forEach(x=>out.push(x[i]));for(let i=0;i<ECC[v];i++)ec.forEach(x=>out.push(x[i]));
  const n=17+4*v,base=Array.from({length:n},()=>Array(n).fill(null)),set=(r,c,x)=>{if(r>=0&&c>=0&&r<n&&c<n)base[r][c]=!!x};
  const finder=(R,C)=>{for(let r=-1;r<8;r++)for(let c=-1;c<8;c++)set(R+r,C+c,r>=0&&r<7&&c>=0&&c<7&&(r===0||r===6||c===0||c===6||(r>1&&r<5&&c>1&&c<5)))};finder(0,0);finder(0,n-7);finder(n-7,0);
  for(let i=8;i<n-8;i++){set(6,i,i%2===0);set(i,6,i%2===0)}if(v>1){const a=n-7;for(let r=-2;r<3;r++)for(let c=-2;c<3;c++)set(a+r,a+c,Math.max(Math.abs(r),Math.abs(c))!==1)}
  for(let i=0;i<9;i++){if(base[8][i]===null)base[8][i]=false;if(base[i][8]===null)base[i][8]=false}for(let i=0;i<8;i++){base[8][n-1-i]=false;base[n-1-i][8]=false}base[n-8][8]=true;
  const all=[];out.forEach(x=>{for(let i=7;i>=0;i--)all.push(x>>i&1)});let best=null,bp=Infinity;
  MASK.forEach((f,k)=>{const m=base.map(r=>r.slice());let i=0,up=true;for(let c=n-1;c>0;c-=2){if(c===6)c--;for(let s=0;s<n;s++){const r=up?n-1-s:s;for(const cc of[c,c-1])if(base[r][cc]===null)m[r][cc]=!!((all[i++]||0)^(f(r,cc)?1:0))}up=!up}
   let q=k<<10;for(let j=14;j>=10;j--)if(q>>j&1)q^=1335<<(j-10);const fm=(k<<10|q)^21522,bit=j=>!!(fm>>j&1);   /* nivelul M = 00 */
   for(let j=0;j<6;j++)m[j][8]=bit(j);m[7][8]=bit(6);m[8][8]=bit(7);m[8][7]=bit(8);for(let j=9;j<15;j++)m[8][14-j]=bit(j);for(let j=0;j<8;j++)m[8][n-1-j]=bit(j);for(let j=8;j<15;j++)m[n-15+j][8]=bit(j);
   const p=penalty(m);if(p<bp){bp=p;best=m}});return best}})();
function qrCanvas(text,px){const m=QR(text),n=m.length+8,k=Math.max(3,Math.floor((px||220)/n)),c=mk('canvas','qr'),x=c.getContext('2d');c.width=c.height=n*k;x.fillStyle='#fff';x.fillRect(0,0,c.width,c.height);x.fillStyle='#000';m.forEach((r,i)=>r.forEach((v,j)=>{if(v)x.fillRect((j+4)*k,(i+4)*k,k,k)}));return c}
