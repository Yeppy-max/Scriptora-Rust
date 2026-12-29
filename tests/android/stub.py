"""Un Android de mucava: exact clasele și funcțiile folosite de android/src, cu semnăturile celor adevărate și cu purtarea lor esențială.
Nu ține loc de telefon; arată că partea de Java și cea de Rust se înțeleg între ele. scrie(folder) pune fișierele .java."""
import os
IMP = "import java.io.*; import java.util.*; import android.app.*; import android.content.*; import android.content.pm.*; import android.database.*; import android.graphics.*; import android.hardware.display.*; import android.net.*; import android.os.*; import android.provider.*; import android.text.*; import android.util.*; import android.view.*; import android.view.inputmethod.*; import android.widget.*;\n"
S = {
"android.os.Looper": "public class Looper { static final Looper L = new Looper(); public static Looper getMainLooper() { return L; } }",
"android.os.Handler": """public class Handler {
    public static final java.util.concurrent.ScheduledExecutorService MAIN = java.util.concurrent.Executors.newSingleThreadScheduledExecutor(r -> { Thread t = new Thread(r, "main"); t.setDaemon(true); return t; });
    public static volatile Throwable rau;
    static Runnable paza(Runnable r) { return () -> { try { r.run(); } catch (Throwable t) { t.printStackTrace(); rau = t; } }; }
    public Handler(Looper l) {}
    public final boolean post(Runnable r) { MAIN.execute(paza(r)); return true; }
    public final boolean postDelayed(Runnable r, long ms) { MAIN.schedule(paza(r), ms, java.util.concurrent.TimeUnit.MILLISECONDS); return true; } }""",
"android.os.Build": "public class Build { public static final String MANUFACTURER = \"samsung\"; }",
"android.os.Bundle": "public final class Bundle implements Parcelable {}",
"android.os.Parcelable": "public interface Parcelable {}",
"android.util.DisplayMetrics": "public class DisplayMetrics { public int widthPixels, heightPixels; public float density; }",
"android.util.AttributeSet": "public interface AttributeSet {}",
"android.graphics.Point": "public class Point { public int x, y; public Point() {} }",
"android.graphics.Rect": "public final class Rect {}",
"android.graphics.Bitmap": """public final class Bitmap { public int getWidth() { return i.getWidth(); } public int getHeight() { return i.getHeight(); } public boolean hasAlpha() { return i.getColorModel().hasAlpha(); }
    public static Bitmap createBitmap(Bitmap b, int x, int y, int w, int h, Matrix m, boolean f) { int g = m.g; boolean c = g % 180 != 0; java.awt.image.BufferedImage o = new java.awt.image.BufferedImage(c ? h : w, c ? w : h, 1); java.awt.Graphics2D q = o.createGraphics(); q.translate(o.getWidth() / 2.0, o.getHeight() / 2.0); q.rotate(Math.toRadians(g)); q.drawImage(b.i, -w / 2, -h / 2, null); return new Bitmap(o); }
    public enum CompressFormat { JPEG, PNG, WEBP } final java.awt.image.BufferedImage i; Bitmap(java.awt.image.BufferedImage i) { this.i = i; }
    public boolean compress(CompressFormat f, int q, OutputStream o) { try { return javax.imageio.ImageIO.write(i, f.name(), o); } catch (IOException e) { return false; } } }""",
"android.graphics.BitmapFactory": """public class BitmapFactory { public static class Options { public boolean inJustDecodeBounds; public int inSampleSize, outWidth, outHeight; }
    public static Bitmap decodeStream(InputStream s, Rect r, Options o) { try { java.awt.image.BufferedImage i = javax.imageio.ImageIO.read(s); if (i == null) return null; int n = Math.max(1, o.inSampleSize); o.outWidth = i.getWidth() / n; o.outHeight = i.getHeight() / n; if (o.inJustDecodeBounds) return null; if (n > 1) { java.awt.image.BufferedImage z = new java.awt.image.BufferedImage(o.outWidth, o.outHeight, 1); z.createGraphics().drawImage(i, 0, 0, o.outWidth, o.outHeight, null); i = z; } return new Bitmap(i); } catch (IOException e) { return null; } } }""",
"android.graphics.Matrix": "public class Matrix { int g; public boolean postRotate(float d) { g += (int) d; return true; } }",
"android.media.ExifInterface": """public class ExifInterface { public static final String TAG_ORIENTATION = "Orientation"; public static final int ORIENTATION_NORMAL = 1, ORIENTATION_ROTATE_180 = 3, ORIENTATION_ROTATE_90 = 6, ORIENTATION_ROTATE_270 = 8; final int o;
    public ExifInterface(InputStream s) throws IOException { byte[] b = s.readNBytes(4000); int k = -1; for (int i = 0; i + 12 < b.length; i++) if (b[i] == 1 && b[i + 1] == 0x12 && b[i + 2] == 0 && b[i + 3] == 3) k = b[i + 9]; else if (b[i] == 0x12 && b[i + 1] == 1 && b[i + 2] == 3 && b[i + 3] == 0) k = b[i + 8]; o = k; }
    public int getAttributeInt(String t, int d) { return o < 1 ? d : o; } }""",
"android.graphics.drawable.Drawable": "public abstract class Drawable {}",
"android.net.Uri": """public abstract class Uri implements Parcelable {
    public static Uri de(String s) { return new Uri() { public String toString() { return s; } public String getLastPathSegment() { return s.substring(s.lastIndexOf('/') + 1); } }; }
    public abstract String getLastPathSegment(); }""",
"android.database.Cursor": "public interface Cursor extends Closeable { boolean moveToNext(); boolean moveToFirst(); String getString(int i); void close(); }",
"android.provider.OpenableColumns": "public interface OpenableColumns { String DISPLAY_NAME = \"_display_name\"; }",
"android.provider.DocumentsContract": """public final class DocumentsContract { public static final class Document { public static final String COLUMN_DOCUMENT_ID = "document_id", COLUMN_DISPLAY_NAME = "_display_name", COLUMN_MIME_TYPE = "mime_type", MIME_TYPE_DIR = "vnd.android.document/directory"; }
    public static String getTreeDocumentId(Uri u) { return u.toString().substring("tree:".length()); }
    public static Uri buildDocumentUriUsingTree(Uri t, String id) { return Uri.de("doc:" + id); }
    public static Uri buildChildDocumentsUriUsingTree(Uri t, String id) { return Uri.de("copii:" + id); } }""",
"android.content.ContentResolver": """public abstract class ContentResolver {
    static File f(Uri u) { return new File(u.toString().replaceFirst("^(doc|copii|content):", "")); }
    public final Cursor query(Uri u, String[] col, String a, String[] b, String c) {
        List<String[]> l = new ArrayList<>(); File f = f(u); File[] k = u.toString().startsWith("copii:") ? f.listFiles() : new File[]{f};
        if (k != null) for (File x : k) { String[] r = new String[col.length]; for (int i = 0; i < r.length; i++) r[i] = col[i].equals("document_id") ? x.getPath() : col[i].equals("_display_name") ? x.getName() : x.isDirectory() ? "vnd.android.document/directory" : "application/octet-stream"; l.add(r); }
        return new Cursor() { int i = -1; public boolean moveToNext() { return ++i < l.size(); } public boolean moveToFirst() { i = 0; return !l.isEmpty(); } public String getString(int c) { return l.get(i)[c]; } public void close() {} }; }
    public final String getType(Uri u) { String s = u.toString().toLowerCase(); return s.endsWith(".png") ? "image/png" : s.endsWith(".jpg") ? "image/jpeg" : s.endsWith(".bmp") ? "image/bmp" : s.endsWith(".xml") ? "text/xml" : !s.substring(s.lastIndexOf('/')).contains(".") ? "text/plain" : "application/octet-stream"; }
    public final InputStream openInputStream(Uri u) throws FileNotFoundException { return new FileInputStream(f(u)); }
    public final OutputStream openOutputStream(Uri u) throws FileNotFoundException { return new FileOutputStream(f(u)); } }""",
"android.content.Context": """public abstract class Context { public static File dosar; public static final String DISPLAY_SERVICE = "display", INPUT_METHOD_SERVICE = "input_method", CLIPBOARD_SERVICE = "clipboard"; static final ContentResolver R = new ContentResolver() {}; public static final InputMethodManager IMM = new InputMethodManager(); public static final DisplayManager DM = new DisplayManager(); public static final ClipboardManager CM = new ClipboardManager();
    public Object getSystemService(String n) { return n.equals("display") ? DM : n.equals("clipboard") ? CM : IMM; }
    public ContentResolver getContentResolver() { return R; } public Context getApplicationContext() { return this; }
    public File getFilesDir() { File f = new File(dosar, "files"); f.mkdirs(); return f; } public File getCacheDir() { File f = new File(dosar, "cache"); f.mkdirs(); return f; } }""",
"android.content.ClipData": """public class ClipData { public static class Item { final String t; final Uri u; public Item(CharSequence t) { this.t = t.toString(); u = null; } public Item(Uri u) { this.u = u; t = null; } public Uri getUri() { return u; } public CharSequence coerceToText(Context c) { return t; } }
    public final List<Item> l = new ArrayList<>(); public static ClipData newPlainText(CharSequence n, CharSequence t) { ClipData c = new ClipData(); c.l.add(new Item(t)); return c; } public int getItemCount() { return l.size(); } public Item getItemAt(int i) { return l.get(i); } }""",
"android.content.ClipboardManager": "public class ClipboardManager { public ClipData c; public void setPrimaryClip(ClipData c) { this.c = c; } public ClipData getPrimaryClip() { return c; } }",
"android.content.DialogInterface": "public interface DialogInterface { interface OnClickListener { void onClick(DialogInterface d, int w); } interface OnDismissListener { void onDismiss(DialogInterface d); } }",
"android.content.Intent": """public class Intent implements Parcelable { public static final String ACTION_MAIN = "android.intent.action.MAIN", ACTION_VIEW = "android.intent.action.VIEW", ACTION_SEND = "android.intent.action.SEND", ACTION_OPEN_DOCUMENT = "android.intent.action.OPEN_DOCUMENT", ACTION_OPEN_DOCUMENT_TREE = "android.intent.action.OPEN_DOCUMENT_TREE", ACTION_CREATE_DOCUMENT = "android.intent.action.CREATE_DOCUMENT", CATEGORY_OPENABLE = "android.intent.category.OPENABLE", EXTRA_ALLOW_MULTIPLE = "android.intent.extra.ALLOW_MULTIPLE", EXTRA_TITLE = "android.intent.extra.TITLE", EXTRA_STREAM = "android.intent.extra.STREAM";
    public String a, clasa, tip; public Uri d; public ClipData c; public final Map<String, Object> x = new TreeMap<>();
    public Intent() {} public Intent(String a) { this.a = a; } public String getAction() { return a; } public Uri getData() { return d; } public ClipData getClipData() { return c; }
    public Intent setClassName(String p, String c) { clasa = c; return this; } public Intent addCategory(String c) { return this; } public Intent setType(String t) { tip = t; return this; }
    public Intent putExtra(String k, boolean v) { x.put(k, v); return this; } public Intent putExtra(String k, String v) { x.put(k, v); return this; }
    @SuppressWarnings("unchecked") public <T extends Parcelable> T getParcelableExtra(String k) { return (T) x.get(k); }
    public String toString() { return (a == null ? "" : a.substring(a.lastIndexOf('.') + 1)) + (clasa == null ? "" : clasa) + (tip == null ? "" : " " + tip) + (x.isEmpty() ? "" : " " + x.values()); } }""",
"android.content.pm.ActivityInfo": "public class ActivityInfo { public static final int SCREEN_ORIENTATION_UNSPECIFIED = -1, SCREEN_ORIENTATION_SENSOR_LANDSCAPE = 6; }",
"android.app.Activity": """public class Activity extends Context implements WindowManager { public static final int RESULT_OK = -1; public static final List<Intent> pornite = new ArrayList<>(); public static int cod, orientare = -1, fundal; final Window w = new Window(this); public View tot; public Intent intent = new Intent(Intent.ACTION_MAIN);
    protected void onCreate(Bundle b) {} protected void onNewIntent(Intent i) {} protected void onResume() {} protected void onPause() {} protected void onDestroy() {} protected void onActivityResult(int c, int r, Intent d) {}
    public void onBackPressed() { throw new RuntimeException("s-ar fi închis"); } public boolean onKeyDown(int c, KeyEvent e) { return false; } public boolean onKeyUp(int c, KeyEvent e) { return false; }
    public void setContentView(View v) { tot = v; } public Window getWindow() { return w; } public WindowManager getWindowManager() { return this; } public Display getDefaultDisplay() { return DisplayManager.TELEFON; } public Intent getIntent() { return intent; }
    public void startActivity(Intent i) { if (i.clasa != null) throw new RuntimeException("nu există"); pornite.add(i); } public void startActivityForResult(Intent i, int c) { pornite.add(i); cod = c; }
    public boolean moveTaskToBack(boolean n) { fundal++; return true; } public void setRequestedOrientation(int o) { orientare = o; } }""",
"android.app.AlertDialog": """public class AlertDialog { public static String mesaj = ""; public static class Builder { public Builder(Context c) {} public Builder setTitle(CharSequence t) { mesaj = t + ": "; return this; } public Builder setMessage(CharSequence t) { mesaj += t; return this; } public Builder setPositiveButton(CharSequence t, DialogInterface.OnClickListener l) { return this; } public AlertDialog show() { return new AlertDialog(); } } }""",
"android.app.Presentation": """public class Presentation implements DialogInterface { public static Presentation acum; public static int facute; final Context c; final Display d; final Window w; View v; boolean arata; DialogInterface.OnDismissListener l;
    public Presentation(Context c, Display d) { this.c = c; this.d = d; w = new Window(c); }
    public final Context getContext() { return c; } public Display getDisplay() { return d; } public Window getWindow() { return w; } public boolean isShowing() { return arata; } public void setContentView(View v) { this.v = v; } protected void onCreate(Bundle b) {} public void setOnDismissListener(DialogInterface.OnDismissListener l) { this.l = l; }
    public void show() { if (!d.viu) throw new WindowManager.InvalidDisplayException("ecranul nu mai este"); facute++; onCreate(null); arata = true; acum = this; ((SurfaceView) v).h.apare(d.w, d.h); }
    public void dismiss() { if (!arata) return; arata = false; if (acum == this) acum = null; ((SurfaceView) v).h.dispare(); if (l != null) l.onDismiss(this); }
    public SurfaceView ecran() { return (SurfaceView) v; } }""",
"android.hardware.display.DisplayManager": """public final class DisplayManager { public static final String DISPLAY_CATEGORY_PRESENTATION = "android.hardware.display.category.PRESENTATION"; public interface DisplayListener { void onDisplayAdded(int id); void onDisplayRemoved(int id); void onDisplayChanged(int id); }
    public static Display TELEFON; public static final List<Display> alte = new ArrayList<>(); static final List<DisplayListener> l = new ArrayList<>();
    public Display[] getDisplays(String c) { return alte.toArray(new Display[0]); } public void registerDisplayListener(DisplayListener x, Handler h) { l.add(x); } public void unregisterDisplayListener(DisplayListener x) { l.remove(x); }
    public static void adauga(Display d) { alte.add(d); for (DisplayListener x : new ArrayList<>(l)) x.onDisplayAdded(d.id); }
    public static void scoate() { Display d = alte.remove(0); d.viu = false; if (Presentation.acum != null) Presentation.acum.dismiss(); for (DisplayListener x : new ArrayList<>(l)) x.onDisplayRemoved(d.id); }
    public static void altaMarime(int w, int h) { Display d = alte.get(0); d.w = w; d.h = h; if (Presentation.acum != null) Presentation.acum.dismiss(); for (DisplayListener x : new ArrayList<>(l)) x.onDisplayChanged(d.id); } }""",
"android.view.Display": """public final class Display { public static final int DEFAULT_DISPLAY = 0; final public int id; public int w, h; public float k; public boolean viu = true; public Display(int id, int w, int h, float k) { this.id = id; this.w = w; this.h = h; this.k = k; }
    public int getDisplayId() { return id; } public float getRefreshRate() { return 60; } public void getRealSize(Point p) { p.x = w; p.y = h; } public void getRealMetrics(DisplayMetrics m) { m.widthPixels = w; m.heightPixels = h; m.density = k; } }""",
"android.view.Surface": """public class Surface implements Parcelable { static { System.loadLibrary("android"); } public final int id; static int ultim; public Surface() { id = ++ultim; }
    /** Ultimul cadru desenat, cu mărimea lui pe primele două locuri; null dacă nu s-a desenat nimic. */
    public native int[] cadru(); public native int cadre(); /** Câte cadre au ajuns pe suprafețe deja luate înapoi de Android (trebuie să fie zero). */ public static native int tarzii(); public static native int tinute(); public native void moarta(); }""",
"android.view.SurfaceHolder": """public interface SurfaceHolder { interface Callback { void surfaceCreated(SurfaceHolder h); void surfaceChanged(SurfaceHolder h, int f, int w, int hh); void surfaceDestroyed(SurfaceHolder h); } void addCallback(Callback c); Surface getSurface(); }""",
"android.view.SurfaceView": """public class SurfaceView extends View { public class H implements SurfaceHolder { Callback c; public Surface s; public void addCallback(Callback c) { this.c = c; } public Surface getSurface() { return s; }
        public void apare(int w, int h) { s = new Surface(); c.surfaceCreated(this); c.surfaceChanged(this, 4, w, h); } public void schimba(int w, int h) { c.surfaceChanged(this, 4, w, h); } public void dispare() { if (s == null) return; c.surfaceDestroyed(this); s.moarta(); s = null; } }
    public final H h = new H(); public SurfaceView(Context c) { super(c); } public SurfaceHolder getHolder() { return h; } }""",
"android.view.View": """public class View { public static final int SYSTEM_UI_FLAG_FULLSCREEN = 4, SYSTEM_UI_FLAG_HIDE_NAVIGATION = 2, SYSTEM_UI_FLAG_IMMERSIVE_STICKY = 4096, SYSTEM_UI_FLAG_LAYOUT_STABLE = 256, SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN = 1024, SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION = 512; public interface OnTouchListener { boolean onTouch(View v, MotionEvent e); }
    final Context c; public OnTouchListener t; public int bare, vibrat; public static View focus; public View(Context c) { this.c = c; } public final Context getContext() { return c; } public void setOnTouchListener(OnTouchListener t) { this.t = t; } public void setAlpha(float a) {} public void setBackground(android.graphics.drawable.Drawable d) {} public void setSaveEnabled(boolean b) {} public void setFocusableInTouchMode(boolean b) {}
    public final boolean requestFocus() { focus = this; return true; } public void clearFocus() { if (focus == this) focus = null; } public IBinder getWindowToken() { return null; } public final void requestUnbufferedDispatch(MotionEvent e) {} public boolean performHapticFeedback(int f) { vibrat++; return true; } public void setSystemUiVisibility(int v) { bare = v; } }""",
"android.webkit.MimeTypeMap": "public class MimeTypeMap { public static MimeTypeMap getSingleton() { return new MimeTypeMap(); } public String getExtensionFromMimeType(String m) { return m.equals(\"text/plain\") ? \"txt\" : null; } }",
"android.os.IBinder": "public interface IBinder {}",
"android.view.HapticFeedbackConstants": "public class HapticFeedbackConstants { public static final int LONG_PRESS = 0; }",
"android.view.ViewGroup": "public abstract class ViewGroup extends View { public static class LayoutParams { public static final int MATCH_PARENT = -1; public LayoutParams(int w, int h) {} } public ViewGroup(Context c) { super(c); } public final List<View> copii = new ArrayList<>(); public void addView(View v, LayoutParams p) { copii.add(v); } }",
"android.widget.FrameLayout": "public class FrameLayout extends ViewGroup { public static class LayoutParams extends ViewGroup.LayoutParams { public LayoutParams(int w, int h) { super(w, h); } } public FrameLayout(Context c) { super(c); } }",
"android.view.Window": "public class Window { final View d; public int steaguri; public Window(Context c) { d = new View(c); } public void addFlags(int f) { steaguri |= f; } public void clearFlags(int f) { steaguri &= ~f; } public void setLayout(int w, int h) {} public View getDecorView() { return d; } }",
"android.view.WindowManager": "public interface WindowManager { class LayoutParams extends ViewGroup.LayoutParams { public static final int FLAG_KEEP_SCREEN_ON = 128, FLAG_NOT_FOCUSABLE = 8, FLAG_NOT_TOUCHABLE = 16, FLAG_FULLSCREEN = 1024; public LayoutParams() { super(0, 0); } } class InvalidDisplayException extends RuntimeException { public InvalidDisplayException(String s) { super(s); } } Display getDefaultDisplay(); }",
"android.view.MotionEvent": """public final class MotionEvent { public static final int ACTION_DOWN = 0, ACTION_UP = 1, ACTION_MOVE = 2, ACTION_CANCEL = 3, ACTION_POINTER_DOWN = 5, ACTION_POINTER_UP = 6; final int a, i; final int[] id; final float[] p; public MotionEvent(int a, int i, int[] id, float... p) { this.a = a; this.i = i; this.id = id; this.p = p; }
    public int getActionMasked() { return a; } public int getActionIndex() { return i; } public int getPointerId(int k) { return id[k]; } public int findPointerIndex(int x) { for (int k = 0; k < id.length; k++) if (id[k] == x) return k; return -1; } public float getX(int k) { return p[k * 2]; } public float getY(int k) { return p[k * 2 + 1]; } }""",
"android.view.KeyEvent": """public class KeyEvent { public static final int ACTION_DOWN = 0, KEYCODE_VOLUME_UP = 24, KEYCODE_VOLUME_DOWN = 25, KEYCODE_DPAD_UP = 19, KEYCODE_DPAD_DOWN = 20, KEYCODE_DPAD_LEFT = 21, KEYCODE_DPAD_RIGHT = 22, KEYCODE_PAGE_UP = 92, KEYCODE_PAGE_DOWN = 93, KEYCODE_MEDIA_PREVIOUS = 88, KEYCODE_MEDIA_NEXT = 87, KEYCODE_ENTER = 66, KEYCODE_NUMPAD_ENTER = 160, KEYCODE_ESCAPE = 111, KEYCODE_SPACE = 62;
    final int ch; final boolean ctrl; public KeyEvent(int ch, boolean ctrl) { this.ch = ch; this.ctrl = ctrl; } public final int getAction() { return ACTION_DOWN; } public int getUnicodeChar() { return ch; } public final boolean isCtrlPressed() { return ctrl; } public final boolean isShiftPressed() { return false; } }""",
"android.view.inputmethod.EditorInfo": "public class EditorInfo { public static final int IME_ACTION_NONE = 1, IME_ACTION_SEARCH = 3, IME_FLAG_NO_EXTRACT_UI = 0x10000000, IME_FLAG_NO_FULLSCREEN = 0x2000000; }",
"android.view.inputmethod.InputMethodManager": "public final class InputMethodManager { public static boolean deschisa; public static int porniri; public boolean showSoftInput(View v, int f) { deschisa = true; return true; } public boolean hideSoftInputFromWindow(android.os.IBinder t, int f) { deschisa = false; return true; } public void restartInput(View v) { porniri++; } }",
"android.text.InputType": "public interface InputType { int TYPE_CLASS_TEXT = 1, TYPE_TEXT_FLAG_MULTI_LINE = 0x20000, TYPE_TEXT_FLAG_CAP_SENTENCES = 0x4000, TYPE_TEXT_FLAG_NO_SUGGESTIONS = 0x80000; }",
"android.text.Editable": "public interface Editable extends CharSequence {}",
"android.text.TextWatcher": "public interface TextWatcher { void beforeTextChanged(CharSequence s, int a, int b, int c); void onTextChanged(CharSequence s, int a, int b, int c); void afterTextChanged(Editable e); }",
"android.widget.TextView": """public class TextView extends View { public interface OnEditorActionListener { boolean onEditorAction(TextView v, int a, KeyEvent e); }
    static final class E implements Editable { final StringBuilder b = new StringBuilder(); public int length() { return b.length(); } public char charAt(int i) { return b.charAt(i); } public CharSequence subSequence(int a, int z) { return b.subSequence(a, z); } public String toString() { return b.toString(); } }
    final E e = new E(); int de, pana; public int tip; final List<TextWatcher> w = new ArrayList<>(); OnEditorActionListener l;
    public TextView(Context c) { super(c); onSelectionChanged(0, 0); } protected void onSelectionChanged(int a, int b) {} public void addTextChangedListener(TextWatcher x) { w.add(x); } public void setOnEditorActionListener(OnEditorActionListener l) { this.l = l; } public void setInputType(int t) { tip = t; } public void setImeOptions(int o) {}
    public int getSelectionStart() { return de; } public int getSelectionEnd() { return pana; }
    public final void setText(CharSequence s) { e.b.setLength(0); e.b.append(s); de = pana = 0; onSelectionChanged(0, 0); for (TextWatcher x : w) x.afterTextChanged(e); }
    /** Ce face o tastatură: pune text în locul selecției. */
    public void scrie(String s) { int a = Math.min(de, pana), z = Math.max(de, pana); e.b.replace(a, z, s); de = pana = a + s.length(); for (TextWatcher x : w) x.afterTextChanged(e); onSelectionChanged(de, pana); }
    public void sterge() { if (de == pana && de > 0) de--; scrie(""); } public boolean gata() { return l != null && l.onEditorAction(this, 3, null); } }""",
"android.widget.EditText": "public class EditText extends TextView { public EditText(Context c) { super(c); } public Editable getText() { return e; } public void setSelection(int a, int b) { if (b > e.length()) throw new IndexOutOfBoundsException(); if (a == de && b == pana) return; de = a; pana = b; onSelectionChanged(a, b); } }",
"android.widget.Toast": "public class Toast { public static final int LENGTH_LONG = 1; public static String ultim = \"\"; String t; public static Toast makeText(Context c, CharSequence s, int l) { Toast t = new Toast(); t.t = s.toString(); return t; } public void show() { ultim = t; } }",
}
def scrie(to):
    for k, v in S.items():
        p, n = k.rsplit(".", 1); d = os.path.join(to, *p.split(".")); os.makedirs(d, exist_ok=True); open(os.path.join(d, n + ".java"), "w", encoding="utf-8").write("package %s;\n%s%s\n" % (p, IMP, v))
