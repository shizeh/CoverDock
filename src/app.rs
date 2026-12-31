//! Les trois fenêtres (moteur caché, barre, panneau) et ce qui circule entre elles.
use crate::{
    discord::{self, Song, Want},
    geom::{panel_rect, place, Rect},
    icons,
    keys::{Key, Keys, Said},
    lang::Lang,
    route::{from_engine, from_ui, Action, FromEngine, Ui},
    settings::{Settings, Theme},
    share,
    tray::{self, Tray},
    uninstall, update,
    win::{self, Seen},
};
use serde_json::{json, Value};
use std::{
    borrow::Cow,
    cell::Cell,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{channel, Sender},
        Arc,
    },
    time::{Duration, Instant},
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy},
    platform::windows::{WindowBuilderExtWindows, WindowExtWindows},
    window::{Window, WindowBuilder},
};
use windows_sys::Win32::Foundation::HWND;
use wry::{
    http::{header::CONTENT_TYPE, Response},
    NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows,
};

const SITE: &str = "https://music.apple.com/";
const UI_HOST: &str = "coverdock.localhost";
const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' https: data: blob:";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const TICK: Duration = Duration::from_millis(150);
/// Thème de Windows et démarrage auto : relus de temps en temps, ils changent rarement.
const RECHECK: Duration = Duration::from_secs(2);
/// Sans nouvelles du site après ça : hors ligne, et on recharge.
const PATIENCE: Duration = Duration::from_secs(20);
/// Largeur du lecteur quand il ne reste que la pochette.
const MINI: f64 = 40.0;
/// Affichés dans les réglages.
const AUTHOR: &str = "Baptiste Shizeh";
const LINKS: &[(&str, &str)] = &[("Website", "https://shizeh.com"), ("GitHub", "https://github.com/shizeh/CoverDock")];
/// Numéro de l'app Discord du projet. Vide : chacun met le sien dans les réglages.
const DISCORD_ID: &str = "1586608221789880404";
const BAR_GAP: f64 = 4.0;
const PANEL: (f64, f64, f64) = (360.0, 640.0, 12.0);

enum Msg {
    Ui(String),
    Engine(String),
    Discord(&'static str),
    Tray(Tray),
    Key(Said),
    /// Version plus récente disponible.
    Newer { version: String, direct: bool },
    /// La nouvelle version est posée à côté de l'actuelle, ou pas.
    Fetched(bool),
    /// Pochette d'une image à partager, prête pour le panneau.
    Art(Value),
}
enum Later {
    ClearData,
    LoadSite,
}

struct App {
    engine_win: Window,
    engine: WebView,
    bar_win: Window,
    bar: WebView,
    panel_win: Window,
    panel: WebView,
    settings: Settings,
    path: PathBuf,
    dirty: Option<Instant>,
    keys_at_start: bool,
    look: Value,
    status: Value,
    /// Dernier état et dernières playlists, pour une page qui vient de se charger.
    cache: [Option<Value>; 2],
    open: bool,
    had_focus: bool,
    /// Ouvert par-dessus un jeu, sans lui prendre la main.
    passive: bool,
    closed_at: Option<Instant>,
    grab: Option<i32>,
    /// Position imposée par la souris pendant un glisser.
    held: Option<Rect>,
    busy: icons::Busy,
    /// Posé par-dessus une app en plein écran, avec son propre fond.
    floating: Cell<bool>,
    /// Un jeu ou une vidéo occupe tout l'écran.
    game: Cell<bool>,
    keys: Keys,
    /// Touches prises par un autre logiciel.
    keys_taken: String,
    check_updates: Arc<AtomicBool>,
    newer: String,
    /// Le fichier de la nouvelle version peut être installé d'ici.
    direct: bool,
    updating: bool,
    proxy: EventLoopProxy<Msg>,
    log: Vec<String>,
    discord: Sender<Want>,
    /// « on », « closed », « refused » ou « ».
    discord_says: &'static str,
    heard: bool,
    asked_at: Instant,
    later: Vec<(Instant, Later)>,
    /// Rendu juste avant de laisser la place à une nouvelle version.
    single: Option<win::Single>,
    ticked: Option<Instant>,
    checked: Instant,
}

fn data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("CoverDock")
}

