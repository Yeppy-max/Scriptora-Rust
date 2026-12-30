"""Aplicația și instalatorul pe un Windows adevărat, cu mouse și tastatură. Făcut pentru GitHub Actions (.github/workflows/release.yml).
Rulare, pe Windows: pip install pillow && python tests/windows.py <folderul cu fișierele .exe>
Atenție: instalează și dezinstalează Scriptora pentru utilizatorul curent; Biblia, cântările și setările lui nu sunt atinse."""
import ctypes as C, glob, json, os, subprocess, sys, tempfile, time, urllib.request, winreg
from ctypes import wintypes as T
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import demo_bible
from PIL import ImageGrab
U = C.WinDLL("user32", use_last_error=True); U.SetProcessDPIAware(); RES = []; D = tempfile.mkdtemp(); PORT = 8761; TR = os.path.join(D, "urma"); N = [0]; os.makedirs("capturi", exist_ok=True)
DIST = os.path.abspath(sys.argv[1]); SETUP = glob.glob(DIST + "/Scriptora-Setup-*-x64.exe")[0]; PORTABLE = next(f for f in glob.glob(DIST + "/Scriptora-*-x64.exe") if "Setup" not in f); VER = os.path.basename(PORTABLE).split("-")[1]
KEY = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\ScriptoraNativ"; DIR = os.path.join(os.environ["LOCALAPPDATA"], "Programs", "Scriptora Nativ"); EXE = os.path.join(DIR, "scriptora.exe"); START = os.path.join(os.environ["APPDATA"], r"Microsoft\Windows\Start Menu\Programs\Scriptora.lnk")
def ok(n, v, info=""): RES.append(bool(v)); print(("  ok  " if v else "  NU  ") + n + ("" if v else "   → " + str(info() if callable(info) else info)[:1200]), flush=True)
def until(f, t=6):
    e = time.time() + t
    while time.time() < e:
        try:
            v = f()
            if v: return v
        except Exception: pass
        time.sleep(.05)
def shot(name): N[0] += 1; i = ImageGrab.grab(); i.save("capturi/%02d-%s.png" % (N[0], name)); return i.convert("L")
def light(box=None, lim=150): i = ImageGrab.grab(bbox=box).convert("L"); return sum(i.histogram()[lim:])
class INPUT(C.Structure):
    class KI(C.Structure): _fields_ = [("vk", T.WORD), ("scan", T.WORD), ("flags", T.DWORD), ("time", T.DWORD), ("extra", C.c_size_t), ("pad", C.c_byte * 8)]
    _fields_ = [("type", T.DWORD), ("ki", KI)]
def send(vk, scan, flags): i = INPUT(1, INPUT.KI(vk, scan, flags, 0, 0)); U.SendInput(1, C.byref(i), C.sizeof(i))
VK = {"Ctrl": 0x11, "Enter": 0x0D, "Escape": 0x1B, "Down": 0x28, "Up": 0x26, "F10": 0x79, "Home": 0x24, "Backspace": 8}
def key(s):
    k = [VK.get(p) or ord(p.upper()) for p in s.split("+")]; f = lambda v: 1 if v in (0x26, 0x28, 0x24) else 0
    for v in k: send(v, U.MapVirtualKeyW(v, 0), f(v))
    for v in reversed(k): send(v, U.MapVirtualKeyW(v, 0), 2 | f(v))
    time.sleep(.12)
def write(s):
    for c in s: send(0, ord(c), 4); send(0, ord(c), 6); time.sleep(.012)
    time.sleep(.15)
def windows(pid):
    out = []; F = C.WINFUNCTYPE(T.BOOL, T.HWND, T.LPARAM)
    def each(h, _):
        p = T.DWORD(); U.GetWindowThreadProcessId(h, C.byref(p))
        if p.value == pid and U.IsWindowVisible(h): r = T.RECT(); U.GetWindowRect(h, C.byref(r)); b = C.create_unicode_buffer(200); U.GetWindowTextW(h, b, 200); out.append((h, b.value, r.left, r.top, r.right - r.left, r.bottom - r.top))
        return True
    U.EnumWindows(F(each), 0); return out
def origin(p): h = until(lambda: windows(p.pid))[0][0] if not hasattr(p, "h") else p.h; p.h = h; q = T.POINT(0, 0); U.ClientToScreen(h, C.byref(q)); return q.x, q.y
def see():
    try: return [(int(a[1]), int(a[2]), int(a[3]), int(a[4]), a[5]) for a in (l.split(" ", 5) for l in open(TR, encoding="utf-8").read().splitlines()) if len(a) == 6]
    except OSError: return []
