//! The desktop's own shell for the player setup (docs/RELEASE.md, docs/LINUX.md; this build's
//! own feature): the file window that chooses the ISO, the shortcuts and the folders they go in,
//! showing a file in the file manager, opening a web page, and the window's icon (this build's
//! own art, drawn by build.rs). On Windows these are Windows' shell objects; on Linux the file
//! window is zenity's or kdialog's (the Setup screen also takes a dropped file), the shortcuts
//! are `.desktop` files, and folders and pages open with xdg-open.

use std::path::{Path, PathBuf};

/// The shortcuts' name (a `.lnk` file of this name on the Desktop and in the Start Menu; the
/// Linux shortcuts' Name).
pub const SHORTCUT_NAME: &str = "neo-rs - The Darkest Faerie";

/// The shortcut's description.
const SHORTCUT_TEXT: &str = "Neopets: The Darkest Faerie, played from your own disc image (neo-rs)";

/// What the desktop calls its program menu (the Setup screen's second shortcut).
pub const MENU_NAME: &str = if cfg!(windows) { "Start Menu" } else { "App menu" };

/// What the desktop calls its file manager, for the game's own words.
pub const FILE_MANAGER: &str = if cfg!(windows) { "File Explorer" } else { "the file manager" };

/// The Linux window's name (X11's WM_CLASS, Wayland's app id), which the shortcut's
/// StartupWMClass matches so the desktop shows its icon for the window.
pub const APP_ID: &str = "neo-rs";

