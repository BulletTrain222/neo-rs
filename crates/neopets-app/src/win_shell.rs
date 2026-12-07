//! Windows' own shell objects for the player setup (docs/RELEASE.md; this build's own feature):
//! the file window that chooses the ISO, the shortcuts and the folders they go in, and the
//! window's icon (this build's own art, put into the exe by build.rs). Off Windows these do
//! nothing (the Setup screen then takes a dropped file).

use std::path::{Path, PathBuf};

/// The shortcuts' name (a `.lnk` file of this name on the Desktop and in the Start Menu).
pub const SHORTCUT_NAME: &str = "neo-rs - The Darkest Faerie";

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

/// The Windows file window for an ISO (opened in `start` when given): the file chosen, None
/// when it is closed without one. It blocks until closed, so it runs on a thread of its own.
pub fn pick_iso(start: Option<&Path>) -> Result<Option<PathBuf>, String> {
    #[cfg(windows)]
    {
        imp::pick_file(start, "Disc images (*.iso)", "*.iso", "Choose your Neopets: The Darkest Faerie disc image")
    }
    #[cfg(not(windows))]
    {
        let _ = start;
        Err("No file window here: drop the ISO onto the window.".into())
    }
}

/// The Windows file window for a PS2 memory card (the export's card; export_save.rs), like
/// `pick_iso`.
pub fn pick_card(start: Option<&Path>) -> Result<Option<PathBuf>, String> {
    #[cfg(windows)]
    {
        imp::pick_file(start, "PS2 memory cards (*.ps2)", "*.ps2", "Choose the PS2 memory card to put your saves on")
    }
    #[cfg(not(windows))]
    {
        let _ = start;
        Err("No file window here: drop the card onto the window.".into())
    }
}

/// Where the shortcuts go: the Desktop and the Start Menu's Programs folder.
pub fn shortcut_folders() -> [Result<PathBuf, String>; 2] {
    #[cfg(windows)]
    {
        [imp::desktop(), imp::start_menu()]
    }
    #[cfg(not(windows))]
    {
        [Err("Windows only".into()), Err("Windows only".into())]
    }
}

/// A shortcut `SHORTCUT_NAME.lnk` in `dir` to `exe`, started in `folder` (the game's own, so it
/// finds its saves), with the exe's icon; one already there is replaced.
pub fn make_shortcut(dir: &Path, exe: &Path, folder: &Path) -> Result<PathBuf, String> {
    let at = dir.join(format!("{SHORTCUT_NAME}.lnk"));
    #[cfg(windows)]
    {
        imp::make_shortcut(&at, exe, folder, "Neopets: The Darkest Faerie, played from your own disc image (neo-rs)")?;
        Ok(at)
    }
    #[cfg(not(windows))]
    {
        let _ = (exe, folder);
        Err(format!("{}: Windows only", at.display()))
    }
}

/// The game window takes the exe's icon (winit gives its windows none) once it exists.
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
