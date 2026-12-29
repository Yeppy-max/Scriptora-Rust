package ro.scriptora.app;

import android.app.Presentation;
import android.content.Context;
import android.os.Bundle;
import android.view.Display;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;

/** Fereastra de pe proiector: o suprafață goală, pe care desenează Rust. Telefonul își vede mai departe de panoul lui. */
final class Proiector extends Presentation implements SurfaceHolder.Callback {
    Proiector(Context c, Display d) { super(c, d); }

    @Override
    protected void onCreate(Bundle stare) {
        super.onCreate(stare);
        Window w = getWindow();
        if (w != null) {
            // tastatura și butoanele de volum rămân la telefon
            w.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE | WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE | WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON | WindowManager.LayoutParams.FLAG_FULLSCREEN);
            w.setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT);
        }
        SurfaceView v = new SurfaceView(getContext());
        v.setSystemUiVisibility(View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        v.getHolder().addCallback(this);
        setContentView(v);
    }
    @Override public void surfaceCreated(SurfaceHolder h) {}
    @Override public void surfaceChanged(SurfaceHolder h, int format, int w, int hh) { Motor.suprafata(1, h.getSurface(), w, hh); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { Motor.suprafata(1, null, 0, 0); }
}
