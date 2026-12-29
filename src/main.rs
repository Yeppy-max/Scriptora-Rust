//! Programul pentru calculator; tot ce face se află în bibliotecă (lib.rs), aceeași și pe Android.
// pe Windows: fără fereastra neagră de consolă
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    scriptora::main()
}
