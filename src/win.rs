//! Tout ce qui parle directement à Windows.
use crate::{
    geom::{covers, Rect},
    startup,
};
use std::{ffi::c_void, ptr::null};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HANDLE, HWND, POINT, RECT, WAIT_OBJECT_0},
        Graphics::{
            Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND},
            Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTOPRIMARY},
        },
        System::{
            Registry::*,
            Threading::{CreateEventW, SetEvent, WaitForSingleObject},
        },
        UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn rect(r: RECT) -> Rect {
    Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
}
pub fn hwnd(h: isize) -> HWND {
    h as HWND
}

pub fn alert(text: &str) {
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), w!("CoverDock"), MB_ICONERROR) };
}

pub fn window_rect(h: HWND) -> Rect {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetWindowRect(h, &mut r) };
    rect(r)
}

pub fn cursor_x() -> i32 {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    p.x
}

/// Ce qu'on voit de la barre des tâches.
#[derive(Clone, Copy, PartialEq)]
pub enum Seen {
    Yes,
    /// Masquée automatiquement.
    Away,
    /// Une app en plein écran la couvre.
    Behind(HWND),
    /// Une de nos fenêtres est devant : rien n'a changé.
    Ours,
}

/// La barre des tâches principale et ce qui l'entoure.
pub struct Taskbar {
    pub hwnd: HWND,
    pub rect: Rect,
    /// Bord gauche de la zone de l'horloge.
    pub tray_left: i32,
    pub screen: Rect,
    pub work: Rect,
    pub scale: f64,
}

pub fn taskbar() -> Option<Taskbar> {
    unsafe {
        let h = FindWindowW(w!("Shell_TrayWnd"), null());
        if h.is_null() {
            return None;
        }
        let bar = window_rect(h);
        let tray = FindWindowExW(h, std::ptr::null_mut(), w!("TrayNotifyWnd"), null());
        let tray_left = if tray.is_null() { bar.right() } else { window_rect(tray).x };
        let mut m: MONITORINFO = std::mem::zeroed();
        m.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTOPRIMARY), &mut m);
        let scale = f64::from(GetDpiForWindow(h).max(96)) / 96.0;
        Some(Taskbar { hwnd: h, rect: bar, tray_left, screen: rect(m.rcMonitor), work: rect(m.rcWork), scale })
    }
}

impl Taskbar {
    /// Masquée automatiquement, ou derrière un jeu ou une vidéo en plein écran ?
    pub fn seen(&self, ours: &[HWND]) -> Seen {
        let seen = self.rect.bottom().min(self.screen.bottom()) - self.rect.y.max(self.screen.y);
        unsafe {
            let front = GetForegroundWindow();
            if ours.contains(&front) {
                return Seen::Ours;
            }
            if seen * 2 < self.rect.h {
                return Seen::Away;
            }
            if front.is_null() || front == self.hwnd || !covers(window_rect(front), self.screen) {
                return Seen::Yes;
            }
            let mut name = [0u16; 64];
            let n = GetClassNameW(front, name.as_mut_ptr(), 64).max(0) as usize;
            // Le bureau, le menu Démarrer et la vue des tâches couvrent aussi l'écran.
            if matches!(String::from_utf16_lossy(&name[..n]).as_str(),
                "Progman" | "WorkerW" | "Windows.UI.Core.CoreWindow" | "XamlExplorerHostIslandWindow") {
                Seen::Yes
            } else {
                Seen::Behind(front)
            }
        }
    }
}

pub fn prepare_bar(h: HWND) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize;
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex);
    }
}

