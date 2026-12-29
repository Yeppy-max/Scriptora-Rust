package ro.scriptora.app;

import android.view.Surface;
import java.nio.charset.StandardCharsets;

/** Legătura cu partea scrisă în Rust (src/native/droid.rs). Textele trec ca octeți UTF-8. */
final class Motor {
    static { System.loadLibrary("scriptora"); }

    static native void porneste(byte[] date, float densitate, int latime, int inaltime, float hz);
    /** care: 0 = telefonul, 1 = proiectorul. Cu null, se întoarce abia după ce nu mai desenează nimeni pe suprafață. */
    static native void suprafata(int care, Surface s, int latime, int inaltime);
    static native void ecran(int latime, int inaltime, float hz);
    static native void deget(int ce, float x, float y);
    static native void text(byte[] tot, int de, int pana);
    static native void tasta(byte[] nume, byte[] text, boolean ctrl, boolean shift);
    static native void fisiere(byte[] cai);
    static native void lipit(byte[] text);
    static native void salveaza();

    static byte[] oct(String s) { return s.getBytes(StandardCharsets.UTF_8); }
    static void tasta(String nume, String text) { tasta(oct(nume), oct(text), false, false); }

    /** Chemată din Rust, de pe orice fir. */
    static void cheama(byte[] comanda) { MainActivity.comanda(new String(comanda, StandardCharsets.UTF_8)); }

    private Motor() {}
}
