"""Pornirea animată și fereastra de instalare, cu clicuri și taste pe un ecran virtual.
Rulare, din folderul proiectului: xvfb-run -a -s "-screen 0 1280x800x24" python3 rust/tests/test_setup.py"""
import json, os, shutil, subprocess, sys, tempfile, time, urllib.request
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); sys.path.insert(0, ROOT + "/tests")
import demo_bible
from xtest import X
EXE = os.environ.get("SCRIPTORA_ENGINE", ROOT + "/rust/target/release/scriptora"); D = tempfile.mkdtemp(); PORT = 8741; RES = []; SH = os.environ.get("SHOTS"); x = X(); TR = D + "/urma"
def ok(n, v, info=""): RES.append(bool(v)); print(("  ok  " if v else "  NU  ") + n + ("" if v else "   → " + str(info)[:700]), flush=True)
def shot(n): SH and subprocess.run(["import", "-window", "root", "-depth", "8", SH + "/" + n + ".png"])
def until(f, t=6):
    e = time.time() + t
    while time.time() < e:
        try:
            v = f()
            if v: return v
        except Exception: pass
        time.sleep(.03)
HOME = D + "/acasa"; os.makedirs(HOME); VER = subprocess.run([EXE, "--version"], capture_output=True, text=True).stdout.split()[1]
demo_bible.build(D + "/b.xml", "Traducerea Unu")
ENV = {**{k: v for k, v in os.environ.items() if not k.startswith("XDG_")}, "HOME": HOME, "PORT": str(PORT), "SCRIPTORA_BIBLE": D + "/b.xml", "SCRIPTORA_SIZE": "1280x800"}
def run(exe, *a, **env): return subprocess.Popen([exe, *a], env={**ENV, **env}, stdout=open(D + "/log", "a"), stderr=subprocess.STDOUT)
def get(p): return json.load(urllib.request.urlopen("http://127.0.0.1:%d%s" % (PORT, p), timeout=3))
def post(p, b): return json.load(urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:%d%s" % (PORT, p), json.dumps(b).encode(), {"Content-Type": "application/json"}), timeout=3))
def see():
    try: return [(int(a[1]), int(a[2]), int(a[3]), int(a[4]), a[5]) for a in (l.split(" ", 5) for l in open(TR, encoding="utf-8").read().splitlines()) if len(a) == 6]
    except OSError: return []
def find(t): return next((q for q in see() if t in q[4]), None)
def wait(t, s=5): return until(lambda: find(t), s)
OX, OY = (1280 - 580) // 2, (800 - 406) // 2   # fereastra de instalare stă în mijlocul ecranului
def click(t): q = wait(t); x.click(OX + q[0] + q[2] // 2, OY + q[1] + q[3] // 2); time.sleep(.1)
def gray(X0, Y0, w, h): return x.bright(X0, Y0, w, h, 60)

print("== pornirea")
t0 = time.time(); p = run(EXE, SCRIPTORA_FPS="1"); until(lambda: get("/api/info")["hasBible"]); seen = []
for k in range(26): seen.append((time.time() - t0, x.bright(0, 0, 1280, 60, 90), x.bright(440, 180, 400, 300, 90))); k in (3, 7, 10, 14, 18, 20, 22) and shot("sp%02d" % k); time.sleep(.09)
early = [s for s in seen if s[0] < 1.6]; ok("la început se vede animația, nu panoul", all(s[1] < 60 for s in early) and max(s[2] for s in early) > 1500, early)
ok("apoi apare panoul", until(lambda: x.bright(0, 0, 1280, 60, 90) > 500), seen); took = next((s[0] for s in seen if s[1] > 500), 9); ok("în sub 3 secunde", took < 3.0, took); time.sleep(.5); shot("sp99"); p.terminate(); p.wait(5)
fps = [l for l in open(D + "/log") if l.startswith("cadre")]; print("      " + (fps[0].strip() if fps else "fără cifre")); 
t0 = time.time(); p = run(EXE); until(lambda: get("/api/info")["hasBible"]); time.sleep(.35); x.type("ps 23 4"); x.key("Ctrl+Enter")
ok("scrii încă din timpul animației: nimic nu se pierde", until(lambda: get("/api/state")["label"] == "Psalmii 23:4", 3), get("/api/state")["label"]); time.sleep(1);
p.terminate(); p.wait(5)
p = run(EXE); until(lambda: get("/api/info")["hasBible"]); time.sleep(.4); a = x.bright(0, 0, 1280, 60, 90); x.click(600, 400); ok("un clic o scurtează", a < 60 and until(lambda: x.bright(0, 0, 1280, 60, 90) > 500, 1.1), a); p.terminate(); p.wait(5)
p = run(EXE); until(lambda: get("/api/info")["hasBible"]); post("/api/state", {"settings": {"ui": {"splash": False}}}); time.sleep(.8); p.terminate(); p.wait(5)
p = run(EXE); until(lambda: get("/api/info")["hasBible"]); ok("oprită din setări: panoul apare imediat", until(lambda: x.bright(0, 0, 1280, 60, 90) > 500, .7)); p.terminate(); p.wait(5)

print("== instalarea")
BIN = HOME + "/.local/bin/scriptora"; DESK = HOME + "/.local/share/applications/scriptora.desktop"; T = {"SCRIPTORA_TRACE": TR}
p = run(EXE, "--setup", **T); ok("fereastra de instalare", wait("Scriptora " + VER) and find("Instalează") and find(HOME + "/.local/bin")); time.sleep(.6); shot("in1")
click("Renunță"); ok("Renunță: nu s-a instalat nimic", p.wait(5) == 0 and not os.path.exists(BIN)); os.remove(TR)
p = run(EXE, "--setup", **T); click("Instalează"); time.sleep(.25); shot("in2"); ok("instalat", wait("Scriptora este instalată") and os.access(BIN, os.X_OK) and open(BIN, "rb").read() == open(EXE, "rb").read()); time.sleep(.6); shot("in3")
d = open(DESK).read(); ok("în meniul de aplicații, cu pictogramă", 'Exec="%s"' % BIN in d and "X-Scriptora-Version=" + VER in d and os.path.getsize(HOME + "/.local/share/icons/hicolor/256x256/apps/scriptora.png") > 5000, d)
v = shutil.which("desktop-file-validate"); v and ok("fișierul .desktop este valid", subprocess.run([v, DESK]).returncode == 0)
os.remove(TR); q = find("Deschide"); x.click(OX + 580 - 40 - 95, OY + 349); ok("Deschide Scriptora: pornește programul instalat", until(lambda: get("/api/info")["hasBible"]) and p.wait(5) == 0)
pid = subprocess.run(["pgrep", "-f", BIN], capture_output=True, text=True).stdout.split(); ok("chiar cel din folderul ales", pid)

print("== actualizarea peste programul deschis"); TR = D + "/urma2"; T = {"SCRIPTORA_TRACE": TR}   # programul deschis scrie încă în prima urmă
open(DESK, "w").write(d.replace("X-Scriptora-Version=" + VER, "X-Scriptora-Version=3.0.0")); os.path.exists(TR) and os.remove(TR); time.sleep(.5)
p = run(EXE, "--setup", **T); ok("recunoaște versiunea veche", wait("Înlocuiește versiunea 3.0.0") and find("Actualizează")); time.sleep(.5); shot("in4"); click("Actualizează"); ok("programul deschis s-a închis singur, apoi a fost înlocuit", wait("Scriptora este instalată", 8) and until(lambda: not subprocess.run(["pgrep", "-f", BIN], capture_output=True).stdout, 3), see())
x.key("Escape"); ok("Esc închide", p.wait(5) == 0); ok("versiunea nouă este scrisă", "X-Scriptora-Version=" + VER in open(DESK).read())

print("== dezinstalarea")
data = HOME + "/.local/share/Scriptora"; before = sorted(os.listdir(data)); os.remove(TR)
p = run(BIN, "--uninstall", **T); ok("întreabă întâi", wait("Dezinstalezi Scriptora?") and os.path.exists(BIN)); time.sleep(.5); shot("in5"); click("Dezinstalează"); time.sleep(.2) ; ok("programul și intrarea din meniu au dispărut", until(lambda: not os.path.exists(BIN) and not os.path.exists(DESK)) and wait("Scriptora a fost scoasă")); time.sleep(.5); shot("in6")
ok("Biblia și setările au rămas", before and sorted(os.listdir(data)) == before, (before, os.listdir(data))); x.key("Enter"); ok("Enter închide", p.wait(5) == 0)

print("== fără fereastră și cazuri rele")
alt = D + "/Alt folder cu 100% \"ghilimele\""; r = subprocess.run([EXE, "--setup", "--silent", "--dir", alt], env=ENV, capture_output=True, text=True); ok("--silent, în alt folder, cu semne ciudate în nume", r.returncode == 0 and os.access(alt + "/scriptora", os.X_OK), r.stdout)
r = subprocess.run([EXE, "--uninstall", "--silent"], env=ENV, capture_output=True, text=True); ok("dezinstalarea îl găsește și acolo", r.returncode == 0 and not os.path.exists(alt + "/scriptora"), r.stdout)
r = subprocess.run([EXE, "--uninstall", "--silent"], env=ENV, capture_output=True, text=True); ok("a doua oară spune că nu e instalată", r.returncode == 1 and "nu este instalată" in r.stdout, r.stdout)
os.path.exists(TR) and os.remove(TR); open(D + "/fisier", "w").close(); p = run(EXE, "--setup", "--dir", D + "/fisier/x", **T); click("Instalează"); ok("folder imposibil: spune de ce", wait("Nu pot crea folderul") and find("Încearcă din nou")); time.sleep(.4); shot("in7"); click("Încearcă din nou"); ok("și poți corecta", wait("Folder")); p.terminate(); p.wait(5)
log = open(D + "/log").read(); ok("fără erori în jurnal", "panicked" not in log, log[-500:])
shutil.rmtree(D, True); print("\n%d/%d" % (sum(RES), len(RES))); sys.exit(0 if all(RES) else 1)
