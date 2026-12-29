import os

CODES = ['gen', 'exo', 'lev', 'num', 'deu', 'ios', 'jud', 'rut', '1sa', '2sa', '1re', '2re', '1cr', '2cr', 'ezr', 'nee', 'est', 'iov', 'psa', 'pro', 'ecl', 'can', 'isa', 'ier', 'pla', 'eze', 'dan', 'ose', 'ioe', 'amo', 'oba', 'ion', 'mic', 'nah', 'hab', 'tef', 'hag', 'zah', 'mal', 'mat', 'mar', 'luc', 'ioa', 'fap', 'rom', '1co', '2co', 'gal', 'efe', 'fil', 'col', '1te', '2te', '1ti', '2ti', 'tit', 'flm', 'evr', 'iac', '1pe', '2pe', '1io', '2io', '3io', 'iud', 'apo']
NAMES = {'gen': 'Geneza', 'exo': 'Exodul', 'lev': 'Leviticul', 'num': 'Numeri', 'deu': 'Deuteronomul', 'ios': 'Iosua', 'jud': 'Judecătorii', 'rut': 'Rut', '1sa': '1 Samuel', '2sa': '2 Samuel', '1re': '1 Regi', '2re': '2 Regi', '1cr': '1 Cronici', '2cr': '2 Cronici', 'ezr': 'Ezra', 'nee': 'Neemia', 'est': 'Estera', 'iov': 'Iov', 'psa': 'Psalmii', 'pro': 'Proverbele', 'ecl': 'Eclesiastul', 'can': 'Cântarea Cântărilor', 'isa': 'Isaia', 'ier': 'Ieremia', 'pla': 'Plângerile lui Ieremia', 'eze': 'Ezechiel', 'dan': 'Daniel', 'ose': 'Osea', 'ioe': 'Ioel', 'amo': 'Amos', 'oba': 'Obadia', 'ion': 'Iona', 'mic': 'Mica', 'nah': 'Naum', 'hab': 'Habacuc', 'tef': 'Țefania', 'hag': 'Hagai', 'zah': 'Zaharia', 'mal': 'Maleahi', 'mat': 'Matei', 'mar': 'Marcu', 'luc': 'Luca', 'ioa': 'Ioan', 'fap': 'Faptele Apostolilor', 'rom': 'Romani', '1co': '1 Corinteni', '2co': '2 Corinteni', 'gal': 'Galateni', 'efe': 'Efeseni', 'fil': 'Filipeni', 'col': 'Coloseni', '1te': '1 Tesaloniceni', '2te': '2 Tesaloniceni', '1ti': '1 Timotei', '2ti': '2 Timotei', 'tit': 'Tit', 'flm': 'Filimon', 'evr': 'Evrei', 'iac': 'Iacov', '1pe': '1 Petru', '2pe': '2 Petru', '1io': '1 Ioan', '2io': '2 Ioan', '3io': '3 Ioan', 'iud': 'Iuda', 'apo': 'Apocalipsa'}


def build(FX, CODES, BN):
    """Creează fișierele de test: Biblii Zefania valide (A, B) și diverse fișiere invalide/incomplete."""
    def zefania(path, name, skip=(), gap_book=None, empty_verses=False, root="XMLBIBLE"):
        out = ['<?xml version="1.0" encoding="utf-8"?>\n<%s biblename="%s" type="x-bible">\n<INFORMATION><title>%s</title></INFORMATION>' % (root, name, name)]
        for n, code in enumerate(CODES, 1):
            if n in skip: continue
            out.append('<BIBLEBOOK bnumber="%d" bname="%s">' % (n, BN[code]))
            for c in (1, 3) if gap_book == n else (1, 2, 3):
                out.append('<CHAPTER cnumber="%d">' % c)
                for v in range(1, 5):
                    out.append('<VERS vnumber="%d">%s</VERS>' % (v, "" if empty_verses else "%s %s %d:%d – text de probă ăâîșț (%s)" % (name[:6], BN[code], c, v, name)))
                out.append('</CHAPTER>')
            out.append('</BIBLEBOOK>')
        out.append('</%s>' % root); open(path, "w", encoding="utf-8").write("\n".join(out))
    zefania(FX + "/A.xml", "Biblia Test A"); zefania(FX + "/B.xml", "Biblia Test B")
    zefania(FX + "/missing.xml", "Incompleta", skip=(31,)); zefania(FX + "/gap.xml", "Gap", gap_book=1)
    zefania(FX + "/wrongroot.xml", "X", root="bible"); zefania(FX + "/emptyverses.xml", "Goale", empty_verses=True)
    open(FX + "/malformed.xml", "w").write(open(FX + "/A.xml").read()[:5000])
    open(FX + "/html.xml", "w").write("<!DOCTYPE html><html><body><p>nu e o Biblie</body></html>")
    open(FX + "/entity.xml", "w").write('<?xml version="1.0"?><!DOCTYPE x [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;&a;">]><XMLBIBLE>&b;</XMLBIBLE>')
    open(FX + "/empty.xml", "w").write(""); open(FX + "/notxml.xml", "w").write("Aceasta este doar o scrisoare.")


def ensure(fx_dir, app_path=None):
    os.makedirs(fx_dir, exist_ok=True)
    build(fx_dir, CODES, NAMES)
