//! L'icône près de l'horloge : un clic ouvre le panneau, un clic droit donne le menu.
use crate::lang::Lang;
use std::sync::Arc;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

#[derive(Clone, Copy, Debug)]
pub enum Tray {
    Open,
    Toggle,
    Next,
    Settings,
    Quit,
}

/// Identifiant, textes anglais, français et espagnol, action.
const ITEMS: [(&str, &str, &str, &str, Tray); 5] = [
    ("open", "Open", "Ouvrir", "Abrir", Tray::Open),
    ("toggle", "Play / Pause", "Lecture / Pause", "Reproducir / Pausa", Tray::Toggle),
    ("next", "Next song", "Titre suivant", "Canción siguiente", Tray::Next),
    ("settings", "Settings", "Réglages", "Ajustes", Tray::Settings),
    ("quit", "Quit CoverDock", "Quitter CoverDock", "Salir de CoverDock", Tray::Quit),
];

/// Le logo clair ou sombre, rangés dans l'exe (voir build.rs).
pub fn logo(night: bool) -> Option<Icon> {
    Icon::from_resource(if night { 1 } else { 2 }, None).ok()
}

/// À garder en vie : l'icône disparaît quand la valeur est lâchée.
pub fn show(night: bool, lang: Lang, send: impl Fn(Tray) + Clone + Send + Sync + 'static) -> Result<TrayIcon, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    for (id, en, fr, es, what) in ITEMS {
        if matches!(what, Tray::Toggle | Tray::Settings | Tray::Quit) {
            menu.append(&PredefinedMenuItem::separator())?;
        }
        menu.append(&MenuItem::with_id(id, lang.pick(en, fr, es), true, None))?;
    }
    let clicked = send.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        if let Some((.., what)) = ITEMS.iter().find(|(id, ..)| e.id() == id) {
            clicked(*what);
        }
    })));
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            send(Tray::Open);
        }
    }));
    Ok(TrayIconBuilder::new()
        .with_icon(logo(night).ok_or("icône absente")?)
        .with_tooltip("CoverDock")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?)
}
