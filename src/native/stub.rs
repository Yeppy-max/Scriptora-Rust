//! macOS nu are încă fereastră nativă: `open` refuză, iar aplicația deschide panoul în browser.
use super::gfx::Frame;
use super::plat::*;
use std::time::Duration;

pub struct Display {
    pub scale: f32,
}
#[derive(Clone)]
pub struct Waker;
impl Waker {
    pub fn wake(&self) {}
}
#[allow(unused_variables)]
impl Display {
    pub fn open() -> Result<Display, String> {
        Err("varianta nativă nu există încă pe macOS".into())
    }
    pub fn waker(&self) -> Waker {
        Waker
    }
    pub fn window(&mut self, o: &WinOpt) -> Wid {
        let _ = (o.title, o.x, o.w, o.h, o.full, o.max, o.min, o.icon, self.scale);
        0
    }
    pub fn fullscreen(&mut self, w: Wid, on: bool) {}
    pub fn put(&mut self, w: Wid, at: (i32, i32), size: (usize, usize), full: bool) {}
    pub fn is_full(&self, w: Wid) -> bool {
        false
    }
    pub fn raise(&mut self, w: Wid) {}
    pub fn close(&mut self, w: Wid) {}
    pub fn cursor(&mut self, w: Wid, c: Cursor) {}
    pub fn monitors(&mut self) -> Vec<Monitor> {
        Vec::new()
    }
    pub fn size(&self, w: Wid) -> (usize, usize) {
        (1, 1)
    }
    pub fn origin(&mut self, w: Wid) -> (i32, i32) {
        (0, 0)
    }
    pub fn copy(&mut self, s: &str) {}
    pub fn paste(&mut self, w: Wid) {}
    pub fn awake(&mut self, on: bool) {}
    pub fn present(&mut self, w: Wid, c: &Frame, dirty: &[[i32; 4]]) {}
    pub fn poll(&mut self, wait: Duration) -> Result<Vec<(Wid, Ev)>, String> {
        Err(String::new())
    }
}
