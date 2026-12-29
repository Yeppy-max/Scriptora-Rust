"""Aplicația de Android pe un Android simulat: codul Java din android/src, neatins, peste biblioteca Rust adevărată (compilată pentru calculatorul acesta, cu `--features droid`).
Suprafețele sunt memorie, sistemul e cel din tests/android. Verifică înțelegerea dintre Java și Rust, nu telefonul însuși.
Rulare, din folderul proiectului: python3 tests/test_android.py    (cere JDK 17+ și gcc)"""
import glob, json, os, queue, re, shutil, subprocess, sys, tempfile, threading, time
HERE = os.path.dirname(os.path.abspath(__file__)); R = os.path.dirname(HERE); sys.path.insert(0, HERE + "/android")
import demo_bible, stub
D = tempfile.mkdtemp(); RES = []; SH = os.environ.get("SHOTS"); TR = D + "/urma"; W, H, K = 1080, 2300, 2.625
def ok(n, v, info=""): RES.append(bool(v)); print(("  ok  " if v else "  NU  ") + n + ("" if v else "   → " + str(info() if callable(info) else info)[:900]), flush=True)
def until(f, t=5):
    e = time.time() + t
    while time.time() < e:
        try:
            v = f()
            if v: return v
        except Exception: pass
        time.sleep(.03)

print("== compilarea"); L = D + "/lib"; C = D + "/cls"; os.makedirs(L); JH = os.path.realpath(shutil.which("javac")).rsplit("/bin/", 1)[0]; [os.environ.pop(v, 0) for v in ("JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS")]
subprocess.run(["gcc", "-shared", "-fPIC", "-O1", "-I" + JH + "/include", "-I" + JH + "/include/linux", HERE + "/android/fals.c", "-o", L + "/libandroid.so"], check=True); shutil.copy(L + "/libandroid.so", L + "/liblog.so")
r = subprocess.run(["cargo", "rustc", "--lib", "--release", "--features", "droid", "--crate-type", "cdylib", "--target-dir", R + "/target/droid", "--", "-L", L, "-C", "link-arg=-Wl,-rpath," + L, "-C", "link-arg=-Wl,-z,defs"], cwd=R, capture_output=True, text=True); ok("biblioteca Rust, fără avertismente și fără simboluri lipsă", r.returncode == 0 and "warning" not in r.stderr, r.stderr[-900:]); r.returncode and sys.exit(1)
A = D + "/altul"; os.makedirs(A); [shutil.copytree(R + "/" + n, A + "/" + n) for n in ("src", "assets")]; [shutil.copy(R + "/" + n, A) for n in ("Cargo.toml", "Cargo.lock", "build.rs", "res.rs")]; os.symlink(R + "/frontend", A + "/frontend")
for f in glob.glob(A + "/src/**/*.rs", recursive=True): t = open(f, encoding="utf-8").read(); open(f, "w", encoding="utf-8").write(t.replace('target_os = "linux"', 'target_os = "hurd"').replace('target_os = "android"', 'target_os = "linux"'))
r = subprocess.run(["cargo", "check", "--lib", "--features", "droid", "--target-dir", R + "/target/altul"], cwd=A, capture_output=True, text=True); ok("nimic din ea nu se bazează pe faptul că testul rulează pe Linux", r.returncode == 0 and "warning" not in r.stderr, r.stderr[-900:])
shutil.copy(R + "/target/droid/release/libscriptora.so", L); stub.scrie(D + "/stub"); JAVA = glob.glob(R + "/android/src/**/*.java", recursive=True)
r = [subprocess.run(["javac", "-encoding", "UTF-8", "-Xlint:-options", "-cp", C, "-d", C, *x], capture_output=True, text=True) for x in (glob.glob(D + "/stub/**/*.java", recursive=True), ["--release", "8", *JAVA], [HERE + "/android/Proba.java"])]; r = max(r, key=lambda q: q.returncode); ok("partea de Java, ca în apk.sh (--release 8)", r.returncode == 0, r.stderr[:1500]); r.returncode and sys.exit(1)
sym = subprocess.run(["nm", "-D", "--defined-only", L + "/libscriptora.so"], capture_output=True, text=True).stdout; nat = re.findall(r"static native \w+ (\w+)\(", open(R + "/android/src/ro/scriptora/app/Motor.java").read()); ok("fiecare funcție nativă există în bibliotecă", nat and all("Java_ro_scriptora_app_Motor_" + n in sym for n in nat), nat)
cmd = set(re.findall(r'case "([a-z-]+)":', open(R + "/android/src/ro/scriptora/app/MainActivity.java").read())); rs = "".join(open(f, encoding="utf-8").read() for f in glob.glob(R + "/src/native/*.rs")); sent = set(re.findall(r'(?:phone|call|command)\((?:if \w+ \{ )?&?(?:format!\()?"([a-z-]+)', rs)); ok("fiecare comandă trimisă de Rust este știută de Java", sent and sent <= cmd, sent - cmd)


