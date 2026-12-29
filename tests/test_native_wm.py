"""Fereastra nativă pe un birou: manager de ferestre (tests/miniwm.c), două monitoare, proiector scos și pus la loc, butonul X.
Rulare: xvfb-run -a -s "-screen 0 2400x900x24" python3 tests/test_native_wm.py   (cere gcc și libx11-dev)"""
import json, os, shutil, subprocess, sys, tempfile, time, urllib.request
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import demo_bible
from xtest import X
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); EXE = os.environ.get("SCRIPTORA_ENGINE", ROOT + "/target/release/scriptora"); D = tempfile.mkdtemp(); PORT = 8731; RES = []; SH = os.environ.get("SHOTS")
def ok(n, v, info=""): RES.append(bool(v)); print(("  ok  " if v else "  NU  ") + n + ("" if v else "   → " + str(info)[:600]), flush=True)
def shot(n): SH and subprocess.run(["import", "-window", "root", "-depth", "8", SH + "/" + n + ".png"])
def until(f, t=5):
    e = time.time() + t
    while time.time() < e:
        try:
            v = f()
            if v: return v
        except Exception: pass
        time.sleep(.04)
def api(p, b=None): return json.load(urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:%d%s" % (PORT, p), None if b is None else json.dumps(b).encode(), {"Content-Type": "application/json"}), timeout=5))
subprocess.run(["gcc", "-O1", "-o", D + "/miniwm", ROOT + "/tests/miniwm.c", "-lX11"], check=True)
x = X(); x.monitors(("LAPTOP", 1, 0, 0, 1200, 900), ("PROIECTOR", 0, 1200, 0, 1200, 900))
wm = subprocess.Popen([D + "/miniwm", "2"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True); assert wm.stdout.readline() == "gata\n"
def say(s): wm.stdin.write(s + "\n"); wm.stdin.flush()
def wins():
    say("list"); o = {}
    while (l := wm.stdout.readline().rstrip("\n")) != ".": p = l.split(" ", 6); o["show" if "Proiec" in p[6] or "Proiec" in p[6].encode("latin-1", "ignore").decode("utf-8", "ignore") else "main"] = tuple(map(int, p[:6]))
    return o
demo_bible.build(D + "/b.xml", "Traducerea Unu"); log = open(D + "/log.txt", "w")
env = {**os.environ, "SCRIPTORA_DATA": D + "/date", "SCRIPTORA_BIBLE": D + "/b.xml", "SCRIPTORA_SIZE": "1100x800", "PORT": str(PORT), "HOME": D}
p = subprocess.Popen([EXE], env=env, stdout=log, stderr=log); assert until(lambda: api("/api/info")["hasBible"]); m = until(lambda: wins().get("main")); time.sleep(.5)
ok("panoul pornește pe ecranul principal, cu ramă și cu focus", m and 0 <= m[0] and m[0] + m[2] <= 1200 and m[2:4] == (1100, 800) and m[5], m); shot("w1")
x.type("ps 23 1"); x.key("Ctrl+Enter"); ok("tastele ajung în fereastră", until(lambda: api("/api/state")["label"] == "Psalmii 23:1"))
s = until(lambda: wins().get("show") if wins().get("show", (0,) * 6)[4] else None); ok("proiecția: pe tot ecranul, pe proiector", s and s[:5] == (1200, 0, 1200, 900, 1), s); time.sleep(1); ok("și arată versetul", x.bright(1200, 0, 1200, 900) > 3000, x.bright(1200, 0, 1200, 900)); shot("w2")
ok("tastatura rămâne la panou", wins()["main"][5], wins()); x.key("Ctrl+a"); x.type("ioan 3 16"); x.key("Ctrl+Enter"); ok("scrii mai departe și proiectezi următoarea referință", until(lambda: api("/api/state")["label"] == "Ioan 3:16"), api("/api/state")["label"])
say("other"); ok("focus mutat pe proiecție", until(lambda: wins()["show"][5])); x.type("ps 23 11"); x.key("Backspace"); x.key("Ctrl+Enter"); ok("ce scrii acolo ajunge tot în căutare", until(lambda: api("/api/state")["label"] == "Psalmii 23:1"), api("/api/state")["label"]); x.type("1 ioan 4 9"); x.key("Enter"); time.sleep(.3); x.key("Ctrl+Enter"); ok("și Enter caută", until(lambda: api("/api/state")["label"] == "1 Ioan 4:9"), api("/api/state")["label"]); x.type("ps 23 1"); x.key("Ctrl+Enter"); until(lambda: api("/api/state")["label"] == "Psalmii 23:1")
x.key("Down"); ok("cu focusul pe proiecție, săgeata tot schimbă versetul", until(lambda: api("/api/state")["label"] == "Psalmii 23:2")); ok("în motor proiecția apare deschisă", api("/api/info")["live"] == 1)
x.click(1800, 400, n=2); w = until(lambda: (lambda v: v if not v[4] else None)(wins()["show"])); ok("dublu clic: iese din tot ecranul", w, wins()); time.sleep(.6); c = wins()["show"]; x.click(c[0] + 200, c[1] + 100, n=2); ok("încă o dată: revine pe tot ecranul", until(lambda: wins()["show"][:5] == (1200, 0, 1200, 900, 1)), wins())
x.unmonitor("PROIECTOR"); w = until(lambda: (lambda v: v if not v[4] and v[0] + v[2] <= 1200 else None)(wins()["show"]), 6); ok("proiector scos: proiecția trece într-o fereastră pe laptop, nu peste panou", w and w[2] < 700, wins()); time.sleep(.6); shot("w3")
x.monitors(("PROIECTOR", 0, 1200, 0, 1200, 900)); ok("proiector pus la loc: revine singură pe el", until(lambda: wins()["show"][:5] == (1200, 0, 1200, 900, 1), 6), wins()); time.sleep(.6); ok("cu versetul pe ecran", x.bright(1200, 0, 1200, 900) > 3000); shot("w4")
wins()["show"][5] or say("other"); time.sleep(.2); say("close"); ok("X pe proiecție o închide, panoul rămâne", until(lambda: "show" not in wins()) and "main" in wins() and p.poll() is None and until(lambda: api("/api/info")["live"] == 0), wins())
say("size 900 700"); time.sleep(.5); ok("panoul se redimensionează", wins()["main"][2:4] == (900, 700) and x.bright(wins()["main"][0], wins()["main"][1], 900, 700) > 3000); shot("w5"); say("size 1100 760"); time.sleep(.4)
x.key("Ctrl+Enter"); ok("se redeschide la următoarea afișare", until(lambda: wins().get("show", (0,) * 6)[4] == 1)); time.sleep(.4); say("other"); ok("focusul e pe proiecție", until(lambda: wins()["show"][5])); r = subprocess.run([EXE], env=env, stdout=log, stderr=log, timeout=10); ok("a doua pornire: panoul vine în față, cu focus", r.returncode == 0 and until(lambda: wins()["main"][5]), wins())
say("close"); ok("X pe panou închide tot", until(lambda: p.poll() == 0) is not None and until(lambda: not wins()) , (p.poll(), wins())); log.close(); ok("fără erori în jurnal", "panicked" not in open(D + "/log.txt").read() and "ERROR" not in open(D + "/log.txt").read(), open(D + "/log.txt").read()[-600:])
wm.stdin.close(); wm.wait(5); shutil.rmtree(D, True); print("\n%d/%d" % (sum(RES), len(RES))); sys.exit(0 if all(RES) else 1)
