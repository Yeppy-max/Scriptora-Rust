package ro.scriptora.app;

import android.content.ContentResolver;
import android.content.Context;
import android.database.Cursor;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Matrix;
import android.media.ExifInterface;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import android.webkit.MimeTypeMap;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Fișierele alese de om se copiază în folderul aplicației: Android dă doar adrese, iar Rust citește fișiere. */
final class Fisiere {
    /** Latura cea mai mare a unei poze; un proiector nu arată mai mult. */
    private static final int LAT = 3840;
    private final Context c;
    private final ContentResolver r;
    private final File loc;

    Fisiere(Context c) {
        this.c = c;
        r = c.getContentResolver();
        File toate = new File(c.getCacheDir(), "alese");
        sterge(toate); // copiile de data trecută și-au făcut treaba
        loc = new File(toate, Long.toString(System.currentTimeMillis()));
        loc.mkdirs();
    }
    private static void sterge(File f) {
        File[] l = f.listFiles();
        if (l != null) for (File x : l) sterge(x);
        f.delete();
    }
    /** Copiază fișierele; întoarce căile lor, una pe rând. */
    String iaFisiere(List<Uri> l) throws IOException {
        StringBuilder s = new StringBuilder();
        int i = 0;
        for (Uri u : l) {
            File dir = new File(loc, Integer.toString(i++)); // două fișiere pot avea același nume
            dir.mkdirs();
            s.append(copiaza(u, new File(dir, curat(cuExtensie(nume(u), r.getType(u)))), r.getType(u)).getPath()).append('\n');
        }
        return s.toString();
    }
    /** Copiază un folder cu tot ce are înăuntru, dacă are una dintre extensiile date. */
    String iaFolder(Uri copac, String ext) throws IOException {
        String id = DocumentsContract.getTreeDocumentId(copac);
        String n = nume(DocumentsContract.buildDocumentUriUsingTree(copac, id));
        File to = new File(loc, curat(n));
        folder(copac, id, to, new HashSet<>(Arrays.asList(ext.split(" "))), 0);
        to.mkdirs();
        return to.getPath();
    }
    private void folder(Uri copac, String id, File to, Set<String> ext, int adanc) throws IOException {
        String[] col = {DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME, DocumentsContract.Document.COLUMN_MIME_TYPE};
        try (Cursor k = r.query(DocumentsContract.buildChildDocumentsUriUsingTree(copac, id), col, null, null, null)) {
            while (k != null && k.moveToNext()) {
                String kid = k.getString(0), n = k.getString(1), mime = k.getString(2);
                if (n == null) continue;
                if (DocumentsContract.Document.MIME_TYPE_DIR.equals(mime)) {
                    if (adanc < 6) folder(copac, kid, new File(to, curat(n)), ext, adanc + 1);
                } else if (ext.contains(n.substring(n.lastIndexOf('.') + 1).toLowerCase())) {
                    to.mkdirs();
                    copiaza(DocumentsContract.buildDocumentUriUsingTree(copac, kid), new File(to, curat(n)), null);
                }
            }
        }
    }
    private File copiaza(Uri u, File to, String mime) throws IOException {
        if (mime != null && mime.startsWith("image/") && !mime.equals("image/gif")) {
            File p = poza(u, to, mime.equals("image/png") || mime.equals("image/jpeg"));
            if (p != null) return p;
        }
        try (InputStream i = r.openInputStream(u); OutputStream e = new FileOutputStream(to)) {
            if (i == null) throw new IOException("fișierul nu se deschide");
            varsa(i, e);
        }
        return to;
    }
    /** Rust citește PNG și JPEG: pozele HEIC, WebP, AVIF și cele foarte mari (camera telefonului) le rescrie Android. Null: se copiază cum e. */
    private File poza(Uri u, File to, boolean citibila) throws IOException {
        BitmapFactory.Options o = new BitmapFactory.Options();
        o.inJustDecodeBounds = true;
        try (InputStream i = r.openInputStream(u)) { BitmapFactory.decodeStream(i, null, o); }
        int mare = Math.max(o.outWidth, o.outHeight);
        if (mare <= 0 || citibila && mare <= LAT) return null;
        o.inJustDecodeBounds = false;
        for (o.inSampleSize = 1; mare / o.inSampleSize > LAT; ) o.inSampleSize *= 2;
        Bitmap b;
        try (InputStream i = r.openInputStream(u)) { b = BitmapFactory.decodeStream(i, null, o); }
        if (b == null) return null;
        int grade = 0; // BitmapFactory nu ține cont de cum a fost ținut telefonul
        try (InputStream i = r.openInputStream(u)) {
            int t = new ExifInterface(i).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL);
            grade = t == ExifInterface.ORIENTATION_ROTATE_90 ? 90 : t == ExifInterface.ORIENTATION_ROTATE_180 ? 180 : t == ExifInterface.ORIENTATION_ROTATE_270 ? 270 : 0;
        } catch (IOException e) { /* poza nu are EXIF */ }
        if (grade != 0) {
            Matrix m = new Matrix();
            m.postRotate(grade);
            b = Bitmap.createBitmap(b, 0, 0, b.getWidth(), b.getHeight(), m, true);
        }
        String n = to.getName();
        int p = n.lastIndexOf('.');
        File out = new File(to.getParentFile(), (p > 0 ? n.substring(0, p) : n) + (b.hasAlpha() ? ".png" : ".jpg"));
        try (OutputStream e = new FileOutputStream(out)) { b.compress(b.hasAlpha() ? Bitmap.CompressFormat.PNG : Bitmap.CompressFormat.JPEG, 92, e); }
        return out;
    }
    static void varsa(InputStream i, OutputStream e) throws IOException {
        byte[] b = new byte[65536];
        for (int n; (n = i.read(b)) > 0; ) e.write(b, 0, n);
    }
    private String nume(Uri u) {
        try (Cursor k = r.query(u, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (k != null && k.moveToFirst() && k.getString(0) != null) return k.getString(0);
        } catch (RuntimeException e) { /* unele aplicații nu spun numele */ }
        String n = u.getLastPathSegment();
        return n == null ? "fisier" : n;
    }
    /** Unele aplicații trimit fișierul fără extensie, doar cu tipul lui. */
    private static String cuExtensie(String n, String mime) {
        String x = n.indexOf('.') < 0 && mime != null ? MimeTypeMap.getSingleton().getExtensionFromMimeType(mime) : null;
        return x == null ? n : n + "." + x;
    }
    private static String curat(String n) {
        n = n.replace('/', '_').replace('\n', ' ').replace('\0', ' ').trim();
        return n.isEmpty() || n.startsWith(".") ? "_" + n : n;
    }
}
