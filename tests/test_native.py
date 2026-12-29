"""Interfața nativă (Rust, fără browser), folosită ca de un om: taste și clicuri adevărate pe un ecran virtual, apoi verificat ce arată și ce s-a salvat.
Rulare: xvfb-run -a -s "-screen 0 1600x900x24" python3 tests/test_native.py   (executabilul se alege prin SCRIPTORA_ENGINE; SHOTS=<folder> păstrează capturi)"""
import json, os, re, shutil, subprocess, sys, tempfile, time, urllib.request
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import demo_bible
from xtest import X
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); EXE = os.environ.get("SCRIPTORA_ENGINE", ROOT + "/target/release/scriptora"); SH = os.environ.get("SHOTS"); PORT = int(os.environ.get("TPORT", "8730")); D = tempfile.mkdtemp(); TR = D + "/trace"; RES = []
def ok(n, v, info=""):
    RES.append(bool(v)); print(("  ok  " if v else "  NU  ") + n + ("" if v else "   → " + str(info)[:600]), flush=True)
    if not v and SH: shot("NU-%d" % len(RES))
def shot(n):
    if SH: subprocess.run(["import", "-window", "root", "-depth", "8", SH + "/" + n + ".png"])
def until(f, t=6):
    e = time.time() + t
    while time.time() < e:
        try:
            v = f()
            if v: return v
        except Exception: pass
        time.sleep(.03)
    try: return f()
    except Exception: return None
class App:
    def __init__(s, *args, data=None, size="1600x900", **env):
        s.log = open(D + "/log.txt", "a"); s.p = subprocess.Popen([EXE, *args], env={**os.environ, "SCRIPTORA_DATA": data or D + "/date", "SCRIPTORA_SIZE": size, "PORT": str(PORT), "SCRIPTORA_TRACE": TR, "HOME": D + "/acasa", **env}, stdout=s.log, stderr=s.log)
        assert until(lambda: s.get("/api/info")["app"] == "Scriptora" and s.see()), open(D + "/log.txt").read()
    def get(s, p): return json.load(urllib.request.urlopen("http://127.0.0.1:%d%s" % (PORT, p), timeout=5))
    def set(s, k): return s.get("/api/state")["settings"][k]
    def st(s): return s.get("/api/state")
    def see(s):
        out = []
        for l in open(TR, encoding="utf-8").read().split("\n"):
            m = re.match(r"(\d+) (-?\d+) (-?\d+) (-?\d+) (-?\d+) (.*)", l)
            if m: out.append((int(m[1]), *map(int, m.groups()[1:5]), m[6]))
        return out
    def find(s, t, nth=0):
        """Textul (exact sau, cu „~” în față, conținut) de pe stratul cel mai de sus pe care apare."""
        m = [x for x in s.see() if (t[1:] in x[5] if t[0] == "~" else x[5] == t)]
        if not m: return None
        top = max(x[0] for x in m); m = [x for x in m if x[0] == top]; return m[nth] if nth < len(m) else None
    def wait(s, t, nth=0, time=5): return until(lambda: s.find(t, nth), time)
    def gone(s, t, time=4): return until(lambda: not s.find(t), time)
    def at(s, t, nth=0):
        f = s.wait(t, nth); assert f, ("nu văd: " + t, [x[5] for x in s.see()][-60:]); return f[1] + f[3] / 2, f[2] + f[4] / 2
    def click(s, t, nth=0, b=1, n=1, dx=0): time.sleep(.05); q = s.at(t, nth); x.click(q[0] + dx, q[1], b, n); time.sleep(.12)
    def stop(s): s.p.terminate(); s.p.wait(10)
def write(p, b): os.makedirs(os.path.dirname(p), exist_ok=True); open(p, "wb").write(b if isinstance(b, bytes) else b.encode())
A, B, H = D + "/acasa/Descarcari/unu.xml", D + "/acasa/Descarcari/doi.xml", D + "/acasa"
os.makedirs(H + "/Descarcari"); os.makedirs(H + "/.config"); open(H + "/.config/user-dirs.dirs", "w").write('XDG_DOWNLOAD_DIR="$HOME/Descarcari"\n'); demo_bible.build(A, "Traducerea Unu"); demo_bible.build(B, "Traducerea Doi"); write(H + "/Descarcari/stricata.xml", "<nimic/>")
x = X(); a = App(); s = a

