package ro.scriptora.app;

import android.app.*; import android.content.*; import android.hardware.display.*; import android.net.Uri; import android.os.*; import android.view.*; import android.view.inputmethod.*; import android.widget.*;
import java.io.*; import java.util.*; import java.util.concurrent.*;

/** Ține locul sistemului Android: citește comenzi de la test_android.py și le dă aplicației pe firul principal. */
public final class Proba {
    static MainActivity a; static SurfaceView v; static Camp c;
    static void porneste(Intent i, boolean refacuta) {
        a = new MainActivity(); if (i != null) a.intent = i; a.onCreate(refacuta ? new Bundle() : null); a.onResume();
        c = (Camp) ((FrameLayout) a.tot).copii.get(0); v = (SurfaceView) ((FrameLayout) a.tot).copii.get(1); v.h.apare(DisplayManager.TELEFON.w, DisplayManager.TELEFON.h);
    }
    /** 0 = apasă, 1 = mișcă, 2 = ridică, 3 = gest luat de sistem. */
    static void deget(int ce, float x, float y) { v.t.onTouch(v, new MotionEvent(new int[]{0, 2, 1, 3}[ce], 0, new int[]{0}, x, y)); }
    static Intent adrese(String act, String[] p, int de) { Intent i = new Intent(act); if (p.length - de == 1) i.d = Uri.de(p[de]); else { i.c = new ClipData(); for (int k = de; k < p.length; k++) i.c.l.add(new ClipData.Item(Uri.de(p[k]))); } return i; }
    static String fa(String[] p) throws Exception {
        switch (p[0]) {
            case "porneste": DisplayManager.TELEFON = new Display(0, n(p[1]), n(p[2]), Float.parseFloat(p[3])); porneste(p.length > 4 ? adrese(Intent.ACTION_VIEW, p, 4) : null, false); return "";
            case "reface": v.h.dispare(); a.onPause(); a.onDestroy(); porneste(null, true); return "";
            case "fundal": a.onPause(); v.h.dispare(); return "";
            case "fata": a.onResume(); v.h.apare(DisplayManager.TELEFON.w, DisplayManager.TELEFON.h); return "";
            case "marime": DisplayManager.TELEFON.w = n(p[1]); v.h.schimba(n(p[1]), n(p[2])); return "";
            case "deget": deget(n(p[1]), Float.parseFloat(p[2]), Float.parseFloat(p[3])); return "";
            case "doua": v.t.onTouch(v, new MotionEvent(n(p[1]), n(p[2]), new int[]{0, 1}, Float.parseFloat(p[3]), Float.parseFloat(p[4]), Float.parseFloat(p[5]), Float.parseFloat(p[6]))); return "";
            case "ecran": DisplayManager.adauga(new Display(7, n(p[1]), n(p[2]), 1)); return "";
            case "altfel": DisplayManager.altaMarime(n(p[1]), n(p[2])); return "";
            case "scos": DisplayManager.scoate(); return "";
            case "scrie": if (!InputMethodManager.deschisa || View.focus != c) return "fără tastatură"; c.scrie(p[1].replace("\\n", "\n")); return "";
            case "sterge": c.sterge(); return "";
            case "gata": return "" + c.gata();
            case "camp": return c.getText() + "|" + c.getSelectionStart() + "|" + c.getSelectionEnd() + "|" + (InputMethodManager.deschisa ? 1 : 0) + "|" + ((c.tip & 0x20000) != 0 ? 1 : 0) + "|" + InputMethodManager.porniri;
            case "ascunde": InputMethodManager.deschisa = false; return "";
            case "tasta": return "" + a.onKeyDown(n(p[1]), new KeyEvent(p.length > 2 ? n(p[2]) : 0, p.length > 3));
            case "inapoi": a.onBackPressed(); return "";
            case "rezultat": a.onActivityResult(Activity.cod, p.length > 1 ? Activity.RESULT_OK : 0, p.length > 1 ? adrese("", p, 1) : null); return "";
            case "intent": a.onNewIntent(adrese(p[1], p, 2)); return "";
            case "lipit": Context.CM.c = ClipData.newPlainText("", p[1]); return "";
            case "copiat": return Context.CM.c == null ? "" : Context.CM.c.getItemAt(0).coerceToText(a).toString().replace("\n", "\\n");
            case "stare": return "treaz=" + (a.getWindow().steaguri >> 7 & 1) + " orientare=" + Activity.orientare + " bare=" + (a.getWindow().getDecorView().bare != 0 ? 0 : 1) + " fundal=" + Activity.fundal + " vibrat=" + v.vibrat + " proiectii=" + Presentation.facute + " tarzii=" + Surface.tarzii() + " tinute=" + Surface.tinute() + " intent=" + (Activity.pornite.isEmpty() ? "" : Activity.pornite.get(Activity.pornite.size() - 1)) + " toast=" + Toast.ultim + " dialog=" + AlertDialog.mesaj;
            case "poza": {
                SurfaceView w = p[1].equals("0") ? v : Presentation.acum == null ? null : Presentation.acum.ecran(); int[] f = w == null || w.h.s == null ? null : w.h.s.cadru(); if (f == null) return "0 0 0";
                try (FileOutputStream o = new FileOutputStream(p[2])) { java.nio.ByteBuffer b = java.nio.ByteBuffer.allocate((f.length - 2) * 4).order(java.nio.ByteOrder.LITTLE_ENDIAN); b.asIntBuffer().put(f, 2, f.length - 2); o.write(b.array()); }
                return f[0] + " " + f[1] + " " + w.h.s.cadre();
            }
            default: return "comandă necunoscută";
        }
    }
    static int n(String s) { return Integer.parseInt(s); }
    public static void main(String[] x) throws Exception {
        Context.dosar = new File(x[0]); BufferedReader r = new BufferedReader(new InputStreamReader(System.in, "UTF-8")); PrintStream o = new PrintStream(System.out, true, "UTF-8");
        for (String s; (s = r.readLine()) != null; ) {
            String[] p = s.split("\t", -1); Future<String> f = Handler.MAIN.submit(() -> fa(p)); String q;
            try { q = "= " + f.get(20, TimeUnit.SECONDS).replace("\n", "\\n"); } catch (Throwable t) { Throwable k = t.getCause() == null ? t : t.getCause(); k.printStackTrace(); q = "! " + k; }
            if (Handler.rau != null) { q = "! " + Handler.rau; Handler.rau = null; }
            o.println(q);
        }
        System.exit(0);
    }
}
