package ro.scriptora.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.graphics.Point;
import android.hardware.display.DisplayManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.DisplayMetrics;
import android.view.Display;
import android.view.HapticFeedbackConstants;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.Toast;
import java.io.File;
import java.io.FileInputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;

/**
 * Coaja de Android a aplicației: dă suprafețele pe care desenează Rust, îi trimite atingerile și textul
 * și face ce poate cere doar un program Android. Tot restul (interfața, Biblia, cântările, proiecția) este în Rust.
 */
public final class MainActivity extends Activity implements SurfaceHolder.Callback, DisplayManager.DisplayListener {
    private static final int ALEGE = 1, FOLDER = 2, SALVEAZA = 3;
    private static final Handler UI = new Handler(Looper.getMainLooper());
    private static MainActivity acum;
    private static boolean vrea;          // Rust cere proiecția deschisă
    private static boolean treaz;         // se proiectează: ecranul rămâne aprins, volumul schimbă versetul

    private SurfaceView ecran;
    private Camp camp;
    private DisplayManager ecrane;
    private Proiector proiector;
    private int deget = -1;               // doar primul deget contează
    private String ext = "";
    private File deSalvat;

    // ------------------------------------------------------------ viața activității
    @Override
    protected void onCreate(Bundle stare) {
        super.onCreate(stare);
        acum = this;
        ecran = new SurfaceView(this);
        ecran.getHolder().addCallback(this);
        ecran.setOnTouchListener((v, e) -> atinge(e));
        camp = new Camp(this);
        FrameLayout tot = new FrameLayout(this);
        tot.setFocusableInTouchMode(true);   // aici stă focusul când nu se scrie
        tot.addView(camp, new FrameLayout.LayoutParams(1, 1));
        tot.addView(ecran, new FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));
        setContentView(tot);
        tot.requestFocus();
        ecrane = (DisplayManager) getSystemService(Context.DISPLAY_SERVICE);
        ecrane.registerDisplayListener(this, UI);