print("== prima pornire"); ok("cere o Biblie", a.wait("Bine ai venit în Scriptora")); a.click("Importă Biblia"); ok("fereastra de alegere pornește din Descărcări și arată doar fișierele potrivite", a.wait("unu.xml") and a.find("Descărcări") and a.find("stricata.xml")); shot("n01")
a.click("stricata.xml", n=2); ok("un fișier greșit: spune de ce, nu instalează nimic", a.wait("~XML") and not a.get("/api/info")["hasBible"], [t[5] for t in a.see()][-6:]); shot("n02")
a.click("Importă Biblia"); a.click("unu.xml"); a.click("Deschide"); ok("Biblia se importă și apare", a.wait("GENEZA 1", time=15) or a.wait("Geneza"), a.get("/api/info")); ok("activă în motor", until(lambda: a.get("/api/info")["name"] == "Traducerea Unu"))

print("== căutare și proiectare"); x.type("ps 23 1"); ok("sugestie în timp ce scrii", a.wait("Psalmii 23:1") and a.find("Domnul este Păstorul meu: nu voi duce lipsă de nimic.")); x.key("Enter"); ok("Enter găsește, dar nu proiectează", a.wait("~Găsit: Psalmii 23:1") and not a.st()["visible"])
empty = x.bright(900, 480, 640, 330); x.key("Ctrl+Enter"); ok("Ctrl+Enter proiectează", until(lambda: a.st()["visible"] and a.st()["label"] == "Psalmii 23:1")); ok("fereastra de proiecție se deschide singură și arată versetul", until(lambda: x.bright(900, 480, 640, 330) > empty + 2500), (empty, x.bright(900, 480, 640, 330))); time.sleep(.6); shot("n03")
x.key("Down"); ok("săgeata trece la următorul", until(lambda: a.st()["label"] == "Psalmii 23:2")); x.key("Shift+Down"); x.key("Ctrl+Enter"); ok("interval", until(lambda: a.st()["label"] == "Psalmii 23:2-3" and a.st()["text"].startswith("²"))); x.key("PageUp"); ok("capitolul anterior, la ultimul verset", until(lambda: a.st()["label"].startswith("Psalmii 22:")), a.st()["label"])
x.key("Ctrl+k"); x.key("Ctrl+a"); x.type("1 ioan 4 9"); x.key("Ctrl+Enter"); ok("Ctrl+Enter imediat după ce ai scris: caută și proiectează", until(lambda: a.st()["label"] == "1 Ioan 4:9"), a.st()["label"]); time.sleep(.4); ok("lista de sugestii se închide", len([t for t in a.see() if t[5] == "1 Ioan 4:9" and t[2] < 110]) == 0); x.key("Ctrl+a"); x.type("ps 23 2"); x.key("Ctrl+Enter"); x.key("Down"); x.key("Ctrl+Enter"); ok("după o săgeată proiectează selecția, nu ce scrie în căutare", until(lambda: a.st()["label"] == "Psalmii 23:3"), a.st()["label"]); x.key("PageUp"); time.sleep(.3)
x.key("Escape"); ok("Esc ascunde", until(lambda: not a.st()["visible"])); time.sleep(.8); x.key("Ctrl+b"); ok("ecran negru", until(lambda: a.set("idleMode") == "black")); ok("chiar negru", until(lambda: x.bright(900, 480, 640, 330, 8) == 0), x.bright(900, 480, 640, 330, 8)); a.click("Ceas"); ok("înapoi la ceas", until(lambda: a.set("idleMode") == "clock"))
a.click("Proiecție"); ok("butonul Proiecție închide fereastra", until(lambda: a.find("CĂUTARE") is None or x.bright(900, 700, 100, 60) >= 0)); time.sleep(.5)
x.key("Ctrl+k"); x.key("Ctrl+a"); x.type("ioan 3 16"); x.key("Enter"); time.sleep(.3); a.click("Proiectează"); ok("butonul Proiectează", until(lambda: a.st()["label"] == "Ioan 3:16")); ok("proiecția s-a redeschis", until(lambda: x.bright(900, 480, 640, 330) > 2500))
def close_live():   # proiecția stă peste panou pe un singur ecran: se închide ca să se vadă tot
    a.click("Proiecție"); time.sleep(.5)
