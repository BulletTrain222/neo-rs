//! The exe's icon and version details on Windows (docs/RELEASE.md; this build's own art, not
//! from the game disc), and on Linux the icon's pixels for the shortcuts (docs/LINUX.md). The source audit allows no binary files in the repository, so the icon
//! is drawn here from shapes: a night-purple badge in a gold ring, with a gold crescent moon
//! and a four-pointed sparkle. It is written as an .ico with a resource script beside it in
//! the build folder, compiled with the Windows SDK's rc.exe and linked into the exe. Without
//! rc.exe the exe is built without them (a build warning says so).

use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    build_commit();
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    if os == "linux" {
        // Linux: the icon's pixels (BGRA, 256 x 256), which win_shell.rs writes as a PNG beside
        // the shortcuts it makes (docs/LINUX.md).
        std::fs::write(out.join("neo-rs-256.bgra"), pixels(256)).expect("icon pixels written");
        return;
    }
    if os != "windows" || env != "msvc" {
        return;
    }
    // A larger stack for the main thread: a traced run loads a save state on it, which overflowed the usual 1 MB.
    println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    let ico = out.join("neo-rs.ico");
    if let Err(e) = std::fs::write(&ico, icon_file(&[16, 20, 24, 32, 40, 48, 64, 128, 256])) {
        println!("cargo:warning=icon not written: {e}");
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let mut parts: Vec<u32> = version.split(['.', '-']).filter_map(|p| p.parse().ok()).collect();
    parts.resize(4, 0);
    let numbers = format!("{},{},{},{}", parts[0], parts[1], parts[2], parts[3]);
    let script = format!(
        "1 ICON \"{icon}\"\n\
         1 VERSIONINFO\nFILEVERSION {numbers}\nPRODUCTVERSION {numbers}\nFILEOS 0x40004\nFILETYPE 0x1\nBEGIN\n\
         BLOCK \"StringFileInfo\"\nBEGIN\nBLOCK \"040904B0\"\nBEGIN\n\
         VALUE \"CompanyName\", \"neo-rs\"\n\
         VALUE \"FileDescription\", \"neo-rs: Neopets: The Darkest Faerie, played from your own disc image\"\n\
         VALUE \"FileVersion\", \"{version}\"\n\
         VALUE \"InternalName\", \"neopets-app\"\n\
         VALUE \"OriginalFilename\", \"neopets-app.exe\"\n\
         VALUE \"ProductName\", \"neo-rs\"\n\
         VALUE \"ProductVersion\", \"{version}\"\n\
         END\nEND\nBLOCK \"VarFileInfo\"\nBEGIN\nVALUE \"Translation\", 0x409, 1200\nEND\nEND\n",
        icon = ico.display().to_string().replace('\\', "\\\\"),
    );
    let rc = out.join("neo-rs.rc");
    let res = out.join("neo-rs.res");
    if let Err(e) = std::fs::write(&rc, script) {
        println!("cargo:warning=resource script not written: {e}");
        return;
    }
    let Some(compiler) = find_rc() else {
        println!("cargo:warning=rc.exe (Windows SDK) not found: the exe is built without its icon");
        return;
    };
    match std::process::Command::new(&compiler).arg("/nologo").arg("/fo").arg(&res).arg(&rc).status() {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bins={}", res.display()),
        Ok(s) => println!("cargo:warning=rc.exe failed ({s}): the exe is built without its icon"),
        Err(e) => println!("cargo:warning=rc.exe did not run ({e}): the exe is built without its icon"),
    }
}

/// The commit this build comes from, for bug reports (`report_send::build_id`): the short hash
/// of git's HEAD as NEOPETS_BUILD, rebuilt when HEAD or its branch moves. With no git (a source
/// download) nothing is set and reports say "unknown".
fn build_commit() {
    let git = |args: &[&str]| {
        std::process::Command::new("git").args(args).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    if let Some(hash) = git(&["rev-parse", "--short", "HEAD"]).filter(|h| !h.is_empty()) {
        println!("cargo:rustc-env=NEOPETS_BUILD={hash}");
    }
    if let Some(dir) = git(&["rev-parse", "--absolute-git-dir"]) {
        let dir = Path::new(&dir);
        println!("cargo:rerun-if-changed={}", dir.join("HEAD").display());
        if let Some(r) = std::fs::read_to_string(dir.join("HEAD")).ok().and_then(|h| h.strip_prefix("ref: ").map(|r| r.trim().to_string())) {
            println!("cargo:rerun-if-changed={}", dir.join(r).display());
        }
    }
}

/// rc.exe on the PATH (a Visual Studio prompt, scripts\cargo.cmd), else the newest in the
/// Windows 10/11 SDK's x64 tools.
fn find_rc() -> Option<PathBuf> {
    if std::process::Command::new("rc.exe").arg("/?").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }
    let base = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut found: Vec<PathBuf> = std::fs::read_dir(base).ok()?.flatten().map(|e| e.path().join(r"x64\rc.exe")).filter(|p| p.is_file()).collect();
    found.sort();
    found.pop()
}