/// Enlève l'app : démarrage, fiche Windows, connexion, réglages, puis le programme, mis à la corbeille.
fn remove(sure: bool) {
    let dir = data_dir();
    let lang = Settings::load(&dir.join("settings.json")).lang;
    if !sure && !win::confirm(lang.pick(
        "Uninstall CoverDock?\n\nThis signs you out and removes your settings. Images you saved stay in Pictures > CoverDock.",
        "Désinstaller CoverDock ?\n\nTu seras déconnecté et tes réglages seront supprimés. Tes images enregistrées restent dans Images > CoverDock.",
        "¿Desinstalar CoverDock?\n\nSe cerrará tu sesión y se borrarán tus ajustes. Las imágenes guardadas siguen en Imágenes > CoverDock.",
    )) {
        return;
    }
    win::Single::ask_to_quit();
    let Some(_single) = win::Single::when_free() else {
        win::tell(lang.pick("CoverDock is still open. Quit it, then try again.", "CoverDock est encore ouvert. Quitte-le, puis réessaie.", "CoverDock sigue abierto. Ciérralo e inténtalo de nuevo."));
        return;
    };
    win::set_autostart(false);
    let clean = uninstall::clean(&dir, 20, Duration::from_millis(1000)).is_ok();
    win::unlist_app();
    let gone = std::env::current_exe().is_ok_and(|exe| win::recycle(&exe));
    win::tell(match (clean, gone) {
        (true, true) => lang.pick("CoverDock has been uninstalled.", "CoverDock est désinstallé.", "CoverDock se ha desinstalado."),
        (true, false) => lang.pick("CoverDock has been uninstalled. You can now delete CoverDock.exe.", "CoverDock est désinstallé. Tu peux maintenant supprimer CoverDock.exe.", "CoverDock se ha desinstalado. Ya puedes borrar CoverDock.exe."),
        (false, _) => lang.pick("CoverDock has been uninstalled, but a folder is still in use. After restarting your PC, delete %LOCALAPPDATA%\\CoverDock.", "CoverDock est désinstallé, mais un dossier est encore utilisé. Après avoir redémarré ton PC, supprime %LOCALAPPDATA%\\CoverDock.", "CoverDock se ha desinstalado, pero una carpeta sigue en uso. Después de reiniciar el PC, borra %LOCALAPPDATA%\\CoverDock."),
    });
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let asked = |name: &str| std::env::args().any(|a| a == name);
    if asked(uninstall::UNINSTALL) {
        remove(asked(uninstall::SURE));
        return Ok(());
    }
    let updated = asked(update::UPDATED);
    let Some(single) = (if updated { win::Single::when_free() } else { win::Single::new() }) else { return Ok(()) };
    if let Ok(exe) = std::env::current_exe() {
        update::tidy(&exe);
    }
    let dir = data_dir();
    win::from_old_name(&dir);
    win::follow_autostart();
    win::list_app(VERSION, AUTHOR, LINKS[1].1);
    std::fs::create_dir_all(&dir)?;
    #[cfg(embed_loader)]
    win::load_webview2(&dir)?;
    let path = dir.join("settings.json");
    let settings = Settings::load(&path);
    let mut lang = settings.lang;

    let events: EventLoop<Msg> = EventLoopBuilder::with_user_event().build();
    let mut context = WebContext::new(Some(dir.join("WebView2")));
    // Identiques pour les trois pages : WebView2 l'exige quand elles partagent un dossier.
    let args = format!(
        "--disable-features=msWebOOUI,msPdfOOUI,CalculateNativeWinOcclusion,IntensiveWakeUpThrottling{} --autoplay-policy=no-user-gesture-required \
         --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows",
        if settings.media_keys { "" } else { ",HardwareMediaKeyHandling" }
    );

    let bar_win = WindowBuilder::new().with_title("CoverDock taskbar").with_visible(false).with_decorations(false).with_transparent(true)
        .with_resizable(false).with_focusable(false).with_focused(false).with_skip_taskbar(true).with_undecorated_shadow(false)
        .with_inner_size(LogicalSize::new(170.0, 48.0)).build(&events)?;
    win::prepare_bar(win::hwnd(bar_win.hwnd()));
    let panel_win = WindowBuilder::new().with_title("CoverDock").with_visible(false).with_decorations(false).with_resizable(false)
        .with_always_on_top(true).with_skip_taskbar(true).with_undecorated_shadow(false).with_background_color((28, 28, 30, 255))
        .with_inner_size(LogicalSize::new(PANEL.0, PANEL.1)).build(&events)?;
    let engine_win = WindowBuilder::new().with_title(sign_in_title(lang)).with_visible(false)
        .with_inner_size(LogicalSize::new(1100.0, 760.0)).build(&events)?;

    let bar = ui_page(&mut context, &bar_win, "bar.html", true, &args, lang, events.create_proxy())?;
    let panel = ui_page(&mut context, &panel_win, "panel.html", false, &args, lang, events.create_proxy())?;
    let start = json!({ "volume": settings.volume, "last": settings.last });
    let proxy = events.create_proxy();
    let engine = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(SITE)
        .with_devtools(false)
        .with_additional_browser_args(&args)
        .with_initialization_script(format!("window.__coverdockStart={start};\n{}", include_str!("../ui/engine.js")))
        .with_navigation_handler(|url| url == "about:blank" || apple(&url))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Allow)
        .with_ipc_handler(move |r| {
            if r.uri().host() == Some("music.apple.com") {
                let _ = proxy.send_event(Msg::Engine(r.into_body()));
            }
        })
        .build(&engine_win)?;

    let (discord, wants) = channel();
    let proxy = events.create_proxy();
    std::thread::spawn(move || discord::run(&wants, win::discord_pipe, |s| drop(proxy.send_event(Msg::Discord(s)))));
    let proxy = events.create_proxy();
    let keys = Keys::start(move |s| drop(proxy.send_event(Msg::Key(s))));
    keys.set(settings.shortcuts);
    let check_updates = Arc::new(AtomicBool::new(settings.updates));
    let (proxy, allowed) = (events.create_proxy(), check_updates.clone());
    std::thread::spawn(move || {
        // Pas au lancement : la musique d'abord. Puis une fois par jour.
        std::thread::sleep(Duration::from_secs(45));
        loop {
            if allowed.load(Ordering::Relaxed) {
                let answer = win::https_get(update::HOST, update::PATH).map(|a| String::from_utf8_lossy(&a).into_owned()).unwrap_or_default();
                if let Some(version) = update::newer(&answer, VERSION) {
                    let _ = proxy.send_event(Msg::Newer { version, direct: update::file(&answer, VERSION).is_some() });
                }
            }
            std::thread::sleep(Duration::from_secs(24 * 3600));
        }
    });
    let mut app = App {
        discord, discord_says: "",
        engine_win, engine, bar_win, bar, panel_win, panel,
        keys_at_start: settings.media_keys,
        settings, path, dirty: None, look: Value::Null,
        status: json!({ "t": "status", "s": "loading" }),
        cache: [None, None],
        open: false, had_focus: false, closed_at: None, grab: None, held: None, busy: icons::watch(), floating: Cell::new(false), game: Cell::new(false), keys, keys_taken: String::new(), check_updates, newer: String::new(), direct: false, updating: false, passive: false, proxy: events.create_proxy(), log: vec![],
        heard: false, asked_at: Instant::now(), later: vec![], single: Some(single),
        ticked: None, checked: Instant::now(),
    };
    let proxy = events.create_proxy();
    // Sans icône (rare), l'app marche quand même : la barre et ses réglages suffisent.
    let send = move |t| drop(proxy.send_event(Msg::Tray(t)));
    // Fermé, le panneau ne dessine rien.
    let _ = app.panel.set_visible(false);
    let mut tray = tray::show(app.settings.night_logo, lang, send.clone()).ok();
    let mut tray_asked = Instant::now();
    let mut night = app.settings.night_logo;
    app.tick();
    events.run(move |event, _, flow| {
        let _keep = &context;
        let mut quit = false;
        match event {
            Event::UserEvent(Msg::Ui(m)) => quit = app.from_ui(&m),
            Event::UserEvent(Msg::Engine(m)) => app.from_engine(&m),
            Event::UserEvent(Msg::Tray(t)) => match t {
                Tray::Quit => quit = app.from_ui(r#"{"t":"quit"}"#),
                Tray::Settings => app.open_panel(true),
                Tray::Toggle => app.tell_engine(&json!({ "t": "toggle" })),
                Tray::Next => app.tell_engine(&json!({ "t": "next" })),
                // Le clic vient lui-même de fermer le panneau : ne pas le rouvrir aussitôt.
                Tray::Open if app.closed_at.is_some_and(|c| c.elapsed() < Duration::from_millis(400)) => {}
                Tray::Open if app.open => app.close_panel(),
                Tray::Open => app.open_panel(false),
            },
            Event::UserEvent(Msg::Key(Said::Taken(t))) => {
                app.keys_taken = t;
                app.refresh_config();
            }
            Event::UserEvent(Msg::Key(Said::Pressed(k))) => app.key(k),
            Event::UserEvent(Msg::Art(m)) => app.tell_panel(&m),
            Event::UserEvent(Msg::Fetched(ok)) => quit = app.install(ok),
            Event::UserEvent(Msg::Newer { version, direct }) => {
                (app.newer, app.direct) = (version, direct);
                app.refresh_config();
            }
            Event::UserEvent(Msg::Discord(s)) => {
                app.discord_says = s;
                app.refresh_config();
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, window_id, .. } => {
                if window_id == app.engine_win.id() {
                    app.engine_win.set_visible(false);
                } else if window_id == app.panel_win.id() {
                    app.close_panel();
                }
            }
            Event::NewEvents(_) => app.tick(),
            _ => {}
        }
        if app.single.as_ref().is_some_and(win::Single::told_to_quit) {
            quit = true;
        }
        if night != app.settings.night_logo {
            night = app.settings.night_logo;
            if let Some(t) = &tray {
                let _ = t.set_icon(tray::logo(night));
            }
        }
        if lang != app.settings.lang {
            lang = app.settings.lang;
            // Le menu de l'icône est refait : l'ancienne icône part avant que la nouvelle arrive.
            drop(tray.take());
            tray = tray::show(night, lang, send.clone()).ok();
        }
        // Au démarrage de Windows, la zone près de l'horloge peut ne pas être prête : on réessaie.
        if tray.is_none() && tray_asked.elapsed() > Duration::from_secs(3) {
            tray_asked = Instant::now();
            tray = tray::show(night, lang, send.clone()).ok();
        }
        if quit {
            // Retirée avant de partir, sinon elle resterait là jusqu'au passage de la souris.
            drop(tray.take());
            app.save();
        }
        *flow = if quit { ControlFlow::Exit } else { ControlFlow::WaitUntil(Instant::now() + TICK) };
    })
}

