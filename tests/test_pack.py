"""Fișierele făcute de pack.sh. Cititorul de squashfs de aici e scris separat, după specificație.
Rulare, după bash rust/pack.sh: xvfb-run -a python3 rust/tests/test_pack.py"""
import glob, json, os, re, shutil, struct, subprocess, sys, tempfile, time, urllib.request
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); D = tempfile.mkdtemp(); RES = []
def ok(n, v, info=""): RES.append(bool(v)); print(("  ok  " if v else "  NU  ") + n + ("" if v else "   → " + str(info)[:600]), flush=True)
VER = re.search(r'^version = "(.*)"', open(R + "/Cargo.toml").read(), re.M)[1]; AI = glob.glob(R + "/dist/Scriptora-%s-*.AppImage" % VER)[0]; EXE = R + "/dist/scriptora"
b = open(AI, "rb").read(); u = lambda f, o: struct.unpack_from("<" + f, b, o)
print("== AppImage"); ok("semnul de AppImage tip 2 și drept de executare", b[:4] == b"\x7fELF" and b[8:11] == b"AI\x02" and os.access(AI, os.X_OK))
off = u("Q", 0x28)[0] + u("H", 0x3a)[0] * u("H", 0x3c)[0]; run = lambda *a, **k: subprocess.run([AI, *a], capture_output=True, text=True, **k)
ok("spune corect unde începe conținutul", run("--appimage-offset").stdout.strip() == str(off) and b[off:off + 4] == b"hsqs", (off, run("--appimage-offset").stdout))
# superbloc → inode rădăcină → folder → fișiere
S = lambda f, o: u(f, off + o); magic, count, _, block, frags, comp, log, flags, ids, major, minor = S("5I6H", 0); root, used, idt, xat, it, dt, ft, et = S("8Q", 32)
ok("superblocul e coerent", (major, minor, block, 1 << log, frags, ids) == (4, 0, 131072, 131072, 0, 1) and used <= len(b) - off and (len(b) - off) % 4096 == 0 and 96 < it < dt < ft < idt < used)
def meta(at, start, n):   # citește n octeți din blocurile de metadate necomprimate
    o = b""; blk, skip = at + (start >> 16), start & 0xffff
    while len(o) < skip + n: h = S("H", blk)[0]; assert h & 0x8000; o += b[off + blk + 2:off + blk + 2 + (h & 0x7fff)]; blk += 2 + (h & 0x7fff)
    return o[skip:skip + n]
ty, mode, _, _, _, ino, dblk, links, size, doff, parent = struct.unpack("<4H4I2HI", meta(it, root, 32)); listing = meta(dt, dblk << 16 | doff, size - 3)
n, start, base = struct.unpack_from("<3I", listing); p = 12; got = {}
for _ in range(n + 1):
    io, delta, t, ln = struct.unpack_from("<HhHH", listing, p); name = listing[p + 8:p + 9 + ln].decode(); p += 9 + ln
    ft_, md, _, _, _, num, at, fr, _, fs = struct.unpack("<4H6I", meta(it, start << 16 | io, 32)); bl = struct.unpack("<%dI" % -(-fs // block), meta(it, (start << 16 | io) + 32, 4 * -(-fs // block)))
    assert t == 2 and ft_ == 2 and num == base + delta and all(x >> 24 == 1 for x in bl); got[name] = (md, b[off + at:off + at + sum(x & 0xffffff for x in bl)]); assert len(got[name][1]) == fs
ok("folderul rădăcină, sortat, cu patru fișiere", ty == 1 and count == 5 and list(got) == sorted(got) == [".DirIcon", "AppRun", "scriptora.desktop", "scriptora.png"], list(got))
icon = open(R + "/assets/scriptora.png", "rb").read(); ok("pictograma și intrarea de meniu", got["scriptora.png"][1] == got[".DirIcon"][1] == icon and b"X-AppImage-Version=" + VER.encode() in got["scriptora.desktop"][1] and got["AppRun"][0] == 0o755)
v = shutil.which("desktop-file-validate"); open(D + "/scriptora.desktop", "wb").write(got["scriptora.desktop"][1]); v and ok(".desktop valid", subprocess.run([v, D + "/scriptora.desktop"]).returncode == 0)
r = run("--appimage-extract", cwd=D); e = D + "/squashfs-root"; ok("--appimage-extract", r.returncode == 0 and subprocess.run([e + "/AppRun", "--version"], capture_output=True, text=True).stdout.strip() == "scriptora " + VER and open(e + "/scriptora.png", "rb").read() == icon, r.stdout)
sh = D + "/AppRun"; open(sh, "wb").write(got["AppRun"][1]); os.chmod(sh, 0o755); ok("AppRun-ul din pachet pornește AppImage-ul", subprocess.run([sh, "--version"], env={**os.environ, "APPIMAGE": AI}, capture_output=True, text=True).stdout.strip() == "scriptora " + VER)

print("== pornire adevărată, fără FUSE"); env = {**os.environ, "HOME": D, "PORT": "8751", "SCRIPTORA_DATA": D + "/date"}; q = subprocess.Popen([AI], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); i = None
for _ in range(60):
    try: i = json.load(urllib.request.urlopen("http://127.0.0.1:8751/api/info", timeout=1)); break
    except OSError: time.sleep(.1)
ok("AppImage-ul pornește", i and i["version"] == VER and q.poll() is None, i); q.terminate(); ok("și se închide curat", q.wait(5) == 0)
r = run("--install", env={**env, "XDG_DATA_HOME": ""}); ok("se poate instala din el", r.returncode == 0 and os.access(D + "/.local/bin/scriptora", os.X_OK), r.stdout + r.stderr)

print("== distribuții mai vechi")   # o versiune de glibc inexistentă ține locul uneia prea noi
def fake(src, dst):
    x = bytearray(open(src, "rb").read()); h = lambda s: __import__("functools").reduce(lambda a, c: ((a := (a << 4) + c) ^ ((a & 0xf0000000) >> 24)) & 0x0fffffff, s, 0); a, z = b"GLIBC_2.39\0", b"GLIBC_9.99\0"
    k = x.count(struct.pack("<I", h(a[:-1]))); x = x.replace(a, z).replace(struct.pack("<I", h(a[:-1])), struct.pack("<I", h(z[:-1]))); open(dst, "wb").write(x); os.chmod(dst, 0o755); return k
if b"GLIBC_2.39" in b:
    raw = R + "/target/release/scriptora"; k = fake(raw, D + "/fara"), fake(EXE, D + "/cu"); f = lambda n: subprocess.run([D + "/" + n, "--version"], capture_output=True, text=True); a, c = f("fara"), f("cu")
    ok("fără corecție, programul ar cere un glibc prea nou", a.returncode != 0 and "GLIBC_9.99" in a.stderr, (k, a)); ok("cu corecția din pack, pornește", c.returncode == 0 and VER in c.stdout, (k, c))
shutil.rmtree(D, True); print("\n%d/%d" % (sum(RES), len(RES))); sys.exit(0 if all(RES) else 1)