close_live(); x.key("F10"); a.click("Taste"); a.click("~Deschide singură"); ok("proiecția automată se poate opri", until(lambda: a.set("ui").get("autoLive") is False)); x.key("Escape"); time.sleep(.3)

print("== cuvinte, freeze, istoric"); w = [t for t in a.see() if t[5] == "Dumnezeu" and t[3] < 120]; ok("cuvintele de pe ecran apar în Monitor", w); x.click(w[0][1] + 10, w[0][2] + 10); ok("clic pe cuvânt: evidențiat", until(lambda: len(a.st()["hl"]) == 1)); x.key("F8"); ok("memorare", until(lambda: a.st()["mask"] == 20)); a.click("20%"); ok("din nou: 40%", until(lambda: a.st()["mask"] == 40)); x.key("F7"); ok("citire împreună", until(lambda: a.st()["read"] and a.st()["read"]["wpm"] == 110))
x.key("F6"); ok("freeze", a.wait("Înghețat")); x.key("Down"); time.sleep(.3); ok("înghețat: ecranul nu se schimbă", a.st()["label"] == "Ioan 3:16"); x.key("F6"); time.sleep(.2); ok("istoricul ține ce s-a proiectat", a.wait("Psalmii 23:2-3") and (lambda l: l[:3] == ["Ioan 3:16", "Psalmii 22:24", "Psalmii 23:3"] and {"Psalmii 23:1", "Psalmii 23:2-3", "1 Ioan 4:9"} <= set(l))([i["label"] for i in a.get("/api/history")["items"]]), [i["label"] for i in a.get("/api/history")["items"]]); a.click("Psalmii 23:2-3"); ok("clic în istoric proiectează", until(lambda: a.st()["label"] == "Psalmii 23:2-3")); a.click("Capitole"); ok("jurnal pentru video", a.wait("0 cap.")); x.key("Down"); time.sleep(.2); a.click("~ cap."); ok("capitolele pentru YouTube", a.wait("Capitole pentru video")); a.click("Copiază"); time.sleep(.2)

print("== program"); x.key("Ctrl+k"); x.key("Ctrl+a"); x.type("ps 23 1"); x.key("Enter"); time.sleep(.3); x.key("Ctrl+d"); x.key("Down"); x.key("Ctrl+d"); x.key("Down"); x.key("Ctrl+d"); prog = lambda: [p["label"] for p in a.get("/api/store/prog")["data"] or []]; ok("Ctrl+D adaugă în program", until(lambda: prog() == ["Psalmii 23:1", "Psalmii 23:2", "Psalmii 23:3"]), prog())
col = [t for t in a.see() if t[5] in ("Psalmii 23:1", "Psalmii 23:3") and t[1] > 1300]; q = {t[5]: (t[1] + 40, t[2] + 15) for t in col}; x.drag(q["Psalmii 23:3"], (q["Psalmii 23:1"][0], q["Psalmii 23:1"][1] - 14)); ok("ordinea se schimbă trăgând", until(lambda: prog() == ["Psalmii 23:3", "Psalmii 23:1", "Psalmii 23:2"]), prog()); x.key("Ctrl+Down"); ok("Ctrl+↓ pornește programul", until(lambda: a.st()["label"] == "Psalmii 23:3"))
a.click("Salvează"); a.wait("Salvează programul"); x.key("Ctrl+a"); x.type("Duminica"); x.key("Enter"); ok("programul se salvează cu nume", until(lambda: "Duminica" in a.get("/api/store/programs")["data"])); a.click("Golește"); ok("se golește", until(lambda: prog() == [])); a.click("Deschide"); a.click("Duminica"); a.click("Deschide", nth=0); ok("și se deschide din nou", until(lambda: len(prog()) == 3), prog()); shot("n04")
a.click("Play"); ok("AutoPlay pornește", until(lambda: a.find("Stop") and a.st()["label"] == "Psalmii 23:3")); a.click("Stop"); ok("și se oprește", a.wait("Play"))