/// Télécharge la version la plus récente et la pose à côté, si c'est bien le fichier publié.
fn fetch_update() -> Option<()> {
    let answer = win::https_get(update::HOST, update::PATH)?;
    let file = update::file(&String::from_utf8_lossy(&answer), VERSION)?;
    let bytes = win::https_get(update::DOWNLOADS, &file.path).filter(|b| file.matches(b))?;
    update::put(&std::env::current_exe().ok()?, &bytes).ok()
}

/// Dans Images\CoverDock, sans jamais écraser une image déjà là.
fn save_picture(png: &[u8], name: &str) -> Option<()> {
    let dir = win::pictures()?.join("CoverDock");
    std::fs::create_dir_all(&dir).ok()?;
    let path = (1..1000).map(|n| dir.join(if n == 1 { format!("{name}.png") } else { format!("{name} {n}.png") })).find(|p| !p.exists())?;
    std::fs::write(path, png).ok()
}

fn apple(url: &str) -> bool {
    url.parse::<wry::http::Uri>().is_ok_and(|u| {
        u.scheme_str() == Some("https") && u.host().is_some_and(|h| h == "apple.com" || h.ends_with(".apple.com"))
    })
}

/// `load_url` ne traduit pas l'adresse interne comme le fait la création de la page.
fn ui_url(page: &str, lang: Lang) -> String {
    format!("https://{UI_HOST}/{page}?lang={}", lang.code())
}
fn sign_in_title(lang: Lang) -> &'static str {
    lang.pick("Sign in to Apple Music", "Connexion à Apple Music", "Iniciar sesión en Apple Music")
}
fn address(page: &str, lang: Lang) -> String {
    format!("coverdock://localhost/{page}?lang={}", lang.code())
}