/// The icon's colour at a point (x and y from 0 to 1, y down), premultiplied RGBA.
fn art(x: f32, y: f32) -> [f32; 4] {
    let (cx, cy) = (x - 0.5, y - 0.5);
    let r = (cx * cx + cy * cy).sqrt();
    if r > 0.47 {
        return [0.0; 4];
    }
    // The gold ring, lit from the top left.
    if r > 0.415 {
        let light = 0.80 + 0.35 * (-(cx + cy) / r.max(1e-3)).clamp(-1.0, 1.0) * 0.5;
        return [0.98 * light, 0.78 * light, 0.33 * light, 1.0];
    }
    // The night sky: deep purple, lighter at the middle.
    let t = (r / 0.415).clamp(0.0, 1.0);
    let mut c = [0.22 - 0.13 * t, 0.09 - 0.05 * t, 0.36 - 0.20 * t];
    // The crescent: a disc with a smaller one taken out of its upper right.
    let (mx, my) = (x - 0.44, y - 0.50);
    let (bx, by) = (x - 0.53, y - 0.41);
    let moon = (mx * mx + my * my).sqrt() < 0.25 && (bx * bx + by * by).sqrt() > 0.215;
    // The sparkle: a four-pointed star (an astroid) at the lower right, and a small one.
    let star = |sx: f32, sy: f32, size: f32| {
        let (dx, dy) = ((x - sx).abs() / size, (y - sy).abs() / size);
        dx.sqrt() + dy.sqrt() < 1.0
    };
    if moon {
        c = [1.0, 0.90, 0.58];
    } else if star(0.67, 0.64, 0.14) || star(0.62, 0.30, 0.06) {
        c = [1.0, 0.95, 0.78];
    }
    [c[0], c[1], c[2], 1.0]
}

/// The icon at `size` pixels, BGRA rows from the top, each pixel the average of 4 x 4 samples.
fn pixels(size: u32) -> Vec<u8> {
    let mut v = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let mut sum = [0.0f32; 4];
            for sy in 0..4 {
                for sx in 0..4 {
                    let c = art((px as f32 + (sx as f32 + 0.5) / 4.0) / size as f32, (py as f32 + (sy as f32 + 0.5) / 4.0) / size as f32);
                    for k in 0..4 {
                        sum[k] += c[k];
                    }
                }
            }
            let a = sum[3] / 16.0;
            let un = |k: usize| if a > 0.0 { (sum[k] / 16.0 / a).clamp(0.0, 1.0) } else { 0.0 };
            v.extend([(un(2) * 255.0).round() as u8, (un(1) * 255.0).round() as u8, (un(0) * 255.0).round() as u8, (a * 255.0).round() as u8]);
        }
    }
    v
}

/// An .ico file with the icon at each size, each a 32-bit DIB (rows bottom up, then an empty
/// AND mask: the alpha channel carries the shape).
fn icon_file(sizes: &[u32]) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&s| {
            let rgba = pixels(s);
            let mut d = Vec::new();
            for v in [40u32, s, s * 2] {
                d.extend(v.to_le_bytes());
            }
            d.extend(1u16.to_le_bytes());
            d.extend(32u16.to_le_bytes());
            d.extend([0u8; 24]);
            for row in (0..s).rev() {
                let at = (row * s * 4) as usize;
                d.extend(&rgba[at..at + (s * 4) as usize]);
            }
            let mask_row = (s.div_ceil(32) * 4) as usize;
            d.extend(vec![0u8; mask_row * s as usize]);
            d
        })
        .collect();
    let mut f = Vec::new();
    f.extend(0u16.to_le_bytes());
    f.extend(1u16.to_le_bytes());
    f.extend((sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&s, img) in sizes.iter().zip(&images) {
        let b = if s >= 256 { 0 } else { s as u8 };
        f.extend([b, b, 0, 0]);
        f.extend(1u16.to_le_bytes());
        f.extend(32u16.to_le_bytes());
        f.extend((img.len() as u32).to_le_bytes());
        f.extend(offset.to_le_bytes());
        offset += img.len() as u32;
    }
    for img in images {
        f.extend(img);
    }
    f
}
