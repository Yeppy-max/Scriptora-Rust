"""Apăsări de taste și mouse adevărate (extensia XTEST), fără xdotool. Folosit de testele ferestrei native."""
import os, socket, struct, time
class X:
    def __init__(s, disp=None):
        n = (disp or os.environ['DISPLAY']).split(':')[1].split('.')[0]
        s.k = socket.socket(socket.AF_UNIX); s.k.connect('/tmp/.X11-unix/X' + n)
        an = av = b''
        try:
            d = open(os.environ.get('XAUTHORITY', os.path.expanduser('~/.Xauthority')), 'rb').read(); i = 0
            while i < len(d):
                i += 2; f = []
                for _ in range(4):
                    m = struct.unpack('>H', d[i:i+2])[0]; f.append(d[i+2:i+2+m]); i += 2 + m
                if f[1].decode() == n: an, av = f[2], f[3]
        except OSError: pass
        p = lambda b: b + b'\0' * (-len(b) % 4)
        s.k.sendall(struct.pack('<BxHHHHxx', 0x6c, 11, 0, len(an), len(av)) + p(an) + p(av))
        h = s.rd(8); assert h[0] == 1, h; r = s.rd(struct.unpack('<H', h[6:8])[0] * 4)
        vl, nf = struct.unpack('<H', r[16:18])[0], r[21]; s.k0, s.k1 = r[26], r[27]
        o = 32 + (vl + 3) // 4 * 4 + nf * 8; s.root = struct.unpack('<I', r[o:o+4])[0]
        s.op = s.ext(b'XTEST')
        s.k.sendall(struct.pack('<BxHBBxx', 101, 2, s.k0, s.k1 - s.k0 + 1)); h = s.rd(32); b = s.rd(struct.unpack('<I', h[4:8])[0] * 4)
        w = h[1]; s.map = {}
        for i in range(s.k1 - s.k0 + 1):
            for l in range(min(2, w)):
                y = struct.unpack('<I', b[(i*w+l)*4:(i*w+l)*4+4])[0]
                if y and y not in s.map: s.map[y] = (s.k0 + i, l)
    def rd(s, n):
        b = b''
        while len(b) < n: b += s.k.recv(n - len(b))
        return b
    def ext(s, n):
        s.k.sendall(struct.pack('<BxHHxx', 98, 2 + (len(n)+3)//4, len(n)) + n + b'\0' * (-len(n) % 4)); h = s.rd(32); assert h[8], n; return h[9]
    def atom(s, n):
        n = n.encode(); s.k.sendall(struct.pack('<BxHHxx', 16, 2 + (len(n)+3)//4, len(n)) + n + b'\0' * (-len(n) % 4)); return struct.unpack('<I', s.rd(32)[8:12])[0]
    def monitors(s, *m):
        """Împarte ecranul virtual în monitoare: (nume, principal, x, y, lățime, înălțime). O listă goală nu schimbă nimic."""
        op = s.ext(b'RANDR'); s.k.sendall(struct.pack('<BBHII', op, 0, 3, 1, 5)); s.rd(32)
        for n, p, x, y, w, h in m: s.k.sendall(struct.pack('<BBHIIBBHhhHHII', op, 43, 8, s.root, s.atom(n), p, 0, 0, x, y, w, h, 400, 300))
        s.sync()
    def unmonitor(s, n):
        op = s.ext(b'RANDR'); s.k.sendall(struct.pack('<BBHII', op, 44, 3, s.root, s.atom(n))); s.sync()
    def fake(s, t, d, x=0, y=0):
        s.k.sendall(struct.pack('<BBHBBxxIIxxxxxxxxhhxxxxxxxx', s.op, 2, 9, t, d, 0, s.root if t == 6 else 0, x, y))
    def move(s, x, y): s.fake(6, 0, int(x), int(y)); time.sleep(.02)
    def down(s, b=1): s.fake(4, b)
    def up(s, b=1): s.fake(5, b)
    def click(s, x, y, b=1, n=1):
        s.move(x, y)
        for _ in range(n): s.down(b); time.sleep(.015); s.up(b); time.sleep(.03)
    def drag(s, a, b, steps=12):
        s.move(*a); s.down(); time.sleep(.04)
        for i in range(1, steps + 1): s.move(a[0] + (b[0]-a[0]) * i / steps, a[1] + (b[1]-a[1]) * i / steps)
        time.sleep(.05); s.up(); time.sleep(.05)
    def wheel(s, x, y, n):
        s.move(x, y)
        for _ in range(abs(n)): b = 5 if n > 0 else 4; s.down(b); s.up(b); time.sleep(.02)
    NAMES = dict(Enter=0xff0d, Escape=0xff1b, Tab=0xff09, Backspace=0xff08, Delete=0xffff, Up=0xff52, Down=0xff54, Left=0xff51, Right=0xff53, Home=0xff50, End=0xff57, PageUp=0xff55, PageDown=0xff56, Ctrl=0xffe3, Shift=0xffe1, Alt=0xffe9, Space=0x20, **{f'F{i}': 0xffbd + i for i in range(1, 13)})
    def key(s, combo):
        *m, k = combo.split('+') if combo != '+' else ['+']
        sy = s.NAMES.get(k) or ord(k.lower() if m else k)
        c, l = s.map[sy]; m = [s.map[s.NAMES[x]][0] for x in m] + ([s.map[0xffe1][0]] if l and 'Shift' not in m else [])
        for x in m: s.fake(2, x)
        s.fake(2, c); time.sleep(.01); s.fake(3, c)
        for x in reversed(m): s.fake(3, x)
        time.sleep(.03)
    def type(s, t):
        for c in t: s.key({' ': 'Space', '\n': 'Enter'}.get(c, c))
    def sync(s): s.k.sendall(struct.pack('<BxH', 43, 1)); s.rd(32)
    def grab(s, x, y, w, h):
        """Pixelii ecranului (BGRX), fără alt program."""
        s.k.sendall(struct.pack('<BBHIhhHHI', 73, 2, 5, s.root, int(x), int(y), w, h, 0xffffffff)); r = s.rd(32)
        while r[0] != 1: r = s.rd(32)
        return s.rd(struct.unpack('<I', r[4:8])[0] * 4)
    def bright(s, x, y, w, h, lim=200):
        """Câți pixeli deschiși sunt într-o zonă."""
        b = s.grab(x, y, w, h); return sum(1 for i in range(0, len(b), 4) if b[i] > lim and b[i+1] > lim and b[i+2] > lim)
