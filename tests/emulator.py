"""Pașii probei din emulator (vezi emulator.sh). Aplicația desenează singură totul, deci textele de pe ecran se citesc cu OCR."""
import csv, glob, io, os, re, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import demo_bible
P = "ro.scriptora.app"; RES = []; N = [0]
def sh(*a, **k): return subprocess.run(a, capture_output=True, **k).stdout
def adb(*a): return sh("adb", "shell", *a).decode("utf-8", "replace")
def ok(n, v, info=""): RES.append(bool(v)); print(("  ok  " if v else "  NU  ") + n + ("" if v else "   → " + str(info() if callable(info) else info)[:1500]), flush=True)
def shot(name):
    N[0] += 1; f = "capturi/%02d-%s.png" % (N[0], name); open(f, "wb").write(sh("adb", "exec-out", "screencap", "-p")); return f
def words(f):
    """Cuvintele de pe ecran și locul lor. Textul e deschis pe fond închis, deci imaginea se inversează."""
    subprocess.run(["convert", f, "-alpha", "off", "-colorspace", "Gray", "-negate", "-resize", "150%", "/tmp/o.png"], check=True)
    r = subprocess.run(["tesseract", "/tmp/o.png", "-", "-l", "ron", "--psm", "11", "tsv"], capture_output=True, text=True); t = r.stdout
    if r.returncode: print("      OCR:", r.returncode, r.stderr.strip()[:300], flush=True)
    return [(r["text"], int(r["left"]) / 1.5, int(r["top"]) / 1.5, int(r["width"]) / 1.5, int(r["height"]) / 1.5) for r in csv.DictReader(io.StringIO(t), delimiter="\t", quoting=csv.QUOTE_NONE) if r["text"] and r["text"].strip()]
def text(w): return " ".join(q[0] for q in w)
def look(name, what=None, t=12):
    e = time.time() + t
    while True:
        w = words(shot(name))
        if what is None or re.search(what, text(w)) or time.time() > e: return w
        time.sleep(1)
def tap(w, what, last=False, below=0):
    q = [k for k in w if re.search(what, k[0]) and k[2] > below]
    if not q: ok("găsesc „%s” pe ecran" % what, False, text(w)); return False
    k = q[-1 if last else 0]; adb("input", "tap", str(int(k[1] + k[3] / 2)), str(int(k[2] + k[4] / 2))); time.sleep(1); return True
def alive(): return adb("pidof", P).strip()
def ime(): return "mInputShown=true" in adb("dumpsys", "input_method")
def size(f): return [int(x) for x in sh("identify", "-format", "%w %h", f).split()]

demo_bible.build("/tmp/Biblia.xml", "Traducerea Unu"); open("/tmp/Cantare de proba.txt", "w").write("Strofa unu aici\n\nRefrenul acesta\n\nStrofa doi aici")
for f in ("Biblia.xml", "Cantare de proba.txt"): subprocess.run(["adb", "push", "/tmp/" + f, "/data/local/tmp/" + f.replace(" ", "_")], check=True, capture_output=True)
adb("chmod", "644", "/data/local/tmp/Biblia.xml", "/data/local/tmp/Cantare_de_proba.txt")
print("==", adb("getprop", "ro.build.version.release").strip(), adb("wm", "size").strip(), adb("wm", "density").strip())
r = subprocess.run(["adb", "install", "-r", sorted(glob.glob("dist/Scriptora-Android-*.apk"))[-1]], capture_output=True, text=True); ok("se instalează", "Success" in r.stdout, r.stdout + r.stderr)
adb("logcat", "-c"); r = adb("am", "start", "-W", "-n", P + "/.MainActivity"); ok("pornește", "Status: ok" in r, r); time.sleep(4)
w = look("pornire", "(?i)bine ai venit|Biblia"); ok("se vede prima pagină", re.search("(?i)bine ai venit|Alege", text(w)), text(w)); pid = alive(); ok("programul trăiește", pid)
r = adb("am", "start", "-a", "android.intent.action.VIEW", "-d", "file:///data/local/tmp/Biblia.xml", "-t", "text/xml", "-n", P + "/.MainActivity"); w = look("biblia", "Geneza|Exodul", 25); ok("importă Biblia și arată cărțile", re.search("Geneza|Exodul", text(w)), text(w)); ok("tastatura nu se deschide singură", not ime())
if tap(w, "Geneza"):
    w = look("capitole"); g = [k for k in w if "Geneza" in k[0]]; tap(w, "^[3-5]$", below=g[0][2] + 40 if g else 300);   # OCR-ul nu vede mereu cifra 1
    w = look("versete", "Prob"); ok("versetele capitolului", len(re.findall("Prob", text(w))) > 2, text(w)); tap(w, "Prob", True); w = look("proiectat", "Ascunde"); ok("versetul atins e pregătit pentru proiecție", re.search("Ascunde", text(w)), text(w))