#[cfg(windows)]
mod imp {
    use std::path::{Path, PathBuf};
    use windows::Win32::Foundation::{ERROR_CANCELLED, HINSTANCE, HWND, LPARAM, WPARAM};
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog, IShellItem, IShellLinkW, KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderPath, SIGDN_FILESYSPATH, ShellLink};
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, PostMessageW, SM_CXICON, SM_CXSMICON, WM_SETICON};
    use windows::core::{HRESULT, HSTRING, Interface, PCWSTR, w};

    /// COM on this thread while it lives (the calls below run on a thread of their own).
    struct Com(bool);
    impl Com {
        fn new() -> Self {
            Com(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok())
        }
    }
    impl Drop for Com {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    /// The file window: `kind` names the files shown (with `spec`, their pattern), `title` heads it.
    pub fn pick_file(start: Option<&Path>, kind: &str, spec: &str, title: &str) -> Result<Option<PathBuf>, String> {
        let _com = Com::new();
        let (kind, spec, title) = (HSTRING::from(kind), HSTRING::from(spec), HSTRING::from(title));
        unsafe {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).map_err(|e| e.to_string())?;
            let filters = [
                COMDLG_FILTERSPEC { pszName: PCWSTR(kind.as_ptr()), pszSpec: PCWSTR(spec.as_ptr()) },
                COMDLG_FILTERSPEC { pszName: w!("All files (*.*)"), pszSpec: w!("*.*") },
            ];
            dialog.SetFileTypes(&filters).map_err(|e| e.to_string())?;
            let _ = dialog.SetTitle(&title);
            if let Ok(o) = dialog.GetOptions() {
                let _ = dialog.SetOptions(o | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
            }
            if let Some(dir) = start.filter(|d| d.is_dir()) {
                if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(dir.as_os_str()), None) {
                    let _ = dialog.SetFolder(&item);
                }
            }
            match dialog.Show(None) {
                Ok(()) => {}
                Err(e) if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => return Ok(None),
                Err(e) => return Err(e.to_string()),
            }
            let item = dialog.GetResult().map_err(|e| e.to_string())?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH).map_err(|e| e.to_string())?;
            let path = name.to_string().map_err(|e| e.to_string());
            CoTaskMemFree(Some(name.0 as *const _));
            path.map(|p| Some(PathBuf::from(p)))
        }
    }

    fn known_folder(id: &windows::core::GUID) -> Result<PathBuf, String> {
        unsafe {
            let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).map_err(|e| e.to_string())?;
            let s = p.to_string().map_err(|e| e.to_string());
            CoTaskMemFree(Some(p.0 as *const _));
            s.map(PathBuf::from)
        }
    }

    pub fn desktop() -> Result<PathBuf, String> {
        known_folder(&FOLDERID_Desktop)
    }

    pub fn start_menu() -> Result<PathBuf, String> {
        known_folder(&FOLDERID_Programs)
    }

    pub fn make_shortcut(at: &Path, exe: &Path, folder: &Path, description: &str) -> Result<(), String> {
        let _com = Com::new();
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(|e| e.to_string())?;
            link.SetPath(&HSTRING::from(exe.as_os_str())).map_err(|e| e.to_string())?;
            link.SetWorkingDirectory(&HSTRING::from(folder.as_os_str())).map_err(|e| e.to_string())?;
            link.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0).map_err(|e| e.to_string())?;
            let _ = link.SetDescription(&HSTRING::from(description));
            let file: IPersistFile = link.cast().map_err(|e| e.to_string())?;
            file.Save(&HSTRING::from(at.as_os_str()), true).map_err(|e| e.to_string())
        }
    }

    pub fn set_window_icon(hwnd: isize) {
        unsafe {
            let Ok(module) = GetModuleHandleW(PCWSTR::null()) else { return };
            let hwnd = HWND(hwnd as *mut _);
            for (which, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
                let size = GetSystemMetrics(metric);
                // Resource 1: the icon build.rs puts into the exe.
                if let Ok(icon) = LoadImageW(Some(HINSTANCE(module.0)), PCWSTR(1 as *const u16), IMAGE_ICON, size, size, LR_DEFAULTCOLOR) {
                    let _ = PostMessageW(Some(hwnd), WM_SETICON, WPARAM(which as usize), LPARAM(icon.0 as isize));
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// The desktop's file window: zenity's (GNOME, SteamOS), else kdialog's (KDE). `patterns`
    /// are the files shown (as `*.iso`); `drop` says what to do when neither is there.
    pub fn pick_file(start: Option<&Path>, kind: &str, patterns: &[&str], title: &str, drop: &str) -> Result<Option<PathBuf>, String> {
        let start = start.filter(|d| d.is_dir()).map(Path::to_path_buf).or_else(|| super::home().ok());
        // Linux file names keep their case: `*.iso` and `*.ISO` both.
        let globs: Vec<String> = patterns.iter().flat_map(|p| [p.to_string(), p.to_uppercase()]).collect();
        let mut zenity = Command::new("zenity");
        zenity.arg("--file-selection").arg(format!("--title={title}")).arg(format!("--file-filter={kind} | {}", globs.join(" "))).arg("--file-filter=All files | *");
        if let Some(d) = &start {
            zenity.arg(format!("--filename={}/", d.display()));
        }
        let ran = match zenity.output() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut kdialog = Command::new("kdialog");
                kdialog.arg("--title").arg(title).arg("--getopenfilename").arg(start.unwrap_or_else(|| PathBuf::from("."))).arg(format!("{}|{kind}", globs.join(" ")));
                kdialog.output()
            }
            r => r,
        };
        match ran {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(format!("this computer has no file window for games (zenity or kdialog); {drop}")),
            Err(e) => Err(e.to_string()),
            Ok(o) if o.status.success() => {
                let path = String::from_utf8_lossy(&o.stdout).trim_end_matches(['\n', '\r']).to_string();
                Ok((!path.is_empty()).then(|| PathBuf::from(path)))
            }
            // 1: closed without a file.
            Ok(o) if o.status.code() == Some(1) => Ok(None),
            Ok(o) => Err(format!("{} ({})", String::from_utf8_lossy(&o.stderr).trim(), o.status)),
        }
    }

    pub fn desktop() -> Result<PathBuf, String> {
        let home = super::home()?;
        let config = super::xdg_dir("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let named = std::fs::read_to_string(config.join("user-dirs.dirs")).ok().and_then(|t| super::user_dir(&t, "XDG_DESKTOP_DIR", &home));
        let d = named.unwrap_or_else(|| home.join("Desktop"));
        if d.is_dir() { Ok(d) } else { Err(format!("there is no Desktop folder ({})", d.display())) }
    }

    pub fn start_menu() -> Result<PathBuf, String> {
        let d = super::data_home()?.join("applications");
        std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        Ok(d)
    }

    /// The icon as a PNG where the desktop looks for programs' icons (the user's own hicolor
    /// theme), for the shortcuts. Returns its path.
    #[cfg(target_os = "linux")]
    fn icon_file() -> Result<PathBuf, String> {
        const SIZE: u32 = 256;
        const BGRA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/neo-rs-256.bgra"));
        let rgba: Vec<u8> = BGRA.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
        let dir = super::data_home()?.join("icons").join("hicolor").join(format!("{SIZE}x{SIZE}")).join("apps");
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let at = dir.join(format!("{}.png", super::APP_ID));
        std::fs::write(&at, super::png(SIZE, SIZE, &rgba)).map_err(|e| format!("{}: {e}", at.display()))?;
        Ok(at)
    }

    #[cfg(not(target_os = "linux"))]
    fn icon_file() -> Result<PathBuf, String> {
        Err("no icon here".into())
    }

    pub fn make_shortcut(at: &Path, exe: &Path, folder: &Path, description: &str) -> Result<(), String> {
        let icon = icon_file().map(|p| p.display().to_string()).unwrap_or_default();
        let text = super::desktop_entry(super::SHORTCUT_NAME, description, exe, folder, &icon);
        std::fs::write(at, text).map_err(|e| e.to_string())?;
        // A launcher on the Desktop must be executable, and GNOME also asks for it to be marked
        // trusted (where gio is there; nothing is lost without it).
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
        }
        let _ = Command::new("gio").arg("set").arg(at).args(["metadata::trusted", "true"]).output();
        Ok(())
    }

    /// The file manager showing `file` chosen (the freedesktop FileManager1 call, which Nautilus,
    /// Dolphin, Nemo and others answer), else its folder opened. Runs on a thread of its own.
    pub fn reveal(file: PathBuf) {
        std::thread::spawn(move || {
            let shown = Command::new("dbus-send")
                .args(["--session", "--print-reply", "--dest=org.freedesktop.FileManager1", "--type=method_call", "/org/freedesktop/FileManager1", "org.freedesktop.FileManager1.ShowItems"])
                .arg(format!("array:string:{}", super::file_uri(&file)))
                .arg("string:")
                .output()
                .is_ok_and(|o| o.status.success());
            if !shown {
                open(file.parent().unwrap_or(Path::new(".")).as_os_str());
            }
        });
    }

    /// A folder or web page opened by the desktop's own program for it (xdg-open, waited for on
    /// a thread of its own so it leaves no finished process behind).
    pub fn open(what: &std::ffi::OsStr) {
        let what = what.to_os_string();
        std::thread::spawn(move || match Command::new("xdg-open").arg(&what).status() {
            Ok(s) if s.success() => {}
            Ok(s) => bevy::log::error!("Could not open {}: xdg-open {s}", what.to_string_lossy()),
            Err(e) => bevy::log::error!("Could not open {}: {e}", what.to_string_lossy()),
        });
    }
}

/// The file window for an ISO (opened in `start` when given): the file chosen, None when it is
/// closed without one. It blocks until closed, so it runs on a thread of its own.
pub fn pick_iso(start: Option<&Path>) -> Result<Option<PathBuf>, String> {
    #[cfg(windows)]
    {
        imp::pick_file(start, "Disc images (*.iso)", "*.iso", "Choose your Neopets: The Darkest Faerie disc image")
    }
    #[cfg(not(windows))]
    {
        imp::pick_file(start, "Disc images", &["*.iso"], "Choose your Neopets: The Darkest Faerie disc image", "drop the ISO onto the window instead.")
    }
}

/// The file window for a PS2 memory card (the export's card; export_save.rs), like `pick_iso`.
pub fn pick_card(start: Option<&Path>) -> Result<Option<PathBuf>, String> {
    #[cfg(windows)]
    {
        imp::pick_file(start, "PS2 memory cards (*.ps2)", "*.ps2", "Choose the PS2 memory card to put your saves on")
    }
    #[cfg(not(windows))]
    {
        imp::pick_file(start, "PS2 memory cards", &["*.ps2"], "Choose the PS2 memory card to put your saves on", "drop the card onto the window instead.")
    }
}

/// Where the shortcuts go: the Desktop, and the Start Menu's Programs folder (Linux: the user's
/// applications folder, which the desktop's program menu lists).
pub fn shortcut_folders() -> [Result<PathBuf, String>; 2] {
    [imp::desktop(), imp::start_menu()]
}

/// A shortcut in `dir` to `exe`, started in `folder` (the game's own, so it finds its saves),
/// with the game's icon; one already there is replaced. Windows: `SHORTCUT_NAME.lnk`; Linux:
/// `neo-rs.desktop`.
pub fn make_shortcut(dir: &Path, exe: &Path, folder: &Path) -> Result<PathBuf, String> {
    let at = if cfg!(windows) { dir.join(format!("{SHORTCUT_NAME}.lnk")) } else { dir.join(format!("{APP_ID}.desktop")) };
    imp::make_shortcut(&at, exe, folder, SHORTCUT_TEXT)?;
    Ok(at)
}

/// A file shown chosen in the file manager (File Explorer on Windows).
pub fn reveal(file: &Path) {
    let full = std::env::current_dir().map(|d| d.join(file)).unwrap_or_else(|_| file.to_path_buf());
    #[cfg(windows)]
    {
        let shown = full.display().to_string().replace('/', "\\");
        if let Err(e) = std::process::Command::new("explorer").arg(format!("/select,{shown}")).spawn() {
            bevy::log::error!("Could not show {shown}: {e}");
        }
    }
    #[cfg(not(windows))]
    imp::reveal(full);
}

/// A folder or web page opened by the desktop (File Explorer or the web browser on Windows).
pub fn open(what: &std::ffi::OsStr) {
    #[cfg(windows)]
    {
        if let Err(e) = std::process::Command::new("explorer").arg(what).spawn() {
            bevy::log::error!("Could not open {}: {e}", what.to_string_lossy());
        }
    }
    #[cfg(not(windows))]
    imp::open(what);
}

/// The game window takes the exe's icon (winit gives its windows none) once it exists. On Linux
/// the desktop takes the icon from the shortcut that matches the window's name (`APP_ID`).
pub fn window_icon(windows: bevy::prelude::Query<&bevy::window::RawHandleWrapper, bevy::prelude::Added<bevy::window::RawHandleWrapper>>) {
    for w in &windows {
        #[cfg(windows)]
        if let raw_window_handle::RawWindowHandle::Win32(h) = w.get_window_handle() {
            imp::set_window_icon(h.hwnd.get());
        }
        #[cfg(not(windows))]
        let _ = w;
    }
}

/// The window's name off Windows (`APP_ID`); Windows keeps winit's own window class.
pub fn window_name() -> Option<String> {
    (!cfg!(windows)).then(|| APP_ID.to_string())
}

/// The player's home folder (Linux).
#[cfg_attr(windows, allow(dead_code))]
fn home() -> Result<PathBuf, String> {
    crate::envs::var_os("HOME").map(PathBuf::from).filter(|h| h.is_absolute()).ok_or_else(|| "HOME is not set".to_string())
}

/// An XDG base folder from its variable, when set to a full path.
#[cfg_attr(windows, allow(dead_code))]
fn xdg_dir(var: &str) -> Option<PathBuf> {
    crate::envs::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// Where programs keep the user's data ($XDG_DATA_HOME, else ~/.local/share).
#[cfg_attr(windows, allow(dead_code))]
fn data_home() -> Result<PathBuf, String> {
    match xdg_dir("XDG_DATA_HOME") {
        Some(d) => Ok(d),
        None => Ok(home()?.join(".local").join("share")),
    }
}

/// A folder named in user-dirs.dirs (`XDG_DESKTOP_DIR="$HOME/Desktop"`), when it is there.
#[cfg_attr(windows, allow(dead_code))]
fn user_dir(text: &str, key: &str, home: &Path) -> Option<PathBuf> {
    let line = text.lines().map(str::trim).find(|l| !l.starts_with('#') && l.split('=').next() == Some(key))?;
    let value = line.split_once('=')?.1.trim().trim_matches('"');
    if let Some(rest) = value.strip_prefix("$HOME") {
        let rest = rest.trim_start_matches('/');
        return Some(if rest.is_empty() { home.to_path_buf() } else { home.join(rest) });
    }
    value.starts_with('/').then(|| PathBuf::from(value))
}

/// A `.desktop` file's string value: backslashes, and line breaks, escaped.
#[cfg_attr(windows, allow(dead_code))]
fn entry_value(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")
}

/// A program's path as a `.desktop` file's Exec: quoted, with the characters quoting keeps
/// escaped, `%` doubled, then escaped as a string value.
#[cfg_attr(windows, allow(dead_code))]
fn exec_value(exe: &Path) -> String {
    let mut q = String::from("\"");
    for c in exe.display().to_string().chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                q.push('\\');
                q.push(c);
            }
            '%' => q.push_str("%%"),
            _ => q.push(c),
        }
    }
    q.push('"');
    entry_value(&q)
}