def names(): return [q[4] for q in see()]
def find(t): s = see(); return next((q for q in s if q[4] == t), None) or next((q for q in s if t in q[4]), None)
def wait(t, s=6): return until(lambda: find(t), s)
def click(p, t):
    q = wait(t)
    if not q: ok("găsesc „%s”" % t, False, names()); return
    x, y = origin(p); U.SetCursorPos(x + q[0] + q[2] // 2, y + q[1] + q[3] // 2); time.sleep(.08); U.mouse_event(2, 0, 0, 0, 0); time.sleep(.04); U.mouse_event(4, 0, 0, 0, 0); time.sleep(.3)
def get(p): return json.load(urllib.request.urlopen("http://127.0.0.1:%d%s" % (PORT, p), timeout=3))
def st(): return get("/api/state")
def reg(n):
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, KEY) as k: return winreg.QueryValueEx(k, n)[0]
    except OSError: return None
ENV = {**os.environ, "SCRIPTORA_DATA": D + "\\date", "PORT": str(PORT), "SCRIPTORA_SIZE": "960x640", "SCRIPTORA_TRACE": TR, "SCRIPTORA_BIBLE": D + "\\b.xml"}
def run(exe, *a, **env): os.path.exists(TR) and os.remove(TR); return subprocess.Popen([exe, *a], env={**ENV, **env}, stdout=open(D + "/log", "a"), stderr=subprocess.STDOUT)
def ps(s): return subprocess.run(["powershell", "-NoProfile", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8; " + s], capture_output=True, text=True, encoding="utf-8").stdout.strip()

demo_bible.build(D + "/b.xml", "Traducerea Unu"); print("==", ps("(Get-CimInstance Win32_OperatingSystem).Caption"), "· ecran", U.GetSystemMetrics(0), "x", U.GetSystemMetrics(1), "· Scriptora", VER)
ok("versiunea și numele scrise în .exe", ps("$v=(Get-Item '%s').VersionInfo; $v.ProductName+' '+$v.FileVersion" % PORTABLE) == "Scriptora " + VER, ps("(Get-Item '%s').VersionInfo | Out-String" % PORTABLE))
ok("nu cere nimic instalat dinainte (Visual C++ și altele)", not [d for d in (b"VCRUNTIME", b"MSVCP", b"libgcc", b"libwinpthread") if d.lower() in open(PORTABLE, "rb").read().lower()])

print("== fără instalare"); p = run(PORTABLE); ok("pornește", until(lambda: get("/api/info")["hasBible"], 15), lambda: (p.poll(), open(D + "/log").read()[-600:])); w = until(lambda: windows(p.pid)); ok("fereastra ei", w and "Scriptora" in w[0][1], w); ok("panoul este desenat", wait("CONTROL", 8) and until(lambda: light() > 2000), names()); time.sleep(.5); shot("panou")
origin(p); U.SetForegroundWindow(p.h); time.sleep(.3); key("Ctrl+k"); write("ps 23 1"); ok("sugestia apare în timp ce scrii", wait("Domnul este Păstorul"), names()); key("Enter"); ok("Enter găsește, fără să proiecteze", wait("Găsit: Psalmii 23:1") and not st()["visible"], names()); shot("cautare")
key("Ctrl+Enter"); ok("Ctrl+Enter proiectează", until(lambda: st()["visible"] and st()["label"] == "Psalmii 23:1"), st); ok("proiecția se deschide: pe un singur ecran, într-o fereastră mică", until(lambda: [z for z in windows(p.pid) if "Proiecție" in z[1]]), lambda: windows(p.pid)); time.sleep(1.2); a = shot("proiectie"); ok("cu versetul pe ea", sum(a.histogram()[170:]) > 1500, sum(a.histogram()[170:])); b = a.tobytes()
key("Down"); ok("săgeata trece la versetul următor", until(lambda: st()["label"] == "Psalmii 23:2"), st); time.sleep(.9); ok("și se vede", shot("urmatorul").tobytes() != b); z = next(z for z in windows(p.pid) if "Proiecție" in z[1]); U.SetForegroundWindow(z[0]); U.SetCursorPos(z[2] + z[4] // 2, z[3] + z[5] // 2)
for _ in range(2): U.mouse_event(2, 0, 0, 0, 0); U.mouse_event(4, 0, 0, 0, 0); time.sleep(.05)
W, H = U.GetSystemMetrics(0), U.GetSystemMetrics(1); ok("dublu clic: pe tot ecranul", until(lambda: any(q[0] == z[0] and q[2:] == (0, 0, W, H) for q in windows(p.pid))), lambda: windows(p.pid)); time.sleep(1); g = shot("tot-ecranul"); ok("cu versetul mare, peste bara de jos", sum(g.histogram()[170:]) > 3000 and g.crop((0, H - 30, W, H)).getextrema()[1] < 150, (sum(g.histogram()[170:]), g.crop((0, H - 30, W, H)).getextrema()))
live = [z for z in windows(p.pid) if z[0] != p.h]; [U.PostMessageW(z[0], 0x10, 0, 0) for z in live]; ok("închisă proiecția, panoul rămâne", until(lambda: len(windows(p.pid)) == 1), lambda: windows(p.pid)); U.SetForegroundWindow(p.h); time.sleep(.3)
key("Ctrl+k"); key("Ctrl+a"); write("păstorul"); ok("diacriticele scrise ajung întregi", wait("păstorul"), names()); key("Escape")
U.MoveWindow(p.h, 40, 30, 900, 640, True); time.sleep(.6); ok("la redimensionare panoul se așază din nou", find("CONTROL") and p.poll() is None and light() > 2000); shot("mic")
U.PostMessageW(p.h, 0x10, 0, 0); ok("închis din X", until(lambda: p.poll() == 0, 8), p.poll()); p = run(PORTABLE); ok("pornit din nou, cu Biblia la loc", until(lambda: get("/api/info")["hasBible"], 15) and wait("CONTROL", 8)); p.terminate(); p.wait()

print("== instalatorul"); p = run(SETUP); ok("fereastra de instalare", wait("Instalează", 10) and find("Scriptora " + VER), names()); time.sleep(.6); shot("instalare"); click(p, "Renunță"); ok("Renunță: nu s-a instalat nimic", until(lambda: p.poll() == 0) and not os.path.exists(EXE) and reg("DisplayVersion") is None, p.poll())
p = run(SETUP); click(p, "Instalează"); ok("instalat", wait("Scriptora este instalată", 15) and os.path.exists(EXE), names()); time.sleep(.5); shot("instalat"); ok("în „Aplicații instalate”", reg("DisplayName") == "Scriptora" and reg("DisplayVersion") == VER and reg("InstallLocation") == DIR, [reg(k) for k in ("DisplayName", "DisplayVersion", "InstallLocation")])
ok("scurtătura din meniul Start duce la program", ps("(New-Object -ComObject WScript.Shell).CreateShortcut('%s').TargetPath" % START).lower() == EXE.lower(), ps("(New-Object -ComObject WScript.Shell).CreateShortcut('%s').TargetPath" % START)); key("Escape"); ok("Esc închide", until(lambda: p.poll() == 0), p.poll())
p = run(EXE); ok("programul instalat pornește", until(lambda: get("/api/info")["hasBible"], 15) and wait("CONTROL", 8)); s = subprocess.run([SETUP, "--silent"], env=ENV, timeout=60); ok("actualizarea fără fereastră, peste programul deschis", s.returncode == 0 and until(lambda: p.poll() is not None, 8) and os.path.getsize(EXE) == os.path.getsize(SETUP), (s.returncode, p.poll())); p.poll() is None and p.terminate()
s = subprocess.run([EXE, "--uninstall", "--silent"], env=ENV, timeout=60); ok("dezinstalarea", s.returncode == 0 and until(lambda: not os.path.exists(EXE), 15) and reg("DisplayName") is None and not os.path.exists(START), (s.returncode, os.path.exists(EXE), reg("DisplayName"), os.path.exists(START))); ok("folderul dispare, datele rămân", until(lambda: not os.path.exists(DIR), 8) and os.path.isdir(D + "/date"), os.path.exists(DIR) and os.listdir(DIR))
log = open(D + "/log", errors="replace").read(); ok("fără erori în jurnal", "panicked" not in log and "Panică" not in log, log[-900:])
print("\n%d/%d" % (sum(RES), len(RES))); sys.exit(0 if all(RES) else 1)