print("== al doilea ecran (simulat de Android)"); adb("settings", "put", "global", "overlay_display_devices", "1280x720/213"); time.sleep(5); w = look("doua-ecrane", r"Geneza \d+[:.]\d+.*Geneza \d+[:.]\d+"); d = adb("dumpsys", "window", "windows"); D = adb("dumpsys", "display")
win = [l.strip() for l in d.splitlines() if P in l and "Window #" in l]; ok("proiecția s-a deschis singură pe el", len(win) >= 2, lambda: (win, re.findall(r"DisplayDeviceInfo\{[^\n]{0,300}", D))); ok("versetul se citește și pe al doilea ecran, nu doar pe telefon", len(re.findall(r"Geneza \d+[:.]\d+", text(w))) >= 2, text(w)); ok("programul trăiește", alive() == pid, alive())
s = adb("dumpsys", "SurfaceFlinger", "--list"); print("      suprafețe:", [l for l in s.splitlines() if P in l or "Overlay" in l or "resentation" in l][:12])
a = shot("inainte"); adb("input", "keyevent", "25"); time.sleep(2); b = shot("dupa-volum"); q = subprocess.run(["compare", "-metric", "AE", "-fuzz", "8%", a, b, "null:"], capture_output=True, text=True).stderr; ok("butonul de volum schimbă ce se vede", float(q.split()[0]) > 500, q)
adb("settings", "delete", "global", "overlay_display_devices"); time.sleep(3); d = adb("dumpsys", "window", "windows"); ok("ecranul scos: proiecția se închide, aplicația merge", len([l for l in d.splitlines() if P in l and "Window #" in l]) == 1 and alive() == pid, alive())
print("== cântări și tastatură"); adb("am", "start", "-a", "android.intent.action.VIEW", "-d", "file:///data/local/tmp/Cantare_de_proba.txt", "-t", "text/plain", "-n", P + "/.MainActivity"); time.sleep(3); w = look("cantare"); ok("cântarea trimisă din alt program se deschide", re.search("Refrenul", text(w)), text(w)); W, H = size(sorted(glob.glob("capturi/*.png"))[-1])
nav = [k for k in w if re.search("(?i)c[âa]nt[ăa]ri", k[0]) and k[2] > H * .85]
if nav: adb("input", "tap", str(int(nav[0][1] + nav[0][3] / 2)), str(int(nav[0][2]))); time.sleep(1)
w = look("lista-cantari", "(?i)proba"); ok("cântarea deschisă din alt program e în listă", re.search("(?i)proba", text(w)), text(w))
tap(w, "(?i)cuvinte|^sau$"); time.sleep(1); ok("atinsă căutarea, se deschide tastatura", ime()); adb("input", "text", "ps%s23%s1"); time.sleep(2); w = look("cautare", "Psalm"); ok("textul scris ajunge în căutare și apar sugestii", "Psalm" in text(w), text(w)); adb("input", "keyevent", "66"); time.sleep(2); w = look("psalm", "Domnul|storul"); ok("Enter deschide capitolul", re.search("Domnul|storul", text(w)), text(w))
print("== rotire, fundal, repornire"); adb("settings", "put", "system", "accelerometer_rotation", "0"); adb("settings", "put", "system", "user_rotation", "1"); time.sleep(4); f = shot("culcat"); ok("culcat: se așază pe lat", size(f)[0] > size(f)[1] and len(words(f)) > 10 and alive() == pid, (size(f), alive())); adb("settings", "put", "system", "user_rotation", "0"); time.sleep(3)
adb("input", "keyevent", "3"); time.sleep(2); adb("am", "start", "-n", P + "/.MainActivity"); time.sleep(3); f = shot("revenit"); ok("trimis în fundal și adus înapoi", len(words(f)) > 10 and alive() == pid, alive())
adb("am", "force-stop", P); adb("am", "start", "-W", "-n", P + "/.MainActivity"); w = look("repornit", "Geneza|Psalm"); ok("după o oprire forțată, Biblia e la loc", re.search("Geneza|Psalm|Exodul", text(w)), text(w))
log = sh("adb", "logcat", "-d").decode("utf-8", "replace"); open("capturi/logcat.txt", "w").write(log); bad = [l for l in log.splitlines() if re.search(r"Fatal signal.*(scriptora|o\.scriptora\.app)|FATAL EXCEPTION|JNI DETECTED|panicked", l)]; fe = [l for l in log.splitlines() if "AndroidRuntime: Process: " in l]; bad = [l for l in bad if "FATAL EXCEPTION" not in l] + [l for l in fe if P in l]   # și programele Google din emulator mai cad; ok("nicio cădere în jurnalul sistemului", not bad, "\n".join(bad[:12])); mine = [l for l in log.splitlines() if re.search(r"\b[EW]\b.*(?i:scriptora)", l)]; print("      din jurnal:\n        " + "\n        ".join(l[:220] for l in mine[-15:]))
print("\n%d/%d" % (sum(RES), len(RES))); sys.exit(0 if all(RES) else 1)