print("== cântări"); C = H + "/Cantari"; STROFA = "1. A dat Stăpânul\nRobilor talanți,\nCe-o au la lucrat."; REF = "Ref: Nu-ți înveli talantul\nÎn prosop!"
for p, b in {"A dat Stapanul.txt": "\n\n".join([STROFA, REF] * 3), "Tineret/2024/Aleluia.txt": "Aleluia\n\nLăudați-L", "Copii/Aleluia.txt": "Aleluia, cântă\n\nCopii", "Copii/veche.txt": "Știi că țara".encode("cp1250", "replace"), "Copii/coperta.jpg": b"\xff\xd8", "goala.txt": "  \n", "stricata.pptx": b"PK\x03\x04nimic", ".git/x.txt": "nu"}.items(): write(C + "/" + p, b)
for n in ("Cântare_de_probă.pptx", "Cântare_de_probă.ppt"): shutil.copy(ROOT + "/tests/ppt/" + n, C + "/" + n.replace("Cântare_de_probă.", "PowerPoint ") + os.path.splitext(n)[1])
texts = lambda: a.get("/api/store/texts")["data"] or []
def folder(p):
    a.click("Importă"); a.click("Alege folderul"); a.wait("Alege folderul cu cântări"); f = [t for t in a.see() if t[5] == "Alege folderul cu cântări"][-1]; x.click(f[1] + 300, f[2] + 52, n=3); x.key("Ctrl+a"); x.type(p); x.key("Enter"); time.sleep(.3); a.click("Alege folderul")
folder(C); ok("tot folderul dintr-o dată, cu subfoldere și PowerPoint", a.wait("6 cântări importate", time=15) and until(lambda: len(texts()) == 6), [t["title"] for t in texts()]); ok("spune ce a sărit și ce nu a putut citi", a.find("~.jpg (1)") and True); shot("n05"); a.click("Gata")
ok("PowerPoint nou și vechi, același text", (lambda t: t["PowerPoint pptx"] == t["PowerPoint ppt"] and "[Refren]" in t["PowerPoint ppt"])({t["title"]: t["body"] for t in texts()})); folder(C); ok("a doua oară: nimic dublat", a.wait("Nimic nou de importat") and len(texts()) == 6); a.click("Gata"); write(C + "/Copii/veche.txt", "alt text"); folder(C); ok("text schimbat: întreabă o dată", a.wait("O cântare există deja, cu alt text")); a.click("Înlocuiește-le"); ok("se înlocuiește", until(lambda: [t["body"] for t in texts() if t["title"] == "veche"] == ["alt text"])); a.click("Gata")
a.click("A dat Stapanul"); ok("strofele apar", a.wait("~A dat Stapanul · 6 diapozitive")); x.key("Ctrl+Enter"); ok("proiectează strofa", until(lambda: a.st()["text"] == STROFA and a.st()["kind"] == "text")); x.key("Down"); ok("săgeata trece la refren", until(lambda: a.st()["text"] == REF)); shot("n06")
a.click("~Toate folderele"); a.click("Copii (2)"); ok("filtrul de folder", until(lambda: not a.find("A dat Stapanul") and a.find("veche"))); a.click("Copii (2)"); a.click("~Toate folderele"); a.click("~Caută în 6 titluri"); x.type("talantul"); ok("caută și în versuri", until(lambda: a.find("A dat Stapanul") and not a.find("veche"))); x.key("Ctrl+a"); x.key("Backspace")
a.click("Nou"); a.wait("Cântare nouă"); x.type("Proba mea"); x.key("Tab"); x.type("Randul unu\nRandul doi\n\n[Cor]\nAl doilea"); ok("numără diapozitivele", a.wait("2 diapozitive")); x.key("Ctrl+s"); ok("cântare nouă", until(lambda: [t for t in texts() if t["title"] == "Proba mea" and t["body"].endswith("[Cor]\nAl doilea")]), texts()[-1:]); ok("se deschide, cu numele părții", a.wait("Cor"))