/// The Linux shortcut: a freedesktop `.desktop` launcher for `exe`, started in `folder`.
#[cfg_attr(windows, allow(dead_code))]
fn desktop_entry(name: &str, comment: &str, exe: &Path, folder: &Path, icon: &str) -> String {
    let mut t = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName={}\nComment={}\nExec={}\nPath={}\nTerminal=false\nCategories=Game;\nStartupWMClass={APP_ID}\n",
        entry_value(name),
        entry_value(comment),
        exec_value(exe),
        entry_value(&folder.display().to_string()),
    );
    if !icon.is_empty() {
        t.push_str(&format!("Icon={}\n", entry_value(icon)));
    }
    t
}

/// A file's `file://` address, its bytes outside the plain ones %-escaped.
#[cfg_attr(windows, allow(dead_code))]
fn file_uri(path: &Path) -> String {
    let mut s = String::from("file://");
    for b in path.display().to_string().bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

/// A PNG of `rgba` (straight alpha, rows from the top), its picture data in stored (not
/// compressed) deflate blocks: small enough for the icon, and needs no compressor.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let row = width as usize * 4;
    let mut raw = Vec::with_capacity((row + 1) * height as usize);
    for r in rgba.chunks_exact(row).take(height as usize) {
        raw.push(0);
        raw.extend_from_slice(r);
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(0xFFFF).collect();
    for (i, b) in blocks.iter().enumerate() {
        z.push(u8::from(i + 1 == blocks.len()));
        z.extend((b.len() as u16).to_le_bytes());
        z.extend((!(b.len() as u16)).to_le_bytes());
        z.extend_from_slice(b);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        out.extend((data.len() as u32).to_be_bytes());
        let mut c = kind.to_vec();
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend(crate::report_send::crc32(&c).to_be_bytes());
    };
    let mut head = Vec::new();
    head.extend(width.to_be_bytes());
    head.extend(height.to_be_bytes());
    head.extend([8, 6, 0, 0, 0]);
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_dirs_desktop() {
        let home = Path::new("/home/p");
        let text = "# comment\nXDG_DOWNLOAD_DIR=\"$HOME/Downloads\"\nXDG_DESKTOP_DIR=\"$HOME/Schreibtisch\"\n";
        assert_eq!(user_dir(text, "XDG_DESKTOP_DIR", home), Some(PathBuf::from("/home/p/Schreibtisch")));
        assert_eq!(user_dir("XDG_DESKTOP_DIR=\"/data/desk\"", "XDG_DESKTOP_DIR", home), Some(PathBuf::from("/data/desk")));
        assert_eq!(user_dir("XDG_DESKTOP_DIR=\"$HOME/\"", "XDG_DESKTOP_DIR", home), Some(PathBuf::from("/home/p")));
        assert_eq!(user_dir("XDG_DESKTOP_DIR=\"relative\"", "XDG_DESKTOP_DIR", home), None);
        assert_eq!(user_dir(text, "XDG_MUSIC_DIR", home), None);
    }

    #[test]
    fn desktop_entry_quotes_the_program() {
        let t = desktop_entry("neo-rs - The Darkest Faerie", "c", Path::new("/home/p/My Games/100% $neo/neopets-app"), Path::new("/home/p/My Games"), "/i.png");
        assert!(t.starts_with("[Desktop Entry]\nType=Application\n"));
        assert!(t.contains("\nExec=\"/home/p/My Games/100%% \\\\$neo/neopets-app\"\n"), "{t}");
        assert!(t.contains("\nPath=/home/p/My Games\n"));
        assert!(t.contains("\nIcon=/i.png\n"));
        assert!(t.contains("\nStartupWMClass=neo-rs\n"));
    }

    #[test]
    fn file_uri_escapes() {
        assert_eq!(file_uri(Path::new("/home/p/My Games/a#1.zip")), "file:///home/p/My%20Games/a%231.zip");
    }

    #[test]
    fn png_layout() {
        let p = png(2, 1, &[255, 0, 0, 255, 0, 0, 255, 128]);
        assert_eq!(&p[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&p[12..16], b"IHDR");
        assert_eq!(&p[16..24], &[0, 0, 0, 2, 0, 0, 0, 1]);
        // IDAT: zlib header, one final stored block of 9 bytes (filter byte and two pixels).
        let idat = &p[33..];
        assert_eq!(&idat[4..8], b"IDAT");
        assert_eq!(&idat[8..15], &[0x78, 0x01, 1, 9, 0, 0xF6, 0xFF]);
        assert_eq!(&idat[15..24], &[0, 255, 0, 0, 255, 0, 0, 255, 128]);
        assert!(p.ends_with(&[0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82]));
    }

    /// A real PNG reader (Bevy's, through the image crate) reads the picture back unchanged,
    /// across more than one stored block (300 x 300 x 4 is past 65535 bytes).
    #[test]
    fn png_reads_back() {
        use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};
        let (w, h) = (300u32, 300u32);
        let rgba: Vec<u8> = (0..w * h * 4).map(|i| (i * 7 % 256) as u8).collect();
        let img = Image::from_buffer(&png(w, h, &rgba), ImageType::Extension("png"), CompressedImageFormats::NONE, false, ImageSampler::Default, bevy::asset::RenderAssetUsages::default()).expect("the PNG reads");
        assert_eq!((img.width(), img.height()), (w, h));
        assert_eq!(img.data.as_deref(), Some(rgba.as_slice()));
    }
}
