//! Raccourcis clavier qui marchent partout, même dans un jeu. Ils vivent dans leur propre fil :
//! Windows envoie la touche au fil qui l'a réservée.
use crate::win;
use windows_sys::Win32::{
    System::Threading::GetCurrentThreadId,
    UI::{
        Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_DOWN, VK_LEFT, VK_RIGHT, VK_UP},
        WindowsAndMessaging::{GetMessageW, PeekMessageW, PostThreadMessageW, MSG, PM_NOREMOVE, WM_APP, WM_HOTKEY},
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Panel,
    Favorite,
    Next,
    Prev,
    Toggle,
}
/// Toutes avec Ctrl+Alt.
const KEYS: [(Key, u16, &str); 5] = [
    (Key::Panel, VK_UP, "↑"),
    (Key::Favorite, VK_DOWN, "↓"),
    (Key::Next, VK_RIGHT, "→"),
    (Key::Prev, VK_LEFT, "←"),
    (Key::Toggle, b'P' as u16, "P"),
];

pub enum Said {
    Pressed(Key),
    /// Touches déjà prises par un autre logiciel.
    Taken(String),
}

/// Le fil des raccourcis. Rien n'est réservé tant que `set(true)` n'a pas été appelé.
pub struct Keys(u32);
impl Keys {
    pub fn start(say: impl Fn(Said) + Send + 'static) -> Self {
        let (tell, id) = std::sync::mpsc::channel();
        std::thread::spawn(move || unsafe {
            let mut m: MSG = std::mem::zeroed();
            // Crée la file de messages avant de donner le numéro du fil.
            PeekMessageW(&mut m, win::NONE, 0, 0, PM_NOREMOVE);
            let _ = tell.send(GetCurrentThreadId());
            let mut on = false;
            while GetMessageW(&mut m, win::NONE, 0, 0) > 0 {
                if m.message == WM_HOTKEY {
                    if let Some(k) = KEYS.get(m.wParam) {
                        say(Said::Pressed(k.0));
                    }
                } else if m.message == WM_APP && on != (m.wParam == 1) {
                    on = m.wParam == 1;
                    let mut taken = vec![];
                    for (i, (_, vk, name)) in KEYS.iter().enumerate() {
                        if !on {
                            UnregisterHotKey(win::NONE, i as i32);
                        } else if RegisterHotKey(win::NONE, i as i32, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, u32::from(*vk)) == 0 {
                            taken.push(*name);
                        }
                    }
                    say(Said::Taken(taken.join(" ")));
                }
            }
        });
        Self(id.recv().unwrap_or(0))
    }
    pub fn set(&self, on: bool) {
        unsafe { PostThreadMessageW(self.0, WM_APP, usize::from(on), 0) };
    }
}