        DisplayMetrics m = new DisplayMetrics();
        Display d = getWindowManager().getDefaultDisplay();
        d.getRealMetrics(m);
        Motor.porneste(Motor.oct(getFilesDir().getPath()), m.density, m.widthPixels, m.heightPixels, d.getRefreshRate());
        ecraneNoi();
        aprins();
        if (stare == null) primeste(getIntent());
    }
    @Override
    protected void onNewIntent(Intent i) {
        super.onNewIntent(i);
        primeste(i);
    }
    @Override
    protected void onResume() {
        super.onResume();
        ecraneNoi(); // ecranul fără fir se alege de obicei în setările telefonului, cu Scriptora în fundal
    }
    @Override
    protected void onPause() {
        Motor.salveaza();
        super.onPause();
    }
    @Override
    protected void onDestroy() {
        ecrane.unregisterDisplayListener(this);
        inchideProiector();
        if (acum == this) acum = null;
        super.onDestroy();
    }
    @Override
    public void onBackPressed() { Motor.tasta("Back", ""); }

    // ------------------------------------------------------------ ecranul telefonului
    @Override public void surfaceCreated(SurfaceHolder h) {}
    @Override public void surfaceChanged(SurfaceHolder h, int format, int w, int hh) { Motor.suprafata(0, h.getSurface(), w, hh); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { Motor.suprafata(0, null, 0, 0); }

    private boolean atinge(MotionEvent e) {
        int i = e.getActionIndex(), id = e.getPointerId(i);
        switch (e.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                deget = id;
                ecran.requestUnbufferedDispatch(e);
                Motor.deget(0, e.getX(i), e.getY(i));
                break;
            case MotionEvent.ACTION_MOVE:
                int k = e.findPointerIndex(deget);
                if (k >= 0) Motor.deget(1, e.getX(k), e.getY(k));
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                if (id == deget) {
                    deget = -1;
                    Motor.deget(2, e.getX(i), e.getY(i));
                }
                break;
            case MotionEvent.ACTION_CANCEL:
                deget = -1;
                Motor.deget(3, 0, 0);
                break;
            default:
        }
        return true;
    }
    /** Butoanele de volum, telecomenzile de prezentare și tastaturile adevărate. */
    @Override
    public boolean onKeyDown(int c, KeyEvent e) {
        String n = numeTasta(c);
        if (n != null && n.startsWith("Volume") && !treaz) n = null; // când nu se proiectează, volumul e volum
        int ch = e.getUnicodeChar();
        if (n == null && ch < 32) return super.onKeyDown(c, e);
        String t = ch >= 32 ? new String(Character.toChars(ch & 0x7fffffff)) : "";
        if (n == null) n = t.toUpperCase();
        Motor.tasta(Motor.oct(n), Motor.oct(t), e.isCtrlPressed(), e.isShiftPressed());
        return true;
    }
    @Override
    public boolean onKeyUp(int c, KeyEvent e) {
        if (treaz && (c == KeyEvent.KEYCODE_VOLUME_UP || c == KeyEvent.KEYCODE_VOLUME_DOWN)) return true; // fără sunetul de volum
        return super.onKeyUp(c, e);
    }
    private static String numeTasta(int c) {
        switch (c) {
            case KeyEvent.KEYCODE_VOLUME_UP: return "VolumeUp";
            case KeyEvent.KEYCODE_VOLUME_DOWN: return "VolumeDown";
            case KeyEvent.KEYCODE_DPAD_UP: return "ArrowUp";
            case KeyEvent.KEYCODE_DPAD_DOWN: return "ArrowDown";
            case KeyEvent.KEYCODE_DPAD_LEFT: return "ArrowLeft";
            case KeyEvent.KEYCODE_DPAD_RIGHT: return "ArrowRight";
            case KeyEvent.KEYCODE_PAGE_UP: case KeyEvent.KEYCODE_MEDIA_PREVIOUS: return "MediaTrackPrevious";
            case KeyEvent.KEYCODE_PAGE_DOWN: case KeyEvent.KEYCODE_MEDIA_NEXT: return "MediaTrackNext";
            case KeyEvent.KEYCODE_ENTER: case KeyEvent.KEYCODE_NUMPAD_ENTER: return "Enter";
            case KeyEvent.KEYCODE_ESCAPE: return "Escape";
            case KeyEvent.KEYCODE_SPACE: return "Space";
            default: return null;
        }
    }

    // ------------------------------------------------------------ proiectorul
    @Override public void onDisplayAdded(int id) { ecraneNoi(); }
    @Override public void onDisplayRemoved(int id) { ecraneNoi(); }
    @Override public void onDisplayChanged(int id) { if (id != Display.DEFAULT_DISPLAY) ecraneNoi(); }

    /** Primul ecran potrivit pentru prezentări: cablu USB-C – HDMI, stație de andocare, Miracast. */
    private Display altul() {
        Display[] l = ecrane.getDisplays(DisplayManager.DISPLAY_CATEGORY_PRESENTATION);
        return l.length > 0 ? l[0] : null;
    }
    private void ecraneNoi() {
        Display d = altul();
        if (d == null) {
            inchideProiector();
            Motor.ecran(0, 0, 0);
            return;
        }
        Point p = new Point();
        d.getRealSize(p);
        Motor.ecran(p.x, p.y, d.getRefreshRate());
        if (vrea) deschideProiector();
    }
    private void deschideProiector() {
        Display d = altul();
        if (d == null || (proiector != null && proiector.isShowing() && proiector.getDisplay().getDisplayId() == d.getDisplayId())) return;
        inchideProiector();
        try {
            proiector = new Proiector(this, d);
            // Android închide singur fereastra când ecranul își schimbă rezoluția; se face alta
            proiector.setOnDismissListener(x -> UI.postDelayed(() -> { if (acum == this) ecraneNoi(); }, 300));
            proiector.show();
        } catch (WindowManager.InvalidDisplayException e) {
            proiector = null; // ecranul a dispărut chiar acum; onDisplayRemoved urmează
        }
    }
    private void inchideProiector() {
        if (proiector != null) {
            proiector.setOnDismissListener(null);
            proiector.dismiss();
        }
        proiector = null;
    }
    /** Lista de ecrane fără fir a telefonului; fiecare producător o ține în alt loc. */
    private void faraFir() {
        List<Intent> l = new ArrayList<>();
        if ("samsung".equalsIgnoreCase(Build.MANUFACTURER)) {
            l.add(new Intent().setClassName("com.samsung.android.smartmirroring", "com.samsung.android.smartmirroring.CastingActivity"));
            l.add(new Intent("com.samsung.wfd.LAUNCH_WFD_PICKER_DLG"));
        }
        l.add(new Intent("android.settings.CAST_SETTINGS"));
        l.add(new Intent("android.settings.WIFI_DISPLAY_SETTINGS"));
        l.add(new Intent("android.settings.SETTINGS"));
        for (Intent i : l) {
            try {
                startActivity(i);
                return;
            } catch (RuntimeException e) { /* telefonul acesta nu are pagina; se încearcă următoarea */ }
        }
    }

    // ------------------------------------------------------------ comenzile din Rust
    static void comanda(String s) {
        UI.post(() -> {
            MainActivity a = acum;
            if (s.startsWith("proiectie ")) vrea = s.endsWith("1");
            if (s.startsWith("treaz ")) treaz = s.endsWith("1");
            if (a != null) a.fa(s);
        });
    }
    private void fa(String s) {
        int n = s.indexOf('\n');
        String[] a = (n < 0 ? s : s.substring(0, n)).split(" ", 2);
        String arg = a.length > 1 ? a[1] : "", rest = n < 0 ? "" : s.substring(n + 1);
        switch (a[0]) {
            case "proiectie": if (vrea) deschideProiector(); else inchideProiector(); break;
            case "treaz": aprins(); break;
            case "tastatura":
                if (arg.equals("0")) { camp.inchide(); break; }
                String[] t = arg.split(" ");
                camp.pune(rest, Integer.parseInt(t[2]), Integer.parseInt(t[3]), t[1].equals("1"), t[0].equals("2"));
                break;
            case "alege": alege(arg, rest); break;
            case "salveaza": pastreaza(new File(arg)); break;
            case "copiaza": clip().setPrimaryClip(ClipData.newPlainText("Scriptora", rest)); break;
            case "lipeste":
                ClipData c = clip().getPrimaryClip();
                if (c != null && c.getItemCount() > 0) Motor.lipit(Motor.oct(String.valueOf(c.getItemAt(0).coerceToText(this))));
                break;
            case "fara-fir": faraFir(); break;
            case "oglinda": oglinda(arg.equals("1")); break;
            case "vibreaza": ecran.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS); break;
            case "acasa": moveTaskToBack(true); break;
            case "eroare": new AlertDialog.Builder(this).setTitle("Scriptora nu a pornit").setMessage(rest).setPositiveButton("Închide", null).show(); break;
            default:
        }
    }
    private ClipboardManager clip() { return (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE); }

    private void aprins() {
        if (treaz) getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        else getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
    }
    /** Versetul pe tot telefonul, culcat, fără barele sistemului: pentru televizoarele care doar îl copiază. */
    private void oglinda(boolean da) {
        setRequestedOrientation(da ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE : ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED);
        getWindow().getDecorView().setSystemUiVisibility(da ? View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION : 0);
    }

    // ------------------------------------------------------------ fișiere
    private void alege(String ce, String extensii) {
        ext = extensii;
        Intent i;
        if (ce.equals("folder")) {
            i = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
        } else {
            // tipurile sunt trecute greșit de multe aplicații (.xml, .pptx), deci se arată tot, iar Rust verifică
            i = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType(extensii.startsWith("png") ? "image/*" : "*/*").putExtra(Intent.EXTRA_ALLOW_MULTIPLE, ce.equals("fisiere"));
        }
        porneste(i, ce.equals("folder") ? FOLDER : ALEGE);
    }
    private void pastreaza(File f) {
        deSalvat = f;
        porneste(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("application/json").putExtra(Intent.EXTRA_TITLE, f.getName()), SALVEAZA);
    }
    private void porneste(Intent i, int cod) {
        try {
            startActivityForResult(i, cod);
        } catch (RuntimeException e) {
            Motor.fisiere(new byte[0]);
            spune("Telefonul nu are un program pentru alegerea fișierelor.");
        }
    }
    @Override
    protected void onActivityResult(int cod, int r, Intent d) {
        super.onActivityResult(cod, r, d);
        Uri u = r == RESULT_OK && d != null ? d.getData() : null;
        if (cod == SALVEAZA) {
            if (u != null && deSalvat != null) scrie(deSalvat, u);
            return;
        }
        List<Uri> l = new ArrayList<>();
        if (r == RESULT_OK && d != null) adrese(d, l);
        if (l.isEmpty()) {
            Motor.fisiere(new byte[0]); // omul a renunțat
            return;
        }
        copiaza(l, cod == FOLDER);
    }
    private static void adrese(Intent d, List<Uri> l) {
        ClipData c = d.getClipData();
        if (c != null) for (int i = 0; i < c.getItemCount(); i++) if (c.getItemAt(i).getUri() != null) l.add(c.getItemAt(i).getUri());
        if (l.isEmpty() && d.getData() != null) l.add(d.getData());
    }
    /** Copierea unui folder mare durează, deci nu ține pe loc interfața. */
    private void copiaza(List<Uri> l, boolean folder) {
        String e = ext;
        new Thread(() -> {
            String cai = "";
            try {
                Fisiere f = new Fisiere(getApplicationContext());
                cai = folder ? f.iaFolder(l.get(0), e) : f.iaFisiere(l);
            } catch (Exception x) {
                UI.post(() -> spune("Fișierele nu au putut fi citite: " + x.getMessage()));
            }
            Motor.fisiere(Motor.oct(cai));
        }).start();
    }
    private void scrie(File f, Uri u) {
        new Thread(() -> {
            String m = "Salvat";
            try (InputStream i = new FileInputStream(f); OutputStream e = getContentResolver().openOutputStream(u)) {
                Fisiere.varsa(i, e);
            } catch (Exception x) {
                m = "Nu am putut salva: " + x.getMessage();
            }
            String mesaj = m;
            UI.post(() -> spune(mesaj));
        }).start();
    }
    /** „Deschide cu Scriptora” sau „Trimite către Scriptora”. */
    private void primeste(Intent i) {
        if (i == null || i.getAction() == null || i.getAction().equals(Intent.ACTION_MAIN)) return;
        List<Uri> l = new ArrayList<>();
        adrese(i, l);
        if (l.isEmpty() && i.getParcelableExtra(Intent.EXTRA_STREAM) instanceof Uri) l.add((Uri) i.getParcelableExtra(Intent.EXTRA_STREAM));
        if (!l.isEmpty()) copiaza(l, false);
    }
    private void spune(String s) { Toast.makeText(this, s, Toast.LENGTH_LONG).show(); }
}
