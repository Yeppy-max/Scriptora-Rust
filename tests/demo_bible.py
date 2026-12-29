"""O Biblie de probă completă (66 de cărți): câteva versete reale, restul cuvinte la întâmplare."""
import fixtures
V={(43,3,16):'Fiindcă atât de mult a iubit Dumnezeu lumea, că a dat pe singurul Lui Fiu, pentru ca oricine crede în El să nu piară, ci să aibă viața veșnică.',
(43,3,17):'Dumnezeu, în adevăr, n-a trimis pe Fiul Său în lume ca să judece lumea, ci ca lumea să fie mântuită prin El.',
(43,3,18):'Oricine crede în El nu este judecat; dar cine nu crede a și fost judecat, pentru că n-a crezut în Numele singurului Fiu al lui Dumnezeu.',
(19,23,1):'Domnul este Păstorul meu: nu voi duce lipsă de nimic.',(19,23,2):'El mă paște în pășuni verzi și mă duce la ape de odihnă;',(19,23,3):'îmi înviorează sufletul și mă povățuiește pe cărări drepte, din pricina Numelui Său.',
(62,4,9):'Dragostea lui Dumnezeu față de noi s-a arătat prin faptul că Dumnezeu a trimis în lume pe singurul Său Fiu, ca noi să trăim prin El.',
(1,1,1):'La început, Dumnezeu a făcut cerurile și pământul.'}
W='lumina drumul poporul casa cuvântul inima muntele apele cetatea copiii pâinea seara dimineața regele semnul legea focul vântul câmpul ușa mâna glasul numele ziua noaptea anul piatra pomul rodul oile'.split()
def build(dst,name,pre=''):
    import random;r=random.Random(3);o=['<?xml version="1.0" encoding="utf-8"?><XMLBIBLE biblename="%s">'%name]
    for b in range(1,67):
        o.append('<BIBLEBOOK bnumber="%d" bname="%s">'%(b,fixtures.NAMES[fixtures.CODES[b-1]]))
        for c in range(1,(24 if b==19 else 6)):
            o.append('<CHAPTER cnumber="%d">'%c)
            for v in range(1,25):o.append('<VERS vnumber="%d">%s</VERS>'%(v,pre+V.get((b,c,v),'Probă: '+' '.join(r.choice(W) for _ in range(r.randint(7,22)))+'.')))
            o.append('</CHAPTER>')
        o.append('</BIBLEBOOK>')
    open(dst,'w',encoding='utf-8').write(''.join(o)+'</XMLBIBLE>')