/// Pose le lecteur au-dessus de la barre (ou du jeu) et l'y remet si l'autre est passé devant.
pub fn place_bar(h: HWND, under: HWND, r: Rect) {
    unsafe {
        let mut above = GetWindow(under, GW_HWNDPREV);
        let mut on_top = false;
        for _ in 0..500 {
            if above.is_null() || above == h {
                on_top = above == h;
                break;
            }
            above = GetWindow(above, GW_HWNDPREV);
        }
        if !on_top || window_rect(h) != r || IsWindowVisible(h) == 0 {
            SetWindowPos(h, HWND_TOPMOST, r.x, r.y, r.w, r.h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }
}
pub fn hide(h: HWND) {
    unsafe {
        if IsWindowVisible(h) != 0 {
            ShowWindow(h, SW_HIDE);
        }
    }
}
pub fn place_panel(h: HWND, r: Rect) {
    unsafe {
        let round = DWMWCP_ROUND;
        DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE as u32, (&raw const round).cast::<c_void>(), 4);
        // Pas de liseré autour (DWMWA_COLOR_NONE).
        let none = 0xFFFF_FFFEu32;
        DwmSetWindowAttribute(h, DWMWA_BORDER_COLOR as u32, (&raw const none).cast::<c_void>(), 4);
        SetWindowPos(h, HWND_TOPMOST, r.x, r.y, r.w, r.h, SWP_NOACTIVATE);
    }
}
/// Par-dessus un jeu : le panneau reçoit les clics sans que le jeu perde la main.
pub fn set_passive(h: HWND, on: bool) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let bit = WS_EX_NOACTIVATE as isize;
        SetWindowLongPtrW(h, GWL_EXSTYLE, if on { ex | bit } else { ex & !bit });
    }
}
pub fn show_passive(h: HWND) {
    unsafe { ShowWindow(h, SW_SHOWNOACTIVATE) };
}
/// Pour écrire dans la recherche, il faut bien le clavier.
pub fn activate(h: HWND) {
    unsafe { SetForegroundWindow(h) };
}
pub fn foreground() -> HWND {
    unsafe { GetForegroundWindow() }
}

/// Clair ou sombre, pour la barre des tâches (`true`) ou les applications.
pub fn light(taskbar: bool) -> bool {
    let name = wide(if taskbar { "SystemUsesLightTheme" } else { "AppsUseLightTheme" });
    let (mut v, mut n) = (0u32, 4u32);
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), name.as_ptr(),
            RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut v).cast(), &mut n)
    };
    r == ERROR_SUCCESS && v != 0
}

const RUN: windows_sys::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// L'interrupteur du Gestionnaire des tâches, onglet Démarrage.
const APPROVED: windows_sys::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");

/// Ce que Windows lancera à l'ouverture de session, s'il y a quelque chose.
fn startup_line() -> Option<String> {
    let mut text = [0u16; 2048];
    let mut size = size_of_val(&text) as u32;
    let ok = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, w!("CoverDock"), RRF_RT_REG_SZ, std::ptr::null_mut(), text.as_mut_ptr().cast(), &mut size) };
    (ok == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&text[..text.iter().position(|c| *c == 0).unwrap_or(text.len())]))
}
fn startup_switched_off() -> bool {
    let mut b = [0u8; 64];
    let mut size = b.len() as u32;
    let ok = unsafe { RegGetValueW(HKEY_CURRENT_USER, APPROVED, w!("CoverDock"), RRF_RT_REG_BINARY, std::ptr::null_mut(), b.as_mut_ptr().cast(), &mut size) };
    ok == ERROR_SUCCESS && startup::switched_off(&b[..(size as usize).min(b.len())])
}
/// Vrai seulement si Windows va vraiment lancer l'app : le fichier existe et rien ne l'en empêche.
pub fn autostart() -> bool {
    startup_line().is_some_and(|l| startup::program(&l).is_file()) && !startup_switched_off()
}
/// Au lancement : si l'app a changé de place depuis l'activation, Windows suit.
pub fn follow_autostart() {
    if let (Some(line), Ok(exe)) = (startup_line(), std::env::current_exe()) {
        if startup::should_follow(&line, &exe, &std::env::temp_dir()) {
            write_startup(&exe);
        }
    }
}
pub fn ask_autostart(declined: bool) -> bool {
    !startup_switched_off() && std::env::current_exe().is_ok_and(|exe| startup::should_ask(startup_line().as_deref(), declined, &exe, &std::env::temp_dir()))
}
/// Pour le diagnostic, sans le chemin : il contient le nom de la personne.
pub fn autostart_state() -> &'static str {
    match startup_line() {
        None => "off",
        Some(l) if !startup::program(&l).is_file() => "file missing",
        Some(_) if startup_switched_off() => "disabled in Task Manager",
        Some(_) => "on",
    }
}
fn write_startup(exe: &std::path::Path) -> bool {
    let v = wide(&format!("\"{}\"", exe.display()));
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("CoverDock"), REG_SZ, v.as_ptr().cast(), (v.len() * 2) as u32) == ERROR_SUCCESS }
}
pub fn set_autostart(on: bool) -> bool {
    unsafe {
        if !on {
            // Déjà absente : c'est bien ce qui était demandé.
            return matches!(RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("CoverDock")), ERROR_SUCCESS | ERROR_FILE_NOT_FOUND);
        }
        let Ok(exe) = std::env::current_exe() else { return false };
        // Coupée dans le Gestionnaire des tâches : c'est à la personne de la remettre, pas à nous.
        write_startup(&exe) && !startup_switched_off()
    }
}

