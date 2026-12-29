/* Manager de ferestre minim, doar pentru teste: ramă cu titlu, tot ecranul (EWMH), focus, închidere politicoasă. Cu argumentul 2, ecranul se împarte în două monitoare.
   gcc -O1 -o miniwm miniwm.c -lX11
   Comenzi pe intrare: "close" (ca butonul X), "size W H", "move X Y" pentru fereastra activă; "other" schimbă focusul; "list" scrie ferestrele. */
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/Xatom.h>
#include <poll.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define TITLE 26
#define EDGE 3
static Display *d; static Window root; static int SW, SH, two;
static struct { Window c, f; int x, y, w, h, full; char name[128]; } W[16]; static int n, active = -1;
static Atom A(const char *s) { return XInternAtom(d, s, False); }
static int bad(Display *x, XErrorEvent *e) { (void)x; (void)e; return 0; }
static int find(Window w) { for (int i = 0; i < n; i++) if (W[i].c == w || W[i].f == w) return i; return -1; }
static void tell(int i) { /* poziția adevărată, cum cere ICCCM */
    XConfigureEvent e = {0}; int full = W[i].full;
    e.type = ConfigureNotify; e.event = e.window = W[i].c; e.x = W[i].x + (full ? 0 : EDGE); e.y = W[i].y + (full ? 0 : TITLE); e.width = W[i].w; e.height = W[i].h;
    XSendEvent(d, W[i].c, False, StructureNotifyMask, (XEvent *)&e);
}
static void put(int i) {
    if (W[i].full) {
        int half = two ? SW / 2 : SW, mx = two && W[i].x + W[i].w / 2 >= half ? half : 0; /* ecranul pe care e fereastra */
        XMoveResizeWindow(d, W[i].f, mx, 0, half, SH); XMoveResizeWindow(d, W[i].c, 0, 0, half, SH);
        XEvent e; (void)e; int sx = W[i].x, sy = W[i].y, sw = W[i].w, sh = W[i].h; W[i].x = mx; W[i].y = 0; W[i].w = half; W[i].h = SH; tell(i); W[i].x = sx; W[i].y = sy; W[i].w = sw; W[i].h = sh;
    } else {
        XMoveResizeWindow(d, W[i].f, W[i].x, W[i].y, W[i].w + 2 * EDGE, W[i].h + TITLE + EDGE); XMoveResizeWindow(d, W[i].c, EDGE, TITLE, W[i].w, W[i].h); tell(i);
    }
    Atom st = A("_NET_WM_STATE"), fs = A("_NET_WM_STATE_FULLSCREEN"); XChangeProperty(d, W[i].c, st, XA_ATOM, 32, PropModeReplace, (unsigned char *)&fs, W[i].full ? 1 : 0);
}
static void focus(int i) { active = i; XRaiseWindow(d, W[i].f); XSetInputFocus(d, W[i].c, RevertToPointerRoot, CurrentTime); Atom a = A("_NET_ACTIVE_WINDOW"); XChangeProperty(d, root, a, XA_WINDOW, 32, PropModeReplace, (unsigned char *)&W[i].c, 1); }
static void manage(Window c) {
    if (find(c) >= 0 || n == 16) { XMapWindow(d, c); return; }
    XWindowAttributes at; if (!XGetWindowAttributes(d, c, &at) || at.override_redirect) { XMapWindow(d, c); return; }
    int i = n++; memset(&W[i], 0, sizeof W[i]); W[i].c = c; W[i].w = at.width; W[i].h = at.height; W[i].x = at.x; W[i].y = at.y;
    char *s = 0; if (XFetchName(d, c, &s) && s) { strncpy(W[i].name, s, 127); XFree(s); }
    XSizeHints h; long sup; if (!(XGetWMNormalHints(d, c, &h, &sup) && (h.flags & (USPosition | PPosition)))) { W[i].x = 40; W[i].y = 30; }
    Atom ty; int fm; unsigned long k, left; unsigned char *p = 0;
    if (!XGetWindowProperty(d, c, A("_NET_WM_STATE"), 0, 32, False, XA_ATOM, &ty, &fm, &k, &left, &p) && p) { for (unsigned long j = 0; j < k; j++) { if (((Atom *)p)[j] == A("_NET_WM_STATE_FULLSCREEN")) W[i].full = 1; } XFree(p); }
    XSetWindowAttributes a; a.background_pixel = 0x3a3f4b; a.event_mask = SubstructureRedirectMask | SubstructureNotifyMask | ButtonPressMask;
    W[i].f = XCreateWindow(d, root, W[i].x, W[i].y, W[i].w + 2 * EDGE, W[i].h + TITLE + EDGE, 0, CopyFromParent, InputOutput, CopyFromParent, CWBackPixel | CWEventMask, &a);
    XSelectInput(d, c, PropertyChangeMask); XAddToSaveSet(d, c); XReparentWindow(d, c, W[i].f, EDGE, TITLE); put(i); XMapWindow(d, W[i].f); XMapWindow(d, c); focus(i);
}
static void drop(int i) { XDestroyWindow(d, W[i].f); memmove(&W[i], &W[i + 1], (n - i - 1) * sizeof W[0]); n--; active = -1; if (n) focus(n - 1); }
int main(int argc, char **argv) {
    two = argc > 1 && !strcmp(argv[1], "2"); d = XOpenDisplay(0); if (!d) return 1;
    XSetErrorHandler(bad); root = DefaultRootWindow(d); SW = DisplayWidth(d, DefaultScreen(d)); SH = DisplayHeight(d, DefaultScreen(d));
    XSelectInput(d, root, SubstructureRedirectMask | SubstructureNotifyMask); XSync(d, False); puts("gata"); fflush(stdout);
    struct pollfd p[2] = {{ConnectionNumber(d), POLLIN, 0}, {0, POLLIN, 0}};
    for (;;) {
        while (XPending(d)) {
            XEvent e; XNextEvent(d, &e); int i;
            if (e.type == MapRequest) manage(e.xmaprequest.window);
            else if (e.type == ConfigureRequest) {
                XConfigureRequestEvent *r = &e.xconfigurerequest; i = find(r->window);
                if (i < 0) { XWindowChanges c = {r->x, r->y, r->width, r->height, 0, r->above, r->detail}; XConfigureWindow(d, r->window, r->value_mask, &c); }
                else { if (r->value_mask & CWX) W[i].x = r->x; if (r->value_mask & CWY) W[i].y = r->y; if (r->value_mask & CWWidth) W[i].w = r->width; if (r->value_mask & CWHeight) W[i].h = r->height; if (r->value_mask & CWStackMode) focus(i); put(i); }
            } else if (e.type == DestroyNotify && (i = find(e.xdestroywindow.window)) >= 0 && W[i].c == e.xdestroywindow.window) drop(i);
            else if (e.type == ClientMessage && (i = find(e.xclient.window)) >= 0) {
                if (e.xclient.message_type == A("_NET_WM_STATE") && ((Atom)e.xclient.data.l[1] == A("_NET_WM_STATE_FULLSCREEN"))) { long o = e.xclient.data.l[0]; W[i].full = o == 2 ? !W[i].full : o; put(i); }
                if (e.xclient.message_type == A("_NET_ACTIVE_WINDOW")) focus(i);
            } else if (e.type == ButtonPress && (i = find(e.xbutton.window)) >= 0) focus(i);
        }
        poll(p, 2, 1000);
        if (p[1].revents & POLLHUP && !(p[1].revents & POLLIN)) return 0;
        if (p[1].revents & POLLIN) {
            char s[200]; int a, b; ssize_t k = 0; char c; extern long read(int, void *, unsigned long); while (k < 199 && read(0, &c, 1) == 1 && c != '\n') s[k++] = c; s[k] = 0; if (!k) return 0;
            if (!strcmp(s, "list")) { for (int i = 0; i < n; i++) { Window ch; int x, y; unsigned w, h, bw, dp; Window r; XGetGeometry(d, W[i].c, &r, &x, &y, &w, &h, &bw, &dp); XTranslateCoordinates(d, W[i].c, root, 0, 0, &x, &y, &ch); printf("%d %d %u %u %d %d %s\n", x, y, w, h, W[i].full, i == active, W[i].name); } puts("."); fflush(stdout); }
            else if (!strcmp(s, "other") && n > 1) focus(active ? 0 : 1);
            else if (active >= 0 && !strcmp(s, "close")) { XEvent e = {0}; e.xclient.type = ClientMessage; e.xclient.window = W[active].c; e.xclient.message_type = A("WM_PROTOCOLS"); e.xclient.format = 32; e.xclient.data.l[0] = A("WM_DELETE_WINDOW"); XSendEvent(d, W[active].c, False, 0, &e); }
            else if (active >= 0 && sscanf(s, "size %d %d", &a, &b) == 2) { W[active].w = a; W[active].h = b; put(active); }
            else if (active >= 0 && sscanf(s, "move %d %d", &a, &b) == 2) { W[active].x = a; W[active].y = b; put(active); }
            XFlush(d);
        }
    }
}