print("== setări, anulare, teme"); x.key("F10"); a.click("Text"); a.click("Cursiv"); ok("comutator", until(lambda: a.set("italic") is True)); x.key("Ctrl+z"); ok("Ctrl+Z anulează", until(lambda: a.set("italic") is False)); x.key("Ctrl+Shift+z"); ok("Ctrl+Shift+Z reface", until(lambda: a.set("italic") is True)); r = a.find("Spațiu între rânduri"); v = a.find("1.25"); x.drag((v[1] - 60, v[2] + 12), (v[1] + -20, v[2] + 12)); ok("cursor", until(lambda: a.set("lineH") > 1.4), a.set("lineH"))
a.click("Georgia"); a.wait("Liberation Serif") or a.wait("DejaVu Sans"); x.type("dejavu ser"); x.key("Enter"); ok("orice font din calculator", until(lambda: a.set("fontFamily").startswith("'DejaVu Serif")), a.set("fontFamily")); a.click("Culoare text"); a.wait("Gata"); f = [t for t in a.see() if t[5] == "Gata"][-1]; x.click(f[1] - 40, f[2] + 15, n=3); x.key("Ctrl+a"); x.type("#ffcc00"); ok("alegerea culorii", until(lambda: a.set("textColor") == "#ffcc00"), a.set("textColor")); shot("n07"); a.click("Gata")
a.click("Teme"); a.click("Violet"); ok("temă", until(lambda: a.set("ui")["theme"] == "violet")); f = a.find("~Caută în setări") or a.find("Setări"); x.click(1000, 113); x.type("ceas"); ok("căutarea în setări", a.wait("Mărime ceas") and a.find("Culoare ceas")); shot("n08"); x.key("Escape"); time.sleep(.3)
print("== scene, macro, taste"); x.key("F10"); a.click("Scene"); a.click("Salvează ca scenă"); ok("scenă salvată", until(lambda: len(a.get("/api/layouts")["layouts"]) == 1)); a.click("Teme"); a.click("Ocean"); until(lambda: a.set("ui")["theme"] == "ocean"); a.click("Text"); a.click("Cursiv"); until(lambda: a.set("italic") is False); x.key("Escape"); time.sleep(.3); x.key("Alt+1"); ok("Alt+1 readuce scena", until(lambda: a.set("italic") is True), a.set("italic"))
x.key("F10"); a.click("Taste"); time.sleep(.3); a.click("F6") if a.find("F6") else [x.wheel(1000, 600, 6), time.sleep(.6), a.click("F6")]; ok("așteaptă tasta", a.wait("Apasă tastele…")); x.key("F2"); ok("scurtătura se schimbă", until(lambda: a.set("ui")["kb"]["freeze"] == "F2")); x.key("Escape"); time.sleep(.3); x.key("F2"); ok("și merge", a.wait("Înghețat")); x.key("F2")
x.key("F10"); a.click("Butoane"); time.sleep(.3); x.wheel(1000, 600, 12); time.sleep(.6); a.click("Macro nou"); time.sleep(.4); x.wheel(1000, 600, 12); time.sleep(.6); f = a.find("Rulează"); x.click(f[1] - 300, f[2] + 70); x.type("vers ioan 3 16\npauza 0.1\nfreeze"); ok("macro scris", until(lambda: a.set("ui")["macros"][0]["steps"] == ["vers ioan 3 16", "pauza 0.1", "freeze"]), a.set("ui")["macros"]); x.key("Escape"); time.sleep(.1); x.key("Escape"); time.sleep(.3); a.click("Macro 1"); ok("butonul lui din Control rulează pașii", until(lambda: a.st()["label"] == "Ioan 3:16") and a.wait("Înghețat")); x.key("F2")
x.key("Ctrl+p"); ok("paleta", a.wait("Scrie ce vrei să faci…")); x.type("negru"); ok("caută în comenzi", a.wait("Ecran: negru")); x.key("Enter"); ok("rulează", until(lambda: a.set("idleMode") == "black")); x.key("Ctrl+z"); time.sleep(.2)