print("== apk.sh, cu unelte de probă în locul celor de la Google"); SDK = D + "/sdk"; BT = SDK + "/build-tools/34.0.0"; BIN = D + "/bin"; NK = SDK + "/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin"; [os.makedirs(p) for p in (BT, BIN, NK, SDK + "/platforms/android-34", D + "/rs/lib/rustlib/aarch64-linux-android", D + "/tinta/aarch64-linux-android/release")]
def tool(p, t): open(p, "w").write("#!/bin/bash\nset -e\necho \"$(basename $0) $*\" >> %s/chemate\n%s\n" % (D, t)); os.chmod(p, 0o755)
subprocess.run(["jar", "cf", SDK + "/platforms/android-34/android.jar", "-C", C, "android"], check=True); shutil.copy(L + "/libscriptora.so", D + "/tinta/aarch64-linux-android/release/")
OUT_ = 'for ((i=1;i<=$#;i++)); do case "${!i}" in -o|--output|--out) j=$((i+1)); O="${!j}";; esac; done\n'
tool(BT + "/aapt2", OUT_ + '[ $1 = compile ] && { find "$3" -type f > "$O"; exit; }; jar cfM "$O" -C android AndroidManifest.xml'); tool(BT + "/d8", OUT_ + 'echo dex > "$O/classes.dex"'); tool(BT + "/zipalign", 'cp "$4" "$5"'); tool(BT + "/apksigner", '[ $1 = verify ] && exit 0\n' + OUT_ + 'cp "${@: -1}" "$O"'); tool(NK + "/aarch64-linux-android24-clang", ":"); tool(BIN + "/cargo", 'echo "leagă cu $CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER" >> %s/chemate; [ -x "$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER" ]' % D); tool(BIN + "/rustc", "echo %s/rs" % D)
V = re.search(r'version = "(.*?)"', open(R + "/Cargo.toml").read()).group(1); had = os.path.exists(R + "/dist/Scriptora-Android-%s.apk" % V); AP = R + "/dist/Scriptora-Android-%s.apk" % V; had and os.rename(AP, D + "/adevarat.apk")
r = subprocess.run(["bash", R + "/android/apk.sh"], env={**os.environ, "HOME": D + "/acasa", "ANDROID_HOME": SDK, "PATH": BIN + ":" + os.environ["PATH"], "CARGO_TARGET_DIR": D + "/tinta"}, capture_output=True, text=True); z = subprocess.run(["jar", "tf", AP], capture_output=True, text=True).stdout.split() if os.path.exists(AP) else []; os.path.exists(AP) and os.remove(AP); had and shutil.move(D + "/adevarat.apk", AP)
ok("pașii se leagă între ei, iar APK-ul are ce trebuie", r.returncode == 0 and {"AndroidManifest.xml", "classes.dex", "lib/arm64-v8a/libscriptora.so"} <= set(z), (z, r.stdout[-300:], r.stderr[-900:])); ok("cheia de semnare se face o singură dată și e doar a ta", oct(os.stat(D + "/acasa/.config/scriptora/android.jks").st_mode)[-3:] == "600" and oct(os.stat(D + "/acasa/.config/scriptora/android.jks.parola").st_mode)[-3:] == "600")
import xml.etree.ElementTree as ET; m = ET.parse(R + "/android/AndroidManifest.xml").getroot(); NS = "{http://schemas.android.com/apk/res/android}"; refs = set(re.findall(r'"@(\w+)/(\w+)"', open(R + "/android/AndroidManifest.xml").read() + "".join(open(f).read() for f in glob.glob(R + "/android/res/*/*.xml")))); have = {(os.path.basename(os.path.dirname(f)).split("-")[0], os.path.basename(f).rsplit(".", 1)[0]) for f in glob.glob(R + "/android/res/*/*")} | set(re.findall(r'<(color|style) name="(\w+)"', open(R + "/android/res/values/tema.xml").read())); ok("manifestul: activitatea există, resursele cerute la fel, singura permisiune este rețeaua", os.path.exists(R + "/android/src/ro/scriptora/app" + m.find("application/activity").get(NS + "name").replace(".", "/") + ".java") and refs <= have and [q.get(NS + "name") for q in m.findall("uses-permission")] == ["android.permission.INTERNET"], refs - have)

