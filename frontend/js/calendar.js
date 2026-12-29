/* Scriptora – calendar creștin (Paștele calculat, nu tabelat) și versetul zilei */
function easter(y,west){
 if(west){const a=y%19,b=Math.floor(y/100),c=y%100,d=b>>2,e=b%4,f=Math.floor((b+8)/25),g=Math.floor((b-f+1)/3),h=(19*a+b-d-g+15)%30,i=c>>2,k=c%4,l=(32+2*e+2*i-h-k)%7,m=Math.floor((a+11*h+22*l)/451),n=h+l-7*m+114;return new Date(y,Math.floor(n/31)-1,n%31+1)}
 const a=y%4,b=y%7,c=y%19,d=(19*c+15)%30,e=(2*a+4*b-d+34)%7,n=d+e+114;return new Date(y,Math.floor(n/31)-1,n%31+1+13)}
/* cal: nou (25 dec., Paște ortodox) · vechi (7 ian., Paște ortodox) · apus (25 dec., Paște apusean) */
function feastMessage(now,cal){const y=now.getFullYear(),m=now.getMonth()+1,d=now.getDate(),E=easter(y,cal==='apus'),k=Math.round((new Date(y,m-1,d)-E)/864e5);
 const x=cal==='vechi'?(m===1?d+18:0):(m===12?d:0);   /* zile raportate la 25 decembrie */
 if(x===24)return'Ajunul Crăciunului';if(x>=25&&x<=27)return'Crăciun fericit!';
 if((m===12&&d===31)||(m===1&&d===1))return'La mulți ani!';
 if(k===-7)return'Duminica Floriilor';if(k===-2)return'Vinerea Mare';if(k>=0&&k<=2)return'Hristos a înviat!';if(k===39)return'Înălțarea Domnului';if(k===49||k===50)return'Rusaliile';return''}
const DAILY=['ps 23 1','ioan 3 16','fil 4 13','ps 46 1','isa 41 10','mat 11 28','rom 8 28','ps 118 24','prov 3 5-6','ier 29 11','ps 27 1','1 cor 13 13','gal 5 22-23','ios 1 9','ps 121 1-2','mat 6 33','rom 12 2','2 tim 1 7','evr 11 1','ps 34 8','isa 40 31','ioan 14 6','fil 4 6-7','ps 91 1','mica 6 8','1 petru 5 7','ps 37 5','rom 15 13','efes 2 8-9','ioan 8 12','ps 103 1-2','1 tes 5 16-18','mat 5 16','ps 19 1','col 3 23','ioan 15 5','ps 100 4-5','iacov 1 5','1 ioan 4 19','ps 145 18','2 cor 5 17','isa 26 3','rom 5 8','ps 55 22','evr 13 8','ioan 16 33','ps 119 105','mat 28 20','efes 3 20','ps 143 8'];
function dailyRef(d){const n=Math.floor((Date.UTC(d.getFullYear(),d.getMonth(),d.getDate())-Date.UTC(d.getFullYear(),0,1))/864e5);return DAILY[(n*7+d.getFullYear())%DAILY.length]}