fn ui_page(context: &mut WebContext, window: &Window, page: &str, clear: bool, args: &str, lang: Lang, proxy: EventLoopProxy<Msg>) -> wry::Result<WebView> {
    let mut page_builder = WebViewBuilder::new_with_web_context(context);
    if !clear {
        page_builder = page_builder.with_background_color((28, 28, 30, 255));
    }
    page_builder
        .with_custom_protocol("coverdock".into(), |_, req| {
            let (body, kind): (&'static [u8], _) = match req.uri().path() {
                "/bar.html" => (include_bytes!("../ui/bar.html"), "text/html"),
                "/bar.css" => (include_bytes!("../ui/bar.css"), "text/css"),
                "/bar.js" => (include_bytes!("../ui/bar.js"), "text/javascript"),
                "/panel.html" => (include_bytes!("../ui/panel.html"), "text/html"),
                "/panel.css" => (include_bytes!("../ui/panel.css"), "text/css"),
                "/panel.js" => (include_bytes!("../ui/panel.js"), "text/javascript"),
                "/logo-day.svg" => (include_bytes!("../ui/logo-day.svg"), "image/svg+xml"),
                "/logo-night.svg" => (include_bytes!("../ui/logo-night.svg"), "image/svg+xml"),
                "/i18n.js" => (include_bytes!("../ui/i18n.js"), "text/javascript"),
                "/common.js" => (include_bytes!("../ui/common.js"), "text/javascript"),
                _ => return Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap(),
            };
            Response::builder().header(CONTENT_TYPE, kind).header("Content-Security-Policy", CSP).body(Cow::Borrowed(body)).unwrap()
        })
        .with_https_scheme(true)
        .with_url(address(page, lang))
        .with_transparent(clear)
        .with_devtools(false)
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(false)
        .with_additional_browser_args(args)
        .with_navigation_handler(|url| url.starts_with("coverdock://localhost/") || url.starts_with("https://coverdock.localhost/"))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_ipc_handler(move |r| {
            if r.uri().host() == Some(UI_HOST) {
                let _ = proxy.send_event(Msg::Ui(r.into_body()));
            }
        })
        .build(window)
}