class Phone:
    def __init__(s, name, *start, bible=None):
        s.dir = D + "/" + name; os.makedirs(s.dir + "/files", exist_ok=True); env = {**os.environ, "SCRIPTORA_TRACE": TR, "LD_LIBRARY_PATH": L}; env.pop("SCRIPTORA_BIBLE", 0)
        if bible: env["SCRIPTORA_BIBLE"] = bible
        os.path.exists(TR) and os.remove(TR); s.q = queue.Queue(); s.p = subprocess.Popen(["java", "-Xcheck:jni", "-Djava.library.path=" + L, "-cp", C, "ro.scriptora.app.Proba", s.dir], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(D + "/log", "a"), text=True, encoding="utf-8")
        threading.Thread(target=lambda: [s.q.put(l) for l in s.p.stdout] + [s.q.put(None)], daemon=True).start(); s("porneste", W, H, K, *start); until(see, 10); time.sleep(.6)
    def __call__(s, *a):
        s.p.stdin.write("\t".join(map(str, a)) + "\n"); s.p.stdin.flush(); l = s.q.get(timeout=25)
        if l is None: raise SystemExit("Aplicația a căzut:\n" + open(D + "/log").read()[-3000:])
        if l.startswith("! "): ok("comanda %s" % (a,), False, l)
        return l[2:-1]
    def stop(s): s.p.stdin.close(); s.p.wait(10)
    def state(s): return s("stare")
    def store(s, n): return json.load(open(s.dir + "/files/store/%s.json" % n))
def see():
    try: return [(int(a[1]), int(a[2]), int(a[3]), int(a[4]), a[5]) for a in (l.split(" ", 5) for l in open(TR, encoding="utf-8").read().splitlines()) if len(a) == 6]
    except OSError: return []
def names(): return [q[4] for q in see()]
def find(t, n=0): s = see(); q = [k for k in s if k[4] == t] or [k for k in s if t in k[4]]; return q[n] if len(q) > n else None
def has(t, s=4): return until(lambda: find(t), s)
def tapxy(x, y): a("deget", 0, x, y); time.sleep(.04); a("deget", 1, x, y); a("deget", 2, x, y); time.sleep(.25)
def spot(t, n=0):
    q = until(lambda: find(t, n))
    if not q: raise SystemExit("Nu găsesc „%s” în: %s\n%s" % (t, names()[:80], open(D + "/log").read()[-1500:]))
    return q[0] + q[2] / 2, q[1] + q[3] / 2