/// Le canal local de Discord, s'il est ouvert.
pub fn discord_pipe() -> Option<std::fs::File> {
    (0..10).find_map(|i| std::fs::OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{i}")).ok())
}

/// Ouvre une adresse dans le navigateur de la personne.
pub fn open_url(url: &str) {
    unsafe { windows_sys::Win32::UI::Shell::ShellExecuteW(std::ptr::null_mut(), w!("open"), wide(url).as_ptr(), null(), null(), SW_SHOWNORMAL) };
}

/// L'app s'appelait « Lecteur » avant la 0.5 : reprend sa connexion, ses réglages et son démarrage auto.
pub fn from_old_name(dir: &std::path::Path) {
    let old = dir.with_file_name("Lecteur");
    if !dir.exists() && old.exists() && std::fs::rename(&old, dir).is_ok() {
        let _ = std::fs::rename(dir.join("reglages.json"), dir.join("settings.json"));
    }
    if unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Lecteur")) } == ERROR_SUCCESS {
        set_autostart(true);
    }
}

/// Pour n'avoir qu'un seul fichier à télécharger, le chargeur de WebView2 (de Microsoft) est rangé
/// dans l'exe. Il est posé dans le dossier de l'app et chargé avant le premier appel. Voir build.sh.
#[cfg(embed_loader)]
pub fn load_webview2(dir: &std::path::Path) -> std::io::Result<()> {
    const DLL: &[u8] = include_bytes!(env!("COVERDOCK_LOADER"));
    let path = dir.join("WebView2Loader.dll");
    if std::fs::read(&path).ok().as_deref() != Some(DLL) {
        std::fs::write(&path, DLL)?;
    }
    let name = wide(&path.to_string_lossy());
    if unsafe { windows_sys::Win32::System::LibraryLoader::LoadLibraryW(name.as_ptr()) }.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Une seule copie à la fois : relancer l'app ouvre le panneau de celle qui tourne.
/// Le second signal lui demande de se fermer, pour la désinstallation.
pub struct Single {
    open: HANDLE,
    quit: HANDLE,
}
const OPEN: windows_sys::core::PCWSTR = w!("Local\\CoverDockOpen");
const QUIT: windows_sys::core::PCWSTR = w!("Local\\CoverDockQuit");
impl Single {
    /// Rien si une copie tourne déjà.
    fn take() -> Result<Self, HANDLE> {
        unsafe {
            let open = CreateEventW(null(), 0, 0, OPEN);
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return Err(open);
            }
            Ok(Self { open, quit: CreateEventW(null(), 0, 0, QUIT) })
        }
    }
    pub fn new() -> Option<Self> {
        Self::take().map_err(|e| unsafe {
            SetEvent(e);
            CloseHandle(e);
        }).ok()
    }
    /// Attend que l'autre copie ait fini, et que son navigateur se ferme.
    pub fn when_free() -> Option<Self> {
        for _ in 0..150 {
            match Self::take() {
                Ok(s) => {
                    std::thread::sleep(std::time::Duration::from_millis(2500));
                    return Some(s);
                }
                Err(e) => unsafe { CloseHandle(e) },
            };
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        None
    }
    pub fn ask_to_quit() {
        unsafe {
            let e = CreateEventW(null(), 0, 0, QUIT);
            // Personne n'écoute : le signal disparaît avec nous.
            SetEvent(e);
            CloseHandle(e);
        }
    }
    pub fn asked(&self) -> bool {
        unsafe { WaitForSingleObject(self.open, 0) == WAIT_OBJECT_0 }
    }
    pub fn told_to_quit(&self) -> bool {
        unsafe { WaitForSingleObject(self.quit, 0) == WAIT_OBJECT_0 }
    }
}
impl Drop for Single {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.open);
            CloseHandle(self.quit);
        }
    }
}

