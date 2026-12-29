package ro.scriptora.app;

import android.content.Context;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;

/** Câmp nevăzut în care scrie tastatura telefonului (cu diacritice, sugestii, dictare); fiecare schimbare ajunge în câmpul desenat de Rust. */
final class Camp extends EditText implements TextWatcher {
    private boolean gata;   // onSelectionChanged vine și din constructorul lui EditText
    private boolean mut;    // schimbarea vine de la Rust, deci nu i se mai trimite înapoi
    private boolean lung;

    Camp(Context c) {
        super(c);
        setAlpha(0f);
        setBackground(null);
        setSaveEnabled(false);
        fel(false);
        addTextChangedListener(this);
        setOnEditorActionListener((v, a, e) -> {
            if (lung) return false;
            if (e == null || e.getAction() == android.view.KeyEvent.ACTION_DOWN) Motor.tasta("Enter", "\n");
            return true;
        });
        gata = true;
    }
    private void fel(boolean multe) {
        lung = multe;
        // într-o căutare ca „ps 23 1” corectura automată doar încurcă
        setInputType(multe ? InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES : InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        setImeOptions((multe ? EditorInfo.IME_ACTION_NONE : EditorInfo.IME_ACTION_SEARCH) | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN);
    }
    /** Rust are alt text în câmp (altul ales, golit, cursor mutat). */
    void pune(String t, int de, int pana, boolean multe, boolean deschide) {
        InputMethodManager m = (InputMethodManager) getContext().getSystemService(Context.INPUT_METHOD_SERVICE);
        mut = true;
        if (multe != lung) fel(multe);
        if (!t.contentEquals(getText())) setText(t);
        int n = getText().length();
        setSelection(Math.min(de, n), Math.min(pana, n));
        mut = false;
        if (deschide) {
            requestFocus();
            m.restartInput(this);
            m.showSoftInput(this, 0);
        }
    }
    void inchide() {
        ((InputMethodManager) getContext().getSystemService(Context.INPUT_METHOD_SERVICE)).hideSoftInputFromWindow(getWindowToken(), 0);
        clearFocus();
    }
    private void spune() {
        if (gata && !mut) Motor.text(Motor.oct(getText().toString()), getSelectionStart(), getSelectionEnd());
    }
    @Override protected void onSelectionChanged(int a, int b) { super.onSelectionChanged(a, b); spune(); }
    @Override public void afterTextChanged(Editable e) { spune(); }
    @Override public void beforeTextChanged(CharSequence s, int a, int b, int c) {}
    @Override public void onTextChanged(CharSequence s, int a, int b, int c) {}
}