impl App {
    fn h(w: &Window) -> HWND {
        win::hwnd(w.hwnd())
    }
    fn show(&self, m: &Value) {
        let js = format!("window.__on&&__on({m})");
        let _ = self.bar.evaluate_script(&js);
        let _ = self.panel.evaluate_script(&js);
    }
    fn tell_bar(&self, m: &Value) {
        let _ = self.bar.evaluate_script(&format!("window.__on&&__on({m})"));
    }
    fn tell_panel(&self, m: &Value) {
        let _ = self.panel.evaluate_script(&format!("window.__on&&__on({m})"));
    }
    fn tell_engine(&self, m: &Value) {
        let _ = self.engine.evaluate_script(&format!("window.__coverdock&&__coverdock.cmd({m})"));
    }
    fn touch(&mut self) {
        self.dirty.get_or_insert_with(Instant::now);
    }
    fn save(&mut self) {
        if self.dirty.take().is_some() {
            let _ = self.settings.save(&self.path);
        }
    }
    fn set_status(&mut self, s: Value) {
        if s != self.status {
            self.status = s;
            self.show(&self.status);
        }
    }
    fn load_site(&mut self) {
        self.heard = false;
        self.asked_at = Instant::now();
        let _ = self.engine.load_url(SITE);
    }

    fn config(&self) -> Value {
        let s = &self.settings;
        let dark = match s.theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => !win::light(false),
        };
        json!({ "t": "config", "view": s.view, "theme": s.theme, "lang": s.lang, "dark": dark, "taskbarLight": win::light(true),
            "mediaKeys": s.media_keys, "solo": s.solo, "float": s.float, "floating": self.floating.get(), "shortcuts": s.shortcuts, "keysTaken": self.keys_taken, "updates": s.updates, "newer": if s.updates { self.newer.as_str() } else { "" }, "direct": self.direct, "updating": self.updating, "nightLogo": s.night_logo, "version": VERSION, "author": AUTHOR, "links": LINKS.iter().map(|l| l.0).collect::<Vec<_>>(), "look": s.look,
            "discord": s.discord, "discordTold": s.discord_told, "discordId": s.discord_id, "discordAsk": DISCORD_ID.is_empty(), "discordSays": if s.discord { self.discord_says } else { "" }, "keysLater": s.media_keys != self.keys_at_start, "autostart": win::autostart(), "askStartup": win::ask_autostart(s.startup_declined) })
    }
    fn refresh_config(&mut self) {
        let c = self.config();
        if c != self.look {
            self.look = c;
            self.show(&self.look);
        }
    }

    /// Rend vrai s'il faut quitter.
    fn from_ui(&mut self, body: &str) -> bool {
        let ui = match from_ui(body) {
            Some(Action::Engine(m)) => {
                if m["t"] == "volume" {
                    if let Some(v) = m["v"].as_f64() {
                        self.settings.volume = v.clamp(0.0, 1.0);
                        self.touch();
                    }
                }
                self.tell_engine(&m);
                return false;
            }
            Some(Action::Ui(ui)) => ui,
            None => return false,
        };
        match ui {
            Ui::Ready => {
                self.look = self.config();
                self.show(&self.look);
                self.show(&self.status);
                for m in self.cache.iter().flatten() {
                    self.show(m);
                }
                // Rechargée pendant qu'on la regardait (changement de langue) : retour aux réglages.
                if self.open {
                    self.tell_panel(&json!({ "t": "open", "settings": true, "game": self.passive }));
                }
            }
            Ui::TogglePanel if self.open => self.close_panel(),
            Ui::TogglePanel => self.open_panel(false),
            Ui::OpenSettings => self.open_panel(true),
            Ui::ClosePanel => self.close_panel(),
            Ui::DragStart => self.grab = Some(win::cursor_x() - win::window_rect(Self::h(&self.bar_win)).x),
            Ui::Drag => {
                if let (Some(grab), Some(tb)) = (self.grab, win::taskbar()) {
                    let now = win::window_rect(Self::h(&self.bar_win));
                    let x = (win::cursor_x() - grab).min(tb.tray_left - now.w).max(tb.rect.x);
                    self.settings.offset = Some(f64::from(tb.tray_left - x - now.w) / tb.scale);
                    self.held = Some(Rect { x, y: tb.rect.y, w: now.w, h: tb.rect.h });
                    self.close_panel();
                    self.place_bar();
                }
            }
            Ui::DragEnd => {
                // Lâché : il glisse dans l'espace libre le plus proche.
                (self.grab, self.held) = (None, None);
                self.touch();
            }
            Ui::SignIn => {
                self.close_panel();
                self.engine_win.set_visible(true);
                self.engine_win.set_focus();
            }
            Ui::SignOut => {
                let _ = self.engine.load_url("about:blank");
                self.heard = true;
                self.cache = [None, None];
                self.tell_discord();
                self.settings.last = None;
                self.touch();
                self.set_status(json!({ "t": "status", "s": "loading" }));
                let now = Instant::now();
                self.later = vec![(now + Duration::from_millis(500), Later::ClearData), (now + Duration::from_millis(2500), Later::LoadSite)];
            }
            Ui::Reload => {
                self.set_status(json!({ "t": "status", "s": "loading" }));
                self.load_site();
            }
            Ui::Quit => {
                self.touch();
                return true;
            }
            Ui::SetView { v } => self.settings.view = v,
            Ui::SetLang { v } => {
                self.settings.lang = v;
                self.engine_win.set_title(sign_in_title(v));
                // Les pages se rechargent dans la nouvelle langue, puis redemandent l'état (Ready).
                let _ = self.bar.load_url(&ui_url("bar.html", v));
                let _ = self.panel.load_url(&ui_url("panel.html", v));
            }
            Ui::SetTheme { v } => self.settings.theme = v,
            Ui::SetMediaKeys { on } => self.settings.media_keys = on,
            Ui::SetLogo { night } => self.settings.night_logo = night,
            Ui::SetSolo { on } => self.settings.solo = on,
            Ui::SetFloat { on } => self.settings.float = on,
            Ui::SetShortcuts { on } => {
                self.settings.shortcuts = on;
                self.keys.set(on);
            }
            Ui::SetUpdates { on } => {
                self.settings.updates = on;
                self.check_updates.store(on, Ordering::Relaxed);
            }
            Ui::GetUpdate if self.updating => {}
            Ui::GetUpdate if !self.direct => win::open_url(update::PAGE),
            Ui::GetUpdate => {
                self.updating = true;
                self.refresh_config();
                let proxy = self.proxy.clone();
                std::thread::spawn(move || drop(proxy.send_event(Msg::Fetched(fetch_update().is_some()))));
            }
            Ui::Uninstall => {
                let started = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).args([uninstall::UNINSTALL, uninstall::SURE]).spawn());
                if started.is_ok() {
                    // Rien à enregistrer : tout va être effacé.
                    self.dirty = None;
                    return true;
                }
                self.tell_panel(&json!({ "t": "error", "msg": "Couldn’t uninstall. Try again." }));
            }
            Ui::Typing => {
                if self.open && self.passive {
                    let h = Self::h(&self.panel_win);
                    win::set_passive(h, false);
                    win::activate(h);
                    let _ = self.panel.focus();
                }
            }
            Ui::CardArt { url } => {
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    let data = share::artwork(&url).and_then(|(host, path)| win::https_get(host, path)).map(|b| {
                        let kind = if b.starts_with(b"\x89PNG") { "png" } else { "jpeg" };
                        format!("data:image/{kind};base64,{}", share::encode(&b))
                    });
                    let _ = proxy.send_event(Msg::Art(json!({ "t": "cardArt", "url": url, "data": data })));
                });
            }
            Ui::SaveCard { data, name } => {
                let done = share::png(&data).is_some_and(|png| save_picture(&png, &share::file_name(&name)).is_some());
                self.tell_panel(&if done { json!({ "t": "done", "msg": "Saved in Pictures > CoverDock." }) } else { json!({ "t": "error", "msg": "Couldn’t save the image." }) });
            }
            Ui::PostCard { name, artist, link } => {
                win::open_url(&share::post_url(&name, &artist, &link));
                // Le panneau se ferme quand le navigateur s'ouvre : la barre rappelle le geste.
                self.tell_bar(&json!({ "t": "paste" }));
            }
            Ui::SetLook { v } => self.settings.look = v.clean(),
            Ui::DiscordTold => {
                self.settings.discord_told = true;
                self.touch();
                self.refresh_config();
                self.tell_discord();
            }
            Ui::SetDiscord { on, id } => {
                self.settings.discord_told = true;
                self.settings.discord_id = id.chars().filter(char::is_ascii_digit).take(24).collect();
                self.settings.discord = on;
                self.discord_says = "";
                self.tell_discord();
            }
            Ui::OpenLink { n } => {
                if let Some((_, url)) = LINKS.get(n) {
                    win::open_url(url);
                }
            }
            Ui::CopyLog => {
                let head = format!("CoverDock {} · view {:?} · startup {}", VERSION, self.settings.view, win::autostart_state());
                self.tell_panel(&json!({ "t": "log", "text": format!("{head}\n{}", self.log.join("\n")) }));
            }
            Ui::SetAutostart { on } => {
                self.settings.startup_declined = !on;
                if !win::set_autostart(on) {
                    self.tell_panel(&json!({ "t": "error", "msg": "CoverDock is turned off in Task Manager > Startup apps." }));
                    self.look = Value::Null;
                }
            }
        }
        if body.contains("\"set") {
            self.touch();
            self.refresh_config();
        }
        false
    }

    /// Échange les deux versions et lance la nouvelle. Rend vrai s'il faut quitter pour lui laisser la place.
    fn install(&mut self, fetched: bool) -> bool {
        self.save();
        let done = fetched && std::env::current_exe().is_ok_and(|exe| {
            self.single = None;
            update::swap(&exe, || std::process::Command::new(&exe).arg(update::UPDATED).spawn().map(drop)).is_ok()
        });
        if !done {
            if self.single.is_none() {
                self.single = win::Single::new();
            }
            // L'app reste comme elle était : la page de téléchargement prend le relais.
            (self.updating, self.direct) = (false, false);
            self.log.push("update: could not install".into());
            self.refresh_config();
            self.tell_panel(&json!({ "t": "error", "msg": "Couldn’t update. Download the new version from GitHub." }));
        }
        done
    }

    fn key(&mut self, k: Key) {
        match k {
            Key::Panel if self.open => self.close_panel(),
            Key::Panel => self.open_panel(false),
            Key::Next => self.tell_engine(&json!({ "t": "next" })),
            Key::Prev => self.tell_engine(&json!({ "t": "prev" })),
            Key::Toggle => self.tell_engine(&json!({ "t": "toggle" })),
            Key::Favorite => {
                if let Some((id, fav)) = self.cache[0].as_ref().and_then(|s| Some((s["id"].as_str()?, s["fav"].as_bool()?))) {
                    self.tell_engine(&json!({ "t": "favorite", "id": id, "on": !fav }));
                }
            }
        }
    }

    fn from_engine(&mut self, body: &str) {
        match from_engine(body) {
            Some(FromEngine::Hello) => self.heard = true,
            Some(FromEngine::Status(s)) => {
                if s["s"] == "ready" {
                    self.engine_win.set_visible(false);
                    self.tell_engine(&json!({ "t": "volume", "v": self.settings.volume }));
                }
                self.set_status(s);
            }
            Some(FromEngine::Log(m)) => {
                if self.log.len() >= 200 {
                    self.log.remove(0);
                }
                self.log.push(m);
            }
            Some(FromEngine::Last(p)) => {
                self.settings.last = Some(p);
                self.touch();
            }
            Some(FromEngine::Show(m)) => {
                // Fermé, le panneau n'a pas besoin de suivre : il reçoit le dernier état en s'ouvrant.
                if self.open || m["t"] != "state" {
                    self.show(&m);
                } else {
                    self.tell_bar(&m);
                }
                match m["t"].as_str() {
                    Some("state") => {
                        self.cache[0] = Some(m);
                        self.tell_discord();
                    }
                    Some("playlists") => self.cache[1] = Some(m),
                    _ => {}
                }
            }
            None => {}
        }
    }

    fn tell_discord(&self) {
        let s = &self.settings;
        let id = if s.discord_id.is_empty() { DISCORD_ID } else { &s.discord_id };
        let song = self.cache[0].as_ref().and_then(Song::from_state);
        let _ = self.discord.send(if s.discord && s.discord_told { Want { id: id.into(), song } } else { Want::default() });
    }
    fn place_bar(&self) -> Option<Rect> {
        let mut tb = win::taskbar()?;
        let (full, mini) = (px(self.settings.look.bar_width(), tb.scale), px(MINI, tb.scale));
        // Rien à écouter ou à signaler : juste la pochette.
        let idle = self.status["s"] == "ready" && !self.cache[0].as_ref().is_some_and(|s| s["active"] == true);
        let widths: &[i32] = if self.settings.solo || idle { &[mini] } else { &[full, mini] };
        let h = Self::h(&self.bar_win);
        let seen = tb.seen(&[h, Self::h(&self.panel_win), Self::h(&self.engine_win)]);
        let covered = matches!(seen, Seen::Away | Seen::Behind(_)) || seen == Seen::Ours && self.floating.get();
        self.game.set(matches!(seen, Seen::Behind(_)) || seen == Seen::Ours && self.game.get());
        self.floating.set(covered && self.settings.float);
        if self.floating.get() && tb.rect.y > tb.screen.y {
            // Barre masquée automatiquement : on se pose là où elle apparaîtrait.
            tb.rect.y = tb.rect.y.min(tb.screen.bottom() - tb.rect.h);
        }
        let r = self.held.unwrap_or_else(|| {
            let right = self.settings.offset.map_or(tb.rect.x, |o| tb.tray_left - px(o, tb.scale));
            place(tb.rect, tb.tray_left, right, widths, &self.busy.lock().unwrap(), px(BAR_GAP, tb.scale))
        });
        if !covered || self.floating.get() {
            win::place_bar(h, if let Seen::Behind(game) = seen { game } else { tb.hwnd }, r);
        } else {
            win::hide(h);
        }
        Some(r)
    }
    fn open_panel(&mut self, settings: bool) {
        let (Some(tb), Some(bar)) = (win::taskbar(), self.place_bar()) else { return };
        let (w, h, gap) = PANEL;
        win::place_panel(Self::h(&self.panel_win), panel_rect(bar, tb.work, px(w, tb.scale), px(h, tb.scale), px(gap, tb.scale)));
        self.refresh_config();
        if let Some(m) = &self.cache[0] {
            self.tell_panel(m);
        }
        self.passive = self.game.get();
        self.tell_panel(&json!({ "t": "open", "settings": settings, "game": self.passive }));
        let _ = self.panel.set_visible(true);
        let panel = Self::h(&self.panel_win);
        win::set_passive(panel, self.passive);
        if self.passive {
            // Un jeu en plein écran se réduirait s'il perdait la main.
            win::show_passive(panel);
        } else {
            self.panel_win.set_visible(true);
            self.panel_win.set_focus();
            let _ = self.panel.focus();
        }
        if !self.open {
            self.had_focus = false;
        }
        self.open = true;
    }
    fn close_panel(&mut self) {
        if self.open {
            self.open = false;
            self.closed_at = Some(Instant::now());
            self.tell_panel(&json!({ "t": "hidden" }));
            self.panel_win.set_visible(false);
            // Montré sans passer par tao, il ne le sait pas visible.
            win::hide(Self::h(&self.panel_win));
            let _ = self.panel.set_visible(false);
        }
    }

    fn tick(&mut self) {
        // Appelé à chaque message : inutile de tout revérifier plus souvent que ça.
        if self.ticked.is_some_and(|t| t.elapsed() < TICK * 2 / 3) {
            return;
        }
        self.ticked = Some(Instant::now());
        let floated = self.floating.get();
        self.place_bar();
        if floated != self.floating.get() {
            self.refresh_config();
        }
        if self.single.as_ref().is_some_and(win::Single::asked) {
            self.open_panel(false);
        }
        if self.open {
            // Un clic ailleurs ferme le panneau ; un clic sur la barre a sa propre action.
            let front = win::foreground();
            if front == Self::h(&self.panel_win) {
                self.had_focus = true;
            } else if self.passive {
                // Retour au jeu après la recherche : le panneau reste. Jeu quitté : il se ferme.
                if self.had_focus {
                    self.had_focus = false;
                    win::set_passive(Self::h(&self.panel_win), true);
                }
                if !self.game.get() {
                    self.close_panel();
                }
            } else if self.had_focus && front != Self::h(&self.bar_win) {
                self.close_panel();
            }
        }
        if self.checked.elapsed() > RECHECK {
            self.checked = Instant::now();
            self.refresh_config();
        }
        if self.dirty.is_some_and(|t| t.elapsed() > Duration::from_secs(1)) && self.grab.is_none() {
            self.save();
        }
        let now = Instant::now();
        while let Some(i) = self.later.iter().position(|(t, _)| *t <= now) {
            match self.later.remove(i).1 {
                Later::ClearData => drop(self.engine.clear_all_browsing_data()),
                Later::LoadSite => self.load_site(),
            }
        }
        if !self.heard && self.asked_at.elapsed() > PATIENCE {
            self.set_status(json!({ "t": "status", "s": "offline" }));
            self.load_site();
        }
    }
}

fn px(v: f64, scale: f64) -> i32 {
    (v * scale).round() as i32
}
