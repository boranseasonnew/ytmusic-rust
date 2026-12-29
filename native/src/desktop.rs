use eframe::egui::*;
#[derive(Default)]
pub struct Desktop {
    pub material: usize,
    #[cfg(windows)]
    applied: Option<usize>,
    pub global: bool,
    pub error: String,
    #[cfg(windows)]
    listener: Option<(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<i32>)>,
}
impl Desktop {
    #[cfg(windows)]
    pub fn poll(&mut self, ctx: &Context, frame: &eframe::Frame) -> Vec<i32> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use std::{ptr::null_mut, sync::mpsc};
        use windows_sys::Win32::{
            Graphics::Dwm::*,
            UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
        };
        if self.applied != Some(self.material) {
            if let Ok(h) = frame.window_handle() {
                if let RawWindowHandle::Win32(win) = h.as_raw() {
                    let mode = [
                        DWMSBT_NONE,
                        DWMSBT_MAINWINDOW,
                        DWMSBT_TRANSIENTWINDOW,
                        DWMSBT_TABBEDWINDOW,
                    ][self.material];
                    // Frame owns the HWND for this call. DWM copies the 32-bit value.
                    let hr = unsafe {
                        DwmSetWindowAttribute(
                            win.hwnd.get() as _,
                            DWMWA_SYSTEMBACKDROP_TYPE as _,
                            (&mode as *const i32).cast(),
                            4,
                        )
                    };
                    if hr < 0 && self.material != 0 {
                        self.error = "Pencere efekti bu sistemde desteklenmiyor".into();
                        self.material = 0
                    }
                    self.applied = Some(self.material);
                }
            }
        }
        if !self.global {
            self.listener = None;
            return vec![];
        }
        if self.listener.is_none() {
            let (stop, quit) = mpsc::channel();
            let (tx, rx) = mpsc::channel();
            let wake = ctx.clone();
            std::thread::spawn(move || {
                // Only registered shortcuts are received, without a global input hook.
                let mut ids = Vec::new();
                for (i, key) in b"PNM".iter().enumerate() {
                    let id = i as i32 + 1;
                    if unsafe {
                        RegisterHotKey(
                            null_mut(),
                            id,
                            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                            *key as u32,
                        )
                    } == 0
                    {
                        let _ = tx.send(-1);
                        wake.request_repaint();
                        break;
                    }
                    ids.push(id);
                }
                if ids.len() == 3 {
                    let mut msg = MSG::default();
                    while let Err(mpsc::RecvTimeoutError::Timeout) =
                        quit.recv_timeout(std::time::Duration::from_millis(55))
                    {
                        while unsafe {
                            PeekMessageW(&mut msg, null_mut(), WM_HOTKEY, WM_HOTKEY, PM_REMOVE)
                        } != 0
                        {
                            let _ = tx.send(msg.wParam as i32);
                            wake.request_repaint()
                        }
                    }
                }
                for id in ids {
                    unsafe {
                        UnregisterHotKey(null_mut(), id);
                    }
                }
            });
            self.listener = Some((stop, rx));
        }
        let events: Vec<_> = self.listener.as_ref().unwrap().1.try_iter().collect();
        if events.contains(&-1) {
            self.error = "Kısayollardan biri kullanımda".into();
            self.global = false;
            self.listener = None
        }
        events
    }
    #[cfg(not(windows))]
    pub fn poll(&mut self, _: &Context, _: &eframe::Frame) -> Vec<i32> {
        vec![]
    }
}
pub fn arrival(age: f32, index: usize) -> (f32, f32) {
    let t = ((age - index.min(14) as f32 * 0.045) / 0.56).clamp(0., 1.);
    (crate::timeline::smooth(t), 14. * (1. - t).powi(3))
}
#[cfg(test)]
mod tests {
    #[test]
    fn cascade() {
        assert_eq!(super::arrival(0., 0), (0., 14.));
        assert!(super::arrival(0.2, 0).0 > super::arrival(0.2, 1).0);
        assert_eq!(super::arrival(1.2, 88), (1., 0.));
    }
}
