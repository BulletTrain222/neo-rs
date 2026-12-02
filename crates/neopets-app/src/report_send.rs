//! Sending a bug report (the user's request of 2026-12-01: players they do not know can report
//! the bugs they find, with enough to fix them; this build's own tooling, not in the original
//! game). The End key saves a report in private/reports/NNN/ (debug_tools.rs); on a player's
//! copy the game then packs it into one file, private/reports/NNN.zip, and offers to open the
//! project's bug form on GitHub filled in with the note, the version and how the game was being
//! played, with the zip shown in File Explorer to be dragged into the form. A copy run from the
//! source folder (a Cargo.toml beside it) skips the offer, as the developer reads the folder.
//! The zip is written here (stored, no compression) so no new library is needed.

/// The project's new-issue page; the form is .github/ISSUE_TEMPLATE/bug_report.yml.
pub const ISSUE_PAGE: &str = "https://github.com/BulletTrain222/neo-rs/issues/new";

/// The version and the build it came from (the commit build.rs read, or "unknown").
pub fn build_id() -> String {
    format!("{} (build {})", env!("CARGO_PKG_VERSION"), option_env!("NEOPETS_BUILD").unwrap_or("unknown"))
}

/// Whether this copy runs from the source folder (the developer's), which keeps End's quick
/// flow with no send offer. NEOPETS_REPORT_SEND=1 makes the offer anyway (for testing it).
pub fn developer_copy() -> bool {
    std::path::Path::new("Cargo.toml").exists() && std::env::var_os("NEOPETS_REPORT_SEND").is_none()
}

/// The CRC-32 of the zip format (the reflected polynomial 0xEDB88320).
pub fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

/// A zip archive of `files` (name, bytes), each stored without compression.
pub fn zip_store(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let u16le = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let u32le = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    // 1980-01-01 00:00, the zip format's first date.
    let (time, date) = (0u16, 0x21u16);
    for (name, data) in files {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let size = data.len() as u32;
        u32le(&mut out, 0x0403_4b50);
        u16le(&mut out, 20);
        u16le(&mut out, 0);
        u16le(&mut out, 0);
        u16le(&mut out, time);
        u16le(&mut out, date);
        u32le(&mut out, crc);
        u32le(&mut out, size);
        u32le(&mut out, size);
        u16le(&mut out, name.len() as u16);
        u16le(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        u32le(&mut central, 0x0201_4b50);
        u16le(&mut central, 20);
        u16le(&mut central, 20);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, time);
        u16le(&mut central, date);
        u32le(&mut central, crc);
        u32le(&mut central, size);
        u32le(&mut central, size);
        u16le(&mut central, name.len() as u16);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u32le(&mut central, 0);
        u32le(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let (cd_offset, cd_size) = (out.len() as u32, central.len() as u32);
    out.extend_from_slice(&central);
    u32le(&mut out, 0x0605_4b50);
    u16le(&mut out, 0);
    u16le(&mut out, 0);
    u16le(&mut out, files.len() as u16);
    u16le(&mut out, files.len() as u16);
    u32le(&mut out, cd_size);
    u32le(&mut out, cd_offset);
    u16le(&mut out, 0);
    out
}

/// Percent-encoding for a URL's query (letters, digits and - _ . ~ kept).
pub fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The bug form's address, filled in: a title from the note's first line, the note as what
/// happened, the version, and how the game was being played.
pub fn issue_url(note: &str, version: &str, playing: &str) -> String {
    let first: String = note.lines().next().unwrap_or("").trim().chars().take(70).collect();
    let title = if first.is_empty() { "[Bug] ".to_string() } else { format!("[Bug] {first}") };
    let fields = [("template", "bug_report.yml"), ("title", title.as_str()), ("what", note.trim()), ("version", version), ("playing", playing)];
    let query: Vec<String> = fields.iter().map(|(k, v)| format!("{k}={}", encode(v))).collect();
    format!("{ISSUE_PAGE}?{}", query.join("&"))
}

/// Pack report folder `dir` into `<dir>.zip` (its files at the top, the folder's name as their
/// folder). Returns the zip's path.
pub fn pack(dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    let folder = dir.file_name().and_then(|n| n.to_str()).unwrap_or("report").to_string();
    let mut files = Vec::new();
    let mut names: Vec<_> = std::fs::read_dir(dir)?.flatten().filter(|e| e.path().is_file()).collect();
    names.sort_by_key(|e| e.file_name());
    for e in names {
        let name = e.file_name().to_string_lossy().to_string();
        files.push((format!("{folder}/{name}"), std::fs::read(e.path())?));
    }
    let zip = dir.with_extension("zip");
    std::fs::write(&zip, zip_store(&files))?;
    Ok(zip)
}

/// A file shown selected in File Explorer (Windows).
pub fn reveal(file: &std::path::Path) {
    let full = std::env::current_dir().map(|d| d.join(file)).unwrap_or_else(|_| file.to_path_buf());
    let shown = full.display().to_string().replace('/', "\\");
    if let Err(e) = std::process::Command::new("explorer").arg(format!("/select,{shown}")).spawn() {
        bevy::log::error!("Could not show {shown}: {e}");
    }
}

/// Open the bug form in the player's web browser and show the zip in File Explorer (Windows).
pub fn send(url: &str, zip: &std::path::Path) {
    reveal(zip);
    if let Err(e) = std::process::Command::new("explorer").arg(url).spawn() {
        bevy::log::error!("Bug report: could not open the bug form: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_and_zip_layout() {
        // The standard check value.
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        let z = zip_store(&[("017/note.txt".into(), b"stuck".to_vec()), ("017/state.txt".into(), b"tick 1".to_vec())]);
        assert_eq!(&z[..4], &[0x50, 0x4b, 0x03, 0x04]);
        // The end record: two entries, the central directory where it says.
        let end = z.len() - 22;
        assert_eq!(&z[end..end + 4], &[0x50, 0x4b, 0x05, 0x06]);
        assert_eq!(u16::from_le_bytes([z[end + 10], z[end + 11]]), 2);
        let cd = u32::from_le_bytes(z[end + 16..end + 20].try_into().unwrap()) as usize;
        assert_eq!(&z[cd..cd + 4], &[0x50, 0x4b, 0x01, 0x02]);
        // The first file's data follows its header and name.
        assert_eq!(&z[30 + 12..30 + 12 + 5], b"stuck");
    }

    #[test]
    fn the_form_address() {
        assert_eq!(encode("a b&c/é"), "a%20b%26c%2F%C3%A9");
        let url = issue_url("Fell through the floor\nnear the well", "0.2.0 (build abc1234)", "alone");
        assert!(url.starts_with("https://github.com/BulletTrain222/neo-rs/issues/new?template=bug_report.yml&title=%5BBug%5D%20Fell%20through%20the%20floor&what="));
        assert!(url.contains("&version=0.2.0%20%28build%20abc1234%29&playing=alone"));
        assert!(issue_url("", "v", "p").contains("title=%5BBug%5D%20&"));
    }
}