def tap(t, n=0): tapxy(*spot(t, n))
def shot(w, name=None):
    """Cadrul de pe telefon (0) sau de pe proiector (1): lățime, înălțime, câte cadre au fost, pixelii."""
    f = D + "/poza"; m = list(map(int, a("poza", w, f).split())); b = open(f, "rb").read() if m[0] else b""
    if SH and name and m[0]: subprocess.run(["convert", "-size", "%dx%d" % (m[0], m[1]), "-depth", "8", "rgba:" + f, "-alpha", "off", SH + "/" + name + ".png"])
    return m[0], m[1], m[2], b
def light(b, lim=170): return sum(1 for i in range(0, len(b), 44) if b[i] > lim and b[i + 1] > lim and b[i + 2] > lim)
def field(): t, x, y, on, multi, starts = a("camp").rsplit("|", 5); return t, int(x), int(y), on == "1", multi == "1", int(starts)
def intent(): return re.search(r"intent=(.*) toast=", a.state()).group(1)

print("== prima pornire"); demo_bible.build(D + "/Biblia mea.xml", "Traducerea Unu"); a = Phone("telefon")
ok("se deschide și întreabă de Biblie", has("Bine ai venit") and find("Alege Biblia"), names); s = shot(0, "a1"); ok("desenează pe toată suprafața telefonului", s[:2] == (W, H) and light(s[3]) > 300, s[:3])
ok("alfa plin și culorile la locul lor (fundal albastru închis, nu maro)", s[3][3] == 255 and s[3][2] > s[3][0], list(s[3][:4]))
tap("Alege Biblia", 1); ok("cere un fișier de la sistem", until(lambda: "OPEN_DOCUMENT" in intent()), intent); a("rezultat"); time.sleep(.3); ok("renunțat: rămâne pe loc", has("Bine ai venit"), names)
tap("Alege Biblia", 1); a("rezultat", "content:" + D + "/Biblia mea.xml"); ok("Biblia aleasă se importă și apar cărțile", has("Geneza", 15) and not find("Bine ai venit"), names); time.sleep(.6); ok("tastatura nu se deschide singură", not field()[3], field); time.sleep(.5); shot(0, "a2")

print("== atingeri"); y = find("Geneza")[1]
a("deget", 0, 500, 1500); [(a("deget", 1, 500, 1500 - k * 40), time.sleep(.012)) for k in range(1, 16)]; time.sleep(.15); a("deget", 2, 500, 900); time.sleep(.2); ok("lista se trage cu degetul", not find("Geneza") or find("Geneza")[1] < y - 300, find("Geneza"))
a("deget", 0, 500, 900); a("deget", 1, 500, 950); a("doua", 5, 1, 500, 950, 700, 1200); [(a("doua", 2, 0, 500, 950 + k * 50, 700, 1200), time.sleep(.01)) for k in range(1, 14)]; time.sleep(.15); a("doua", 6, 1, 500, 1600, 700, 1200); a("deget", 2, 500, 1600); ok("al doilea deget nu încurcă", until(lambda: abs(find("Geneza")[1] - y) < 6, 3), (y, find("Geneza")))
a("deget", 0, *spot("Geneza")); a("deget", 3, 0, 0); time.sleep(.3); ok("un gest luat de sistem nu apasă nimic", find("Exodul"), names)
time.sleep(3); n0 = shot(0)[2]; time.sleep(1); ok("când nu se întâmplă nimic nu desenează degeaba", shot(0)[2] - n0 <= 3, (n0, shot(0)[2]))