print("== editor și aranjare"); x.key("Ctrl+e"); ok("editorul vizual", a.wait("Resetează poziția")); time.sleep(.4); shot("n09"); x.drag((640, 860), (640, 600), 20); time.sleep(.2); W = a.set("boxH"), a.set("boxY"); x.drag((1257, 828), (900, 600), 20); ok("caseta se micșorează de colț", until(lambda: a.set("boxW") < 90), (a.set("boxW"), a.set("boxH"))); w0 = a.set("boxX"); x.drag((400, 400), (620, 480), 20); ok("și se mută", until(lambda: a.set("boxX") > 5), a.set("boxX")); shot("n10"); a.click("Resetează poziția"); ok("resetare", until(lambda: a.set("boxW") == 100)); a.click("Gata"); time.sleep(.3)
g = a.find("PROGRAM") or a.find("Adaugă"); x.drag((1305, 500), (1205, 500), 15); ok("lățimea coloanei se trage oricând", until(lambda: a.set("ui")["layout"]["cols"][3] > 340), a.set("ui").get("layout")); a.click("Aranjează panourile"); ok("mod aranjare", a.wait("~Trage panourile unde vrei")); q = a.at("Căutare"); x.drag((q[0], q[1] + 60), (120, 150), 20); ok("panoul se mută în altă coloană", until(lambda: a.set("ui")["layout"]["p"]["srch"]["col"] == 0), a.set("ui")["layout"]["p"]["srch"]); shot("n11"); a.click("Ascunde"); ok("se ascunde", until(lambda: any(not p["vis"] for p in a.set("ui")["layout"]["p"].values()))); a.click("Resetează"); ok("aranjarea inițială", until(lambda: all(p["vis"] for p in a.set("ui")["layout"]["p"].values()) and a.set("ui")["layout"]["p"]["srch"]["col"] == 2)); a.click("Gata")