/// La fiche de CoverDock dans les applications installées de Windows.
const CARD: windows_sys::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\CoverDock");
/// Tenue à jour à chaque lancement : la version et l'emplacement peuvent avoir changé.
/// Pas d'InstallLocation : l'app est souvent sur le Bureau, et des nettoyeurs vident ce dossier.
pub fn list_app(version: &str, author: &str, site: &str) {
    let Ok(exe) = std::env::current_exe() else { return };
    if exe.starts_with(std::env::temp_dir()) {
        return;
    }
    let path = exe.display().to_string();
    let remove = format!("\"{path}\" {}", crate::uninstall::UNINSTALL);
    unsafe {
        for (name, v) in [("DisplayName", "CoverDock"), ("DisplayVersion", version), ("Publisher", author), ("URLInfoAbout", site),
            ("DisplayIcon", &path), ("UninstallString", &remove)] {
            let v = wide(v);
            RegSetKeyValueW(HKEY_CURRENT_USER, CARD, wide(name).as_ptr(), REG_SZ, v.as_ptr().cast(), (v.len() * 2) as u32);
        }
        let one = 1u32;
        for name in [w!("NoModify"), w!("NoRepair")] {
            RegSetKeyValueW(HKEY_CURRENT_USER, CARD, name, REG_DWORD, (&raw const one).cast(), 4);
        }
    }
}
pub fn unlist_app() {
    unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, CARD) };
}

pub fn confirm(text: &str) -> bool {
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), w!("CoverDock"), MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND) == IDYES }
}
pub fn tell(text: &str) {
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), w!("CoverDock"), MB_ICONINFORMATION | MB_SETFOREGROUND) };
}
/// Met un fichier à la corbeille. Vrai s'il n'est plus à sa place.
pub fn recycle(path: &std::path::Path) -> bool {
    use windows_sys::Win32::UI::Shell::{SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW};
    // La liste se termine par deux zéros.
    let mut from = wide(&path.to_string_lossy());
    from.push(0);
    unsafe {
        let mut op: SHFILEOPSTRUCTW = std::mem::zeroed();
        op.wFunc = FO_DELETE;
        op.pFrom = from.as_ptr();
        op.fFlags = (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16;
        SHFileOperationW(&mut op);
    }
    !path.exists()
}

pub const NONE: HWND = std::ptr::null_mut();

/// Le dossier Images de la personne.
pub fn pictures() -> Option<std::path::PathBuf> {
    use windows_sys::Win32::{System::Com::CoTaskMemFree, UI::Shell::{FOLDERID_Pictures, SHGetKnownFolderPath}};
    let mut p = std::ptr::null_mut();
    unsafe {
        let ok = SHGetKnownFolderPath(&FOLDERID_Pictures, 0, std::ptr::null_mut(), &mut p) == 0;
        let path = (ok && !p.is_null()).then(|| String::from_utf16_lossy(std::slice::from_raw_parts(p, (0..).take_while(|i| *p.add(*i) != 0).count())).into());
        CoTaskMemFree(p.cast());
        path
    }
}

/// Lit une page ou un petit fichier en HTTPS. Rien en cas de problème.
pub fn https_get(host: &str, path: &str) -> Option<Vec<u8>> {
    use windows_sys::Win32::Networking::WinHttp::*;
    struct Handle(*mut c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
    let open = |h: *mut c_void| (!h.is_null()).then_some(Handle(h));
    let none = std::ptr::null_mut();
    unsafe {
        let session = open(WinHttpOpen(w!("CoverDock"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        WinHttpSetTimeouts(session.0, 10000, 10000, 10000, 10000);
        let link = open(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let ask = open(WinHttpOpenRequest(link.0, w!("GET"), wide(path).as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE))?;
        if WinHttpSendRequest(ask.0, null(), 0, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(ask.0, none) == 0 {
            return None;
        }
        let (mut code, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(ask.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), (&raw mut code).cast(), &mut size, none.cast());
        if code != 200 {
            return None;
        }
        let (mut out, mut part) = (vec![], [0u8; 8192]);
        loop {
            let mut n = 0;
            if WinHttpReadData(ask.0, part.as_mut_ptr().cast(), part.len() as u32, &mut n) == 0 {
                return None;
            }
            if n == 0 {
                return Some(out);
            }
            out.extend_from_slice(&part[..n as usize]);
            if out.len() > 32 << 20 {
                return None;
            }
        }
    }
}