print("== tastatura telefonului"); e = names(); tap("ps 23 1 sau cuvinte"); ok("atingerea câmpului o deschide", until(lambda: field()[3]) and not field()[4], field)
a("marime", W, 1300); time.sleep(.3); s = shot(0, "a3"); ok("panoul se strânge deasupra ei", s[:2] == (W, 1300), s[:3])
[a("scrie", c) for c in "ps 23 1"]; ok("ce scrii ajunge în câmp și vin sugestiile", has("Psalmii 23:1"), names); shot(0, "a4"); a("sterge"); a("scrie", "2"); ok("ștersul merge", has("Psalmii 23:2"), names); a("gata"); ok("tasta de căutare deschide capitolul", has("Psalmii 23") and has("El mă paște"), names); ok("și închide tastatura", until(lambda: not field()[3]), field)
a("marime", W, H); time.sleep(.3); st = field()[5]; tapxy(500, 28 * K); ok("altă atingere o deschide iar", until(lambda: field()[3]), field); a("ascunde"); tapxy(500, 28 * K); ok("și dacă ai ascuns-o tu", until(lambda: field()[3]), field); a("inapoi"); ok("înapoi: închide tastatura", until(lambda: not field()[3]) and find("El mă paște"), field)
tap("Cântări"); tapxy(W - 34 * K, (56 + 27) * K); ok("cântare nouă", has("Titlu")); tap("Titlu"); a("scrie", "Slavă Ție 🎵"); tap("Strofa 1, rândul 1"); ok("câmpul mare primește o tastatură cu mai multe rânduri", until(lambda: field()[4] and field()[0] == ""), field); a("scrie", "Întâi și șoaptă\\nAl doilea rând\\n\\nStrofa a doua"); ok("diacritice, rânduri noi, emoji: întregi", has("Slavă Ție 🎵") and until(lambda: any("Al doilea rând" in n for n in names())), names); shot(0, "a5"); a("sterge"); a("scrie", "aX"); a("sterge"); tap("Salvează")
T = until(lambda: [t for t in a.store("texts") if t["title"] == "Slavă Ție 🎵"]); ok("salvată exact așa", T and T[0]["body"] == "Întâi și șoaptă\nAl doilea rând\n\nStrofa a doua", T); ok("tastatura s-a închis", until(lambda: not field()[3]), field)

print("== proiectorul prin cablu sau Miracast"); tap("Slavă Ție 🎵"); ok("strofele", has("Al doilea rând"), names); a("ecran", 1920, 1080); ok("ecranul legat: proiecția pornește singură pe el", until(lambda: shot(1)[:2] == (1920, 1080)) and "treaz=1" in a.state(), a.state); time.sleep(.6); s = shot(1, "a6"); time.sleep(1.2)
tap("Al doilea rând"); ok("strofa atinsă apare pe proiector", until(lambda: shot(1)[3] != s[3] and light(shot(1)[3]) > 500), (light(s[3]), light(shot(1)[3]))); time.sleep(.6); s1 = shot(1, "a7"); shot(0, "a8"); ok("pe proiector e doar textul, pe telefon panoul", light(s1[3]) < 40000 and find("Ascunde"), light(s1[3]))
a("tasta", 25); ok("butonul de volum: strofa următoare", until(lambda: shot(1)[3] != s1[3]) and until(lambda: any("Strofa a doua" in n for n in names())), names); a("tasta", 24); time.sleep(.7)
a("fundal"); ok("alt program în față: proiecția rămâne", shot(1)[:2] == (1920, 1080) and shot(1)[3][:4000] == s1[3][:4000]); time.sleep(.3); a("fata"); time.sleep(.4); ok("revenit: panoul se desenează din nou", shot(0)[:2] == (W, H) and light(shot(0)[3]) > 300)
a("altfel", 1280, 720); ok("proiectorul își schimbă rezoluția: proiecția se reface", until(lambda: shot(1)[:2] == (1280, 720)) and until(lambda: light(shot(1)[3]) > 200), lambda: shot(1)[:3])
a("scos"); ok("cablul scos: totul merge mai departe", until(lambda: shot(1)[0] == 0) and has("Al doilea rând"), names); a("ecran", 3840, 2160); ok("alt proiector, 4K: revine, desenat la cel mult 1920", until(lambda: shot(1)[:2] == (1920, 1080)) and until(lambda: light(shot(1)[3]) > 200), lambda: shot(1)[:3])
a("reface"); ok("activitatea refăcută de Android: și panoul, și proiecția sunt la loc", until(lambda: shot(1)[:2] == (1920, 1080)) and until(lambda: light(shot(0)[3]) > 300) and until(lambda: light(shot(1)[3]) > 200), a.state)
tap("Ascunde"); time.sleep(.8); tapxy(W - 34 * K, 28 * K); ok("foaia de legare știe ecranul", has("Pe proiector se vede doar versetul"), names); shot(0, "a9"); tap("Oprește proiecția"); ok("oprită: ecranul telefonului se poate stinge iar", until(lambda: "treaz=0" in a.state() and shot(1)[0] == 0), a.state); ok("volumul e din nou volum", a("tasta", 25) == "false"); tap("Pornește proiecția"); ok("și pornită la loc", until(lambda: shot(1)[0] == 1920), a.state)
a("scos"); time.sleep(.4); tap("Caută ecrane"); ok("„Fără fir” deschide lista de ecrane a telefonului", until(lambda: "WFD" in intent() or "CAST" in intent()), intent); a("inapoi"); time.sleep(.3)