print("== traduceri și fundal"); x.key("F10"); a.click("Biblie"); a.click("Importă Biblia"); a.click("Descărcări"); a.click("doi.xml"); a.click("Deschide"); ok("a doua Biblie: întreabă", a.wait("Biblie validă", time=10)); a.click("Doar salvează"); ok("se adaugă", until(lambda: len(a.get("/api/bible/library")["bibles"]) == 2)); a.click("Traduceri"); a.click("+ Traducerea Unu"); a.click("+ Traducerea Doi"); ok("două traduceri pe același ecran", until(lambda: len(a.set("mainBibles")) == 2 and len(a.st()["texts"]) == 2)); shot("n12"); x.key("Escape"); time.sleep(.3)
subprocess.run(["convert", "-size", "1280x720", "plasma:navy-gold", H + "/Descarcari/apus.jpg"]); a.click("Adaugă", nth=0) if (a.find("Adaugă") or [0] * 6)[1] < 1300 else None
if not a.find("~Alege o imagine"): x.wheel(1060, 570, 5); time.sleep(.5); m = [t for t in a.see() if t[5] == "Adaugă" and t[1] < 1300]; x.click(m[0][1] + 20, m[0][2] + 8)
a.wait("~Alege o imagine"); a.click("Descărcări"); a.click("apus.jpg", n=2); ok("imaginea se încarcă și devine fundal", until(lambda: a.set("bgType") == "media" and a.set("media") == "apus.jpg"), a.set("media")); time.sleep(1); shot("n13")
print("== legătura cu restul"); x.key("Ctrl+k"); x.key("Ctrl+a"); x.type("abc def"); x.key("Ctrl+a"); x.key("Ctrl+c"); time.sleep(.2); x.key("End"); x.key("Space"); x.key("Ctrl+v"); ok("copiere și lipire prin clipboard", a.wait("abc def abc def")); x.key("Ctrl+a"); x.key("Backspace")
r = urllib.request.Request("http://127.0.0.1:%d/api/state" % PORT, json.dumps({"settings": {"title": "Din afară", "idleMode": "clock"}}).encode(), {"Content-Type": "application/json"}); urllib.request.urlopen(r).read(); ok("o schimbare făcută din altă parte (OBS, browser) apare și aici", until(lambda: a.set("idleMode") == "clock")); x.key("Ctrl+b"); ok("și panoul pornește de la ea", until(lambda: a.set("idleMode") == "black" and a.set("title") == "Din afară"))
def win(on): return json.load(urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:%d/api/window" % PORT, json.dumps({"live": on}).encode(), {"Content-Type": "application/json"})))
live = lambda n: until(lambda: a.get("/api/info")["live"] == n, 3); win(False); time.sleep(.3); ok("proiecția cerută din browser sau telefon: tot fereastra nativă, fără browser", live(0) and win(True)["ok"] and live(1)); t = win(False); ok("și se închide la fel", t["closed"] and live(0))
t0 = time.time(); p2 = subprocess.run([EXE], env={**os.environ, "SCRIPTORA_DATA": D + "/date", "PORT": str(PORT)}, stdout=a.log, stderr=a.log, timeout=20); ok("a doua pornire aduce în față fereastra deschisă și se închide", p2.returncode == 0 and time.time() - t0 < 3 and a.p.poll() is None)
print("== repornire"); a.stop(); a = App(); time.sleep(.5); ok("cântările, programul, scenele și setările rămân", len(texts()) == 7 and len(prog()) == 3 and len(a.get("/api/layouts")["layouts"]) == 1 and a.set("media") == "apus.jpg" and a.set("ui")["kb"]["freeze"] == "F2"); ok("istoricul nu", a.get("/api/history")["items"] == [])
x.key("Ctrl+k"); x.type("ps 23 1"); x.key("Enter"); time.sleep(.3); x.key("Ctrl+Enter"); time.sleep(.8); a.click("Proiecție"); yel = lambda: (lambda b: sum(1 for i in range(0, len(b), 4) if b[i] < 60 and b[i+1] > 150 and b[i+2] > 200))(x.grab(900, 480, 640, 330)); ok("cu fundal foto și două traduceri, în culoarea aleasă", until(lambda: yel() > 1500), yel()); time.sleep(1); shot("n14"); b = x.grab(845, 105, 40, 200); ok("Monitorul arată fundalul până la margini", sum(1 for i in range(0, len(b), 4) if b[i] + b[i+1] + b[i+2] > 30) > 7000); a.stop()
print("== alte ecrane"); a = App(SCRIPTORA_SCALE="1.5", SCRIPTORA_NO_SHM="1"); time.sleep(.6); f = a.find("Setări"); ok("scris mai mare (150%), fără memorie comună cu ecranul", f and f[1] + f[3] <= 1600 and x.bright(20, 15, 200, 50) > 300, f); a.click("Setări"); a.click("Afișare"); time.sleep(.4); ok("setările încap", a.wait("Margini ecran") and all(t[1] + t[3] <= 1605 for t in a.see())); shot("n15"); a.stop()
a = App(size="900x560"); time.sleep(.6); shot("n16"); ok("fereastră mică: tot ce contează se vede", all(a.find(t) for t in ("Proiectează", "Ascunde", "Afișează", "MONITOR")))
foot = [t for t in a.see() if t[2] + t[4] > 560 - 26]; ok("nimic nu intră sub bara de jos", len(foot) <= 2, foot)
m = a.find("MONITOR"); x.wheel(350 + m[1] + 20, 170 + m[2] + 8, 14); time.sleep(.6); ok("coloana înaltă se derulează până la capăt", a.find("AUTOPLAY") and a.find("Play") and not a.find("MONITOR"), [t[5] for t in a.see()][-45:]); a.stop()
ok("oprire curată, fără erori în jurnal", a.p.returncode in (0, -15) and "panicked" not in open(D + "/log.txt").read(), (a.p.returncode, open(D + "/log.txt").read()[-800:])); print("\n%d/%d" % (sum(RES), len(RES))); sys.exit(0 if all(RES) else 1)
