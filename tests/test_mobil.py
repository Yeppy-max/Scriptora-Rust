"""Interfața de telefon (--mobil), cu „degetul” pe un ecran virtual: atingeri, trageri, apăsări lungi, al doilea ecran, ecranul din rețea.
Rulare, din folderul proiectului: xvfb-run -a -s "-screen 0 1280x1000x24" python3 tests/test_mobil.py"""
import json, os, re, shutil, socket, subprocess, sys, tempfile, time, urllib.error, urllib.request
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
import demo_bible
from xtest import X
EXE = os.environ.get("SCRIPTORA_ENGINE", ROOT + "/target/release/scriptora"); D = tempfile.mkdtemp(); PORT = 8751; RES = []; SH = os.environ.get("SHOTS"); x = X(); TR = D + "/urma"
def ok(n, v, info=""): RES.append(bool(v)); print(("  ok  " if v else "  NU  ") + n + ("" if v else "   → " + str(info() if callable(info) else info)[:900]), flush=True)
def until(f, t=4):
    e = time.time() + t
    while time.time() < e:
        try:
            v = f()
            if v: return v
        except Exception: pass
        time.sleep(.03)
demo_bible.build(D + "/b.xml", "Traducerea Unu"); demo_bible.build(D + "/b2.xml", "Traducerea Doi")
SONGS = [{"id": "s0", "title": "Cântare de probă", "body": "Strofa unu, rândul unu\nStrofa unu, rândul doi\n\n[Refren]\nRefrenul de probă\nîncă un rând\n\nStrofa doi, rândul unu\nStrofa doi, rândul doi", "dir": "Colinde"}] + [{"id": "s%d" % k, "title": "Cântarea numărul %d" % k, "body": "Vers %d\n\nAlt vers %d" % (k, k), "dir": "Tineret" if k % 2 else "Colinde"} for k in range(1, 60)]
W, H, K, OX, OY, P = 412, 892, 1, 0, 0, None
def start(size=(412, 892), scale=1, data="date", bible=True, songs=True):
    """Pornește aplicația cu un ecran de telefon de mărimea dată (în puncte), la densitatea dată."""
    global W, H, K, OX, OY, P
    stop(); os.path.exists(TR) and os.remove(TR); W, H, K = size[0], size[1], scale; os.makedirs(D + "/" + data + "/store", exist_ok=True)
    if songs and not os.path.exists(D + "/" + data + "/store/texts.json"): json.dump(SONGS, open(D + "/" + data + "/store/texts.json", "w"))
    pw, ph = int(W * K), int(H * K); OX, OY = max(0, (1280 - pw) // 2), max(0, (1000 - ph) // 2)
    env = {**os.environ, "HOME": D, "SCRIPTORA_DATA": D + "/" + data, "PORT": str(PORT), "SCRIPTORA_SIZE": "%dx%d" % (pw, ph), "SCRIPTORA_SCALE": str(K), "SCRIPTORA_TRACE": TR}
    env.pop("SCRIPTORA_BIBLE", 0)
    if bible: env["SCRIPTORA_BIBLE"] = D + "/b.xml"
    P = subprocess.Popen([EXE, "--mobil"], env=env, stdout=open(D + "/log", "a"), stderr=subprocess.STDOUT); until(lambda: get("/api/info") and see()); time.sleep(.5)
def stop():
    if P and P.poll() is None: P.terminate(); P.wait(5)
def get(p): return json.load(urllib.request.urlopen("http://127.0.0.1:%d%s" % (PORT, p), timeout=3))
def stored(): return json.load(open(D + "/date/store/texts.json"))
def st(k): return get("/api/state").get(k)
def see():
    try: return [(int(a[1]), int(a[2]), int(a[3]), int(a[4]), a[5]) for a in (l.split(" ", 5) for l in open(TR, encoding="utf-8").read().splitlines()) if len(a) == 6]
    except OSError: return []
def names(): return [q[4] for q in see()]
def find(t, n=0): s = see(); q = [k for k in s if k[4] == t] or [k for k in s if t in k[4]]; return q[n] if len(q) > n else None
def has(t, s=3): return until(lambda: find(t), s)
def gone(t, s=3): return until(lambda: not find(t), s)
def at(X_, Y_): return OX + X_ * K, OY + Y_ * K
def spot(t, n=0):
    q = until(lambda: find(t, n))
    if not q: raise SystemExit("Nu găsesc „%s” în: %s" % (t, names()[:80]))
    return OX + q[0] + q[2] // 2, OY + q[1] + q[3] // 2   # urma e în pixeli, nu în puncte
def tap(t, n=0): x.click(*spot(t, n)); time.sleep(.3)
def tapxy(a, b): x.click(*at(a, b)); time.sleep(.3)
def hold(a, b, t=.62): x.move(a, b); x.down(); time.sleep(t); x.up(); time.sleep(.3)
def drag(x0, y0, x1, y1, t=.12, steps=10, up=True, rest=0):
    x.move(*at(x0, y0)); x.down()
    for i in range(1, steps + 1): x.move(*at(x0 + (x1 - x0) * i / steps, y0 + (y1 - y0) * i / steps)); time.sleep(t / steps)
    time.sleep(rest); up and x.up()
def shot(n): SH and subprocess.run(["import", "-window", "root", "-depth", "8", "-crop", "%dx%d+%d+%d" % (W * K, H * K, OX, OY), "+repage", SH + "/" + n + ".png"])
def esc(): x.key("Escape"); time.sleep(.25)

print("== Biblia"); start()
ok("se deschide la cărți, cu cele patru file", has("Geneza") and all(find(t) for t in ("Biblia", "Cântări", "Program", "Ecran", "VECHIUL TESTAMENT")), names); shot("m1")
y0 = find("Geneza")[1]; drag(200, 600, 200, 300, rest=.12); a = until(lambda: find("Psalmii")); time.sleep(.2); y1 = find("Exodul") or find("Geneza"); ok("tragi cu degetul: lista merge după el și nu deschide nimic", st("text") in ("", None) and find("VECHIUL TESTAMENT") is None or find("VECHIUL TESTAMENT")[1] < y0 - 200, (y0, y1))
drag(200, 300, 200, 640, rest=.12); time.sleep(.5); ok("înapoi sus", abs((find("Geneza") or (0, -999))[1] - y0) < 3, find("Geneza"))
drag(200, 640, 200, 420, t=.05, steps=6); a = [q[1] for q in [find("Psalmii") or (0, 9999)]][0]; time.sleep(.5); q = names(); ok("o tragere scurtă și repede aruncă lista mai departe", "Geneza" not in q, q[:30]); time.sleep(.4)
drag(200, 200, 200, 700, t=.05); time.sleep(1.2); ok("și se oprește la capăt", has("Geneza"))
tap("Psalmii"); ok("capitolele cărții", has("Psalmii") and has("23") and find("150") is None or find("150")); shot("m2"); tap("23")
ok("versetele capitolului; nimic nu s-a proiectat încă", has("Psalmii 23") and has("Domnul este Păstorul") and not st("visible"), names); shot("m3")
tap("Domnul este Păstorul"); ok("o atingere proiectează", until(lambda: st("label") == "Psalmii 23:1" and st("visible")), lambda: st("label"))
r = find("El mă paște"); hold(*spot("El mă paște")); ok("ținut apăsat: mai multe acțiuni", has("De aici până la") and find("Copiază textul") and st("label") == "Psalmii 23:1", names); shot("m4")
tap("De aici până la"); ok("se alege ultimul verset", has("Atinge ultimul verset")); tap("îmi înviorează"); ok("intervalul s-a proiectat", until(lambda: st("label") == "Psalmii 23:2-3"), lambda: st("label")); shot("m5")
hold(*spot("El mă paște")); tapxy(200, 60); ok("o atingere în afara foii o închide, fără altceva", gone("Copiază textul") and st("label") == "Psalmii 23:2-3", names)
q = find("Ascunde"); tap("Ascunde"); ok("Ascunde", until(lambda: not st("visible")) and has("Arată")); tap("Arată"); ok("Arată", until(lambda: st("visible")))
nx = (412 - 40, q[1] + q[3] // 2); tapxy(*nx); ok("butonul Înainte", until(lambda: st("label") == "Psalmii 23:4"), lambda: st("label")); tapxy(40, nx[1]); ok("butonul Înapoi", until(lambda: st("label") == "Psalmii 23:3"), lambda: st("label"))
esc(); ok("înapoi: capitolele", has("23") and not find("Domnul este Păstorul"), names); esc(); ok("înapoi: cărțile, cu cele recente", has("RECENTE") and find("Psalmii 23:1"), names); shot("m6")

print("== căutarea")
tapxy(200, 28); x.type("ps 23 1"); ok("sugestia apare cum scrii", has("Psalmii 23:1") and has("Domnul este Păstorul"), names); shot("m7"); x.key("Enter"); ok("Enter deschide capitolul, fără să schimbe proiecția", has("El mă paște") and st("label") == "Psalmii 23:3", names); tap("Domnul este Păstorul"); ok("iar o atingere îl proiectează", until(lambda: st("label") == "Psalmii 23:1"), lambda: st("label"))
tapxy(200, 28); x.key("Ctrl+A"); x.type("pastor"); time.sleep(.4); s = [n for n in names() if ":" in n]; ok("caută cuvinte și fără diacritice", s, names); x.key("Enter"); ok("lista rezultatelor", has("Rezultate ("), names); shot("m8"); esc(); esc()

print("== cântările")
tap("Cântări"); ok("lista", has("Cântare de probă") and has("Caută în 60 de cântări") or find("Caută în 60"), names); shot("m9"); tap("Cântare de probă"); ok("strofele, fără să se proiecteze ceva", has("Refrenul de probă") and st("label") == "Psalmii 23:1", names)
tap("Refrenul de probă"); ok("strofa atinsă se proiectează", until(lambda: "Refrenul de probă" in st("text")), lambda: st("text")); shot("m10"); esc(); ok("înapoi la listă", has("Toate folderele"))
tapxy(150, 56 + 27); x.type("numarul 7"); ok("filtrul", until(lambda: find("Cântarea numărul 7") and not find("Cântarea numărul 8")), names); x.key("Enter"); x.key("Ctrl+A"); tapxy(150, 56 + 27); x.key("Ctrl+A"); x.key("Backspace"); time.sleep(.2); esc()
tapxy(412 - 34, 56 + 27); ok("cântare nouă", until(lambda: any("Titlu" in n for n in names())), names); time.sleep(.3); shot("m11"); q = find("Titlu"); x.type("Cantare noua"); time.sleep(.1); x.key("Tab"); x.type("Randul unu\nal doilea"); time.sleep(.2); shot("m12"); tap("Salvează"); ok("salvată", until(lambda: any(s["title"] == "Cantare noua" and "al doilea" in s["body"] for s in stored())), names)

print("== programul"); time.sleep(.3)
r = spot("Cântare de probă", 1); x.click(OX + 412 - 34, r[1]); time.sleep(.3); tap("Biblia"); find("Psalmii 23:1") or esc(); tap("Psalmii 23:1"); r = spot("El mă paște"); x.click(OX + 412 - 34, r[1]); time.sleep(.2)
tap("Program"); ok("au ajuns în program, în ordine", has("♪ Cântare de probă") and find("Psalmii 23:2") and find("♪ Cântare de probă")[1] < find("Psalmii 23:2")[1], names); shot("m13")
r = spot("Psalmii 23:2"); hold(*r); ok("ținut apăsat: mută sau scoate", has("Mută mai sus")); shot("m14"); tap("Mută mai sus"); ok("mutat, iar foaia a rămas deschisă", find("Mută mai sus") and until(lambda: find("Psalmii 23:2") and find("♪ Cântare de probă")), names); tapxy(200, 60); ok("ordinea nouă", until(lambda: find("Psalmii 23:2")[1] < find("♪ Cântare de probă")[1]), names)
tap("Înainte"); ok("Înainte pornește programul și rămâi în el", until(lambda: st("label") == "Psalmii 23:2") and find("Golește") is None and find("Program"), lambda: st("label")); tap("Înainte"); ok("apoi cântarea", until(lambda: "Strofa unu" in st("text")), lambda: st("text"))
hold(*spot("♪ Cântare de probă")); tap("Scoate din program"); ok("scoasă", gone("♪ Cântare de probă"), names)

print("== proiectorul")
tap("Ecran"); ok("fără proiector: spune cum se leagă", has("Leagă proiectorul") and find("Prin cablu, fără fir sau în browser"), names); shot("m15"); tap("Leagă proiectorul"); ok("cele patru căi", all(has(t) for t in ("Prin cablu", "Fără fir", "În browser", "Caută ecrane")), names); time.sleep(.3); shot("m16"); esc()
X().monitors(("TELEFON", 1, 0, 0, 850, 1000), ("PROIECTOR", 0, 850, 0, 430, 242)); ok("apare un al doilea ecran: proiecția pornește singură, pe el", until(lambda: x.bright(850, 0, 430, 242, 90) > 300, 4) and has("Proiectorul e legat"), names); shot("m17"); SH and subprocess.run(["import", "-window", "root", "-depth", "8", SH + "/m18.png"])
def lit(): return x.grab(870, 20, 390, 200)
tap("Biblia"); esc(); esc(); tapxy(200, 28); x.key("Ctrl+A"); x.type("ps 23 4"); a = lit(); x.key("Enter"); time.sleep(.4); tap("4"); ok("versetul ales pe telefon apare pe proiector", until(lambda: st("label") == "Psalmii 23:4") and until(lambda: lit() != a), lambda: st("label")); time.sleep(.6); a = lit()
tapxy(*nx); ok("Înainte schimbă și proiectorul", until(lambda: st("label") == "Psalmii 23:5") and until(lambda: lit() != a), lambda: st("label"))
X().unmonitor("PROIECTOR"); X().unmonitor("TELEFON"); time.sleep(.8); tap("Ecran"); ok("scos cablul: telefonul merge mai departe", has("Leagă proiectorul") and P.poll() is None, names)

print("== oglinda")
tap("Leagă proiectorul"); time.sleep(.3); drag(200, 700, 200, 250, t=.2); time.sleep(.6); tap("Pe tot ecranul"); time.sleep(.6); shot("m19"); ok("versetul pe tot ecranul telefonului", not find("Cântări") and has("ține apăsat: ieșire"), names); a = st("label"); tapxy(380, 500); ok("atins în dreapta: înainte", until(lambda: st("label") == "Psalmii 23:6"), lambda: st("label")); tapxy(30, 500); ok("atins în stânga: înapoi", until(lambda: st("label") == a), lambda: st("label")); hold(*at(200, 400)); ok("ținut apăsat: ieșire", has("Cântări"), names)

print("== ecranul din rețea")
tap("Ecran"); tap("Leagă proiectorul"); time.sleep(.3); y = find("În browser")[1]; tap("Pornește"); u = until(lambda: next(m.group(0) for n in names() for m in [re.search(r"\d+\.\d+\.\d+\.\d+:\d+", n)] if m), 3); ok("arată adresa", u or find("nu este în nicio rețea"), names); shot("m20")
port = next((p for p in range(8080, 8090) if not socket.socket().connect_ex(("127.0.0.1", p))), 0); B = "http://127.0.0.1:%d" % port
def web(p, **k): return urllib.request.urlopen(urllib.request.Request(B + p, **k), timeout=3)
def code(p, **k):
    try: return web(p, **k).status
    except urllib.error.HTTPError as e: return e.code
    except Exception as e: return str(e)
h = web("/").read().decode(); ok("adresa dă ecranul de proiecție", "<html" in h.lower() and "Scriptora" in h, h[:300]); j = json.load(web("/api/state")); ok("cu versetul de acum", j.get("label") == st("label"), str(j)[:300])
ok("doar de privit: nimic nu se poate schimba prin ea", all(c in (403, 404, 405) for c in [code("/api/state", data=b'{"text":"x"}', headers={"Content-Type": "application/json"}), code("/api/quit", data=b"{}", headers={"Content-Type": "application/json"}), code("/api/texts"), code("/api/state", headers={"Host": "rau.example.com"})]), [code("/api/state", data=b'{}'), code("/api/texts"), code("/api/state", headers={"Host": "rau.example.com"})]); ok("textul proiectat a rămas", st("label") == j["label"])
ev = next((m for m in re.findall(r"EventSource\(['\"`]([^'\"`]+)", h + "".join(web(s).read().decode() for s in re.findall(r'src="(/[^"]+\.js)"', h)))), "/api/events"); s = socket.create_connection(("127.0.0.1", port)); s.sendall(("GET %s HTTP/1.1\r\nHost: 127.0.0.1:%d\r\n\r\n" % (ev.split("$")[0].split("?")[0], port)).encode()); s.settimeout(3)
ok("telefonul vede că privește cineva", has("Un ecran privește acum") or has("privesc acum"), names); shot("m21"); tapxy(200, 40); esc(); time.sleep(.2); buf = b""; tapxy(*nx)
def more():
    global buf
    buf += s.recv(65536); return st("label").encode() in buf or json.dumps(st("label")).encode()[1:-1] in buf
ok("schimbarea ajunge imediat la cel care privește", until(more), lambda: buf[-300:]); tap("Ecran"); tap("Se vede în rețea"); time.sleep(.3); tap("Oprește"); ok("oprit: adresa nu mai răspunde", until(lambda: code("/") != 200), lambda: code("/")); esc(); s.close()

print("== setările")
q = [t for t in ("Text", "Teme", "Biblii", "Ecran") if t]; drag(200, 620, 200, 120, t=.1); time.sleep(.9); tap("Text"); time.sleep(.3); shot("m22"); ok("pagina de setări pentru text", has("Text") and len(names()) > 12, names); y = [n for n in names()]; esc(); ok("înapoi la lista setărilor", has("TOATE SETĂRILE") or has("Ceas"), names)
stop(); start(); tap("Program"); ok("după repornire programul și cântările sunt la loc", has("Psalmii 23:2") and any(s["title"] == "Cantare noua" for s in stored()), names)

print("== culcat, tabletă, ecran dens")
start((892, 412)); ok("culcat: monitorul stă în dreapta", has("Geneza") and find("Arată")[0] > 500, names); tapxy(200, 28); x.type("ps 23 2"); x.key("Enter"); time.sleep(.4); tap("2"); ok("merge la fel", until(lambda: st("label") == "Psalmii 23:2") and has("El mă paște")); time.sleep(.4); shot("m23")
start((1180, 800)); tap("Cântări"); tap("Cântare de probă"); tap("Refrenul de probă"); ok("tabletă", until(lambda: "Refrenul" in st("text"))); time.sleep(.5); shot("m24")
start((400, 380), 2.6); ok("densitate 2,6: textul se așază la fel, iar atingerile nimeresc", has("Geneza", 5), names); tap("Geneza"); tap("1"); ok("a mers", has("Geneza 1") and until(lambda: any("început" in n for n in names())), names); time.sleep(.3); shot("m25")

print("== prima pornire")
start(data="gol", bible=False, songs=False); ok("întreabă de Biblie", has("Bine ai venit") and find("Alege Biblia"), names); time.sleep(.5); shot("m26"); tap("Doar cântări, deocamdată"); ok("se poate începe doar cu cântări", has("Importă cântările"), names); shot("m27")
stop(); log = open(D + "/log").read(); ok("fără erori în jurnal", "panicked" not in log and "Panică" not in log, log[-700:])
shutil.rmtree(D, True); print("\n%d/%d" % (sum(RES), len(RES))); sys.exit(0 if all(RES) else 1)