print("== oglinda"); tapxy(W - 34 * K, 28 * K); q = until(lambda: find("Pe tot ecranul")); 
if not q or q[1] > H - 80: a("deget", 0, 500, 1900); [(a("deget", 1, 500, 1900 - k * 60), time.sleep(.01)) for k in range(1, 14)]; time.sleep(.15); a("deget", 2, 500, 1060); time.sleep(.3)
tap("Pe tot ecranul"); ok("culcat, fără bare, ecran aprins", until(lambda: "orientare=6 bare=0" in a.state() and "treaz=1" in a.state()), a.state); a("inapoi"); ok("înapoi: la panou", until(lambda: "orientare=-1 bare=1" in a.state()) and has("Cântări"), a.state)

print("== fișiere"); F = D + "/Cantari"; os.makedirs(F + "/Colinde"); open(F + "/Întâia.txt", "w").write("Unu\n\nDoi"); open(F + "/Colinde/O, ce veste.txt", "w").write("Veste\n\nBună"); open(F + "/poza.jpg", "w").write("x")
P = glob.glob(HERE + "/ppt/*.ppt*"); [shutil.copy(p, F) for p in P[:2]]
while not find("importă") and not has("Toate folderele", .5): a("inapoi"); tap("Cântări")
n = len(a.store("texts")); tapxy(W - 82 * K, (56 + 27) * K); has("Alege folderul"); shot(0, "a10"); tap("Alege folderul"); ok("importul cere un folder întreg", until(lambda: "TREE" in intent()), names); a("rezultat", "tree:" + F); T = until(lambda: (lambda t: t if len(t) >= n + 2 + len(P[:2]) else None)(a.store("texts")), 8); ok("toate cântările din el, cu subfoldere", T and {"Întâia", "O, ce veste"} <= {t["title"] for t in T} and any("Colinde" in t.get("dir", "") for t in T), lambda: [(t["title"], t.get("dir")) for t in a.store("texts")]); time.sleep(.5); shot(0, "a11"); has("Gata", .5) and tap("Gata")
tap("Biblia"); tap("Biblia"); tap("Geneza"); tapxy(500, 28 * K); until(lambda: field()[3]); open(F + "/Trimisă.txt", "w").write("Din alt program"); a("intent", "android.intent.action.SEND", "content:" + F + "/Trimisă.txt"); ok("„Trimite către Scriptora”", until(lambda: any(t["title"] == "Trimisă" for t in a.store("texts"))), names)
ok("și se deschide, oriunde erai, cu tastatura închisă", has("Din alt program") and until(lambda: not field()[3]), lambda: (names(), field())); open(F + "/Fara extensie", "w").write("Din WhatsApp"); a("intent", "android.intent.action.SEND", "content:" + F + "/Fara extensie"); ok("și un fișier trimis fără extensie", until(lambda: any(t["title"] == "Fara extensie" for t in a.store("texts"))), names)
subprocess.run(["convert", "-size", "640x360", "xc:#c02020", "BMP3:" + D + "/fundal.bmp"]); a("inapoi"); tap("Ecran"); tap("Poza mea"); until(lambda: "image/*" in intent()); a("rezultat", "content:" + D + "/fundal.bmp"); ok("o poză în alt format (HEIC, WebP…) e rescrisă de telefon și devine fundal", until(lambda: "fundal.jpg" in os.listdir(a.dir + "/files/media")), lambda: (names(), os.listdir(a.dir + "/files")))
ex = b"\xff\xe1\x00\x22Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0"; subprocess.run(["convert", "-size", "6000x4000", "gradient:red-blue", "-quality", "80", D + "/x.jpg"]); b = open(D + "/x.jpg", "rb").read(); open(D + "/camera.jpg", "wb").write(b[:2] + ex + b[2:]); tap("Poza mea"); a("rezultat", "content:" + D + "/camera.jpg"); M = a.dir + "/files/media/camera.jpg"; until(lambda: os.path.exists(M)); time.sleep(.5); z = subprocess.run(["identify", "-format", "%w %h", M], capture_output=True, text=True).stdout; ok("poza de 24 MP din cameră: micșorată și întoarsă drept", z == "2000 3000", z)
def down(t):
    for _ in range(12):
        q = find(t)
        if q and q[1] < H - 210 * K: return tap(t)
        a("deget", 0, 500, 1500); [(a("deget", 1, 500, 1500 - k * 50), time.sleep(.01)) for k in range(1, 13)]; time.sleep(.12); a("deget", 2, 500, 900); time.sleep(.2)
    print("      nu ajung la", t, names())
