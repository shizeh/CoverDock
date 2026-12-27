//! Où sont les icônes de la barre des tâches. Windows 11 les dessine lui-même : seule
//! l'accessibilité (ce qu'utilisent les lecteurs d'écran) donne leur place.
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::w,
    Win32::{
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED},
            Variant::VARIANT,
        },
        UI::{
            Accessibility::{CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_BoundingRectanglePropertyId, UIA_ButtonControlTypeId, UIA_ControlTypePropertyId},
            WindowsAndMessaging::FindWindowW,
        },
    },
};

/// Bords gauche et droit de chaque bouton, en pixels d'écran.
pub type Busy = Arc<Mutex<Vec<(i32, i32)>>>;

/// À part, car la barre peut mettre du temps à répondre. Chaque regard coûte cher à Windows :
/// toutes les deux secondes quand on vient de changer de fenêtre, sinon toutes les quinze.
pub fn watch() -> Busy {
    let busy = Busy::default();
    let out = busy.clone();
    thread::spawn(move || {
        let Ok(uia) = (unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        }) else {
            return;
        };
        let (mut front, mut changed, mut looked) = (crate::win::foreground() as isize, Instant::now(), None::<Instant>);
        loop {
            let now = crate::win::foreground() as isize;
            if now != front {
                (front, changed) = (now, Instant::now());
            }
            let pace = Duration::from_secs(if changed.elapsed() < Duration::from_secs(8) { 0 } else { 15 });
            if looked.is_some_and(|t| t.elapsed() < pace) {
                thread::sleep(Duration::from_secs(1));
                continue;
            }
            looked = Some(Instant::now());
            if let Ok(found) = look(&uia) {
                *out.lock().unwrap() = found;
            }
            thread::sleep(Duration::from_secs(2));
        }
    });
    busy
}

fn look(uia: &IUIAutomation) -> windows::core::Result<Vec<(i32, i32)>> {
    unsafe {
        let bar = uia.ElementFromHandle(FindWindowW(w!("Shell_TrayWnd"), None)?)?;
        let buttons = uia.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0))?;
        let want = uia.CreateCacheRequest()?;
        want.AddProperty(UIA_BoundingRectanglePropertyId)?;
        let all = bar.FindAllBuildCache(TreeScope_Descendants, &buttons, &want)?;
        let mut out = vec![];
        for i in 0..all.Length()? {
            let r = all.GetElement(i)?.CachedBoundingRectangle()?;
            if r.right > r.left && r.bottom > r.top {
                out.push((r.left, r.right));
            }
        }
        Ok(out)
    }
}