down("Date"); ok("pagina cu date", has("Exportă profilul")); shot(0, "a12"); tap("Exportă profilul"); ok("salvarea cere un loc de la sistem", until(lambda: "CREATE_DOCUMENT" in intent() and ".json" in intent()), intent); a("rezultat", "content:" + D + "/profil.json"); ok("profilul e scris acolo, cu cântările în el", until(lambda: "O, ce veste" in open(D + "/profil.json").read()) and until(lambda: "toast=Salvat" in a.state()), a.state)
a("inapoi"); a("inapoi"); tap("Biblia"); [a("inapoi") for _ in range(2)]; time.sleep(.2); s = a.state(); f0 = int(re.search(r"fundal=(\d)", s).group(1)); a("inapoi"); ok("înapoi de pe prima pagină: aplicația se dă la o parte, nu se închide", until(lambda: int(re.search(r"fundal=(\d)", a.state()).group(1)) == f0 + 1), a.state)

print("== oprirea"); s = a.state(); ok("niciun cadru desenat pe o suprafață luată înapoi", "tarzii=0" in s, s); ok("suprafețele vechi sunt eliberate", "tinute=1" in s, s); a("fundal"); a.p.kill(); a.p.wait(); a = Phone("telefon"); ok("oprită brusc de Android: Biblia și cântările sunt la loc", has("Geneza") and any(t["title"] == "Trimisă" for t in a.store("texts")), names); a.stop()
a = Phone("alt", "content:" + D + "/Biblia mea.xml"); ok("deschisă dintr-un manager de fișiere, cu o Biblie: o importă", has("Geneza", 15), names); a("intent", "android.intent.action.VIEW", "content:" + D + "/profil.json"); ok("profilul de pe alt aparat: întreabă întâi", has("Importă profilul"), names); shot(0, "a13"); tap("Importă", 0) if find("Importă")[4] == "Importă" else None; ok("apoi aduce și cântările", until(lambda: any(t["title"] == "O, ce veste" for t in a.store("texts"))), names); a.stop()
log = open(D + "/log").read(); bad = [l for l in log.splitlines() if "WARNING in native" in l or "FATAL" in l or "panic" in l.lower() or "Panică" in l or "Exception" in l]; ok("fără greșeli de JNI, panici sau excepții", not bad, bad[:6])
shutil.rmtree(D, True); print("\n%d/%d" % (sum(RES), len(RES))); sys.exit(0 if all(RES) else 1)
