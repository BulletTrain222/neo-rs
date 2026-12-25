//! This build's saves put on a PS2 memory card (the user's request of 2026-12-07: "I want export to
//! a ps2 memory card"), so a game played here goes on in the original: in PCSX2, or on a console
//! through a device that takes card images. The reverse of import_save.rs; the card side is
//! `neopets_sim::memcard`.
//!
//! The card is PCSX2's card in slot 1 (the original reads only slot 1, SPEC-0025) unless another
//! is chosen. The game's save file on a card has four slots, and the player chooses which of their
//! saves goes in which, so a save on the card is replaced only when they choose that. Everything
//! else on the card stays as it was; the card as it was is kept first, beside this build's save
//! file; nothing is written while another program (PCSX2 running a game) has the card open.
//!
//! Only a save the original can load goes: one whose start world is one of the original's worlds
//! (SPEC-0025 Loading, step 5; key C, never read, is cleared, as the F9 card tool does). A save
//! made somewhere the original does not have (a cut area reached by a warp) is shown but cannot go.

use neopets_sim::memcard;
use neopets_sim::save::{self, SaveFile, Slot};
use std::path::{Component, Path, PathBuf};

/// The boot program's table of the saved world ids (193 words), as play.rs reads it.
pub const WORLD_IDS: u32 = 0x0031_F2B0;

/// The slots of the original's save file.
pub const CARD_SLOTS: usize = 4;

/// The world ids of the disc at `iso`, to tell which saves the original can load.
pub fn world_ids(iso: &Path) -> Result<Vec<u32>, String> {
    let mut disc = neopets_data::Disc::open(iso)?;
    disc.verify_neopets()?;
    let boot = neopets_data::archive::verified_boot_program(&mut disc)?;
    neopets_data::archive::boot_u32_table(&boot, WORLD_IDS, 193)
}

/// `slot` as it goes on the card, or why it cannot: the original must know its start world (key
/// B), and key A must not read as an empty slot there.
pub fn for_card(slot: &Slot, ids: &[u32]) -> Result<Slot, &'static str> {
    if slot.is_empty() {
        return Err("empty");
    }
    let mut s = slot.clone();
    // This build's mark on a row of the kill table (`Play::embedded_mark`): the original leaves that byte 0.
    for w in 0..save::WORLDS {
        let mut row: [u8; 33] = s.kill_row(w).try_into().unwrap_or([0; 33]);
        row[32] = 0;
        s.set_kill_row(w, &row);
    }
    s.set_key(2, -1);
    if !s.present() || s.key(1) < 0 || save::reverse(ids, s.key(1) as u32) >= ids.len() {
        return Err("saved in a place the PS2 game does not have");
    }
    Ok(s)
}

/// A path with its `.` and `..` parts worked out (PCSX2's settings give its folders relative to
/// its own).
fn tidy(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

/// The value of `key` in section `section` of an INI text.
fn ini_value<'a>(text: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line.trim_start_matches('[').trim_end_matches(']').eq_ignore_ascii_case(section);
        } else if inside {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case(key) {
                    return Some(v.trim());
                }
            }
        }
    }
    None
}

/// PCSX2's own folders, where it keeps its settings and cards unless told otherwise: on Windows
/// Documents\PCSX2 (or the Documents folder OneDrive keeps); on Linux ~/.config/PCSX2 (or
/// $XDG_CONFIG_HOME's), or the Flatpak's ~/.var/app/net.pcsx2.PCSX2/config/PCSX2. Only those
/// that are there, in that order.
pub fn pcsx2_data_folders() -> Vec<PathBuf> {
    let places: Vec<PathBuf> = if cfg!(windows) {
        let Some(home) = crate::envs::var_os("USERPROFILE").map(PathBuf::from) else { return Vec::new() };
        [home.join("Documents"), home.join("OneDrive").join("Documents")].into_iter().map(|d| d.join("PCSX2")).collect()
    } else {
        let Some(home) = crate::envs::var_os("HOME").map(PathBuf::from) else { return Vec::new() };
        let config = crate::envs::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(".config"));
        vec![config.join("PCSX2"), home.join(".var").join("app").join("net.pcsx2.PCSX2").join("config").join("PCSX2")]
    };
    places.into_iter().filter(|d| d.is_dir()).collect()
}

/// PCSX2's folder in the game's words.
pub const PCSX2_PLACE: &str = if cfg!(windows) { "Documents\\PCSX2\\memcards" } else { "~/.config/PCSX2/memcards" };

/// PCSX2's card in slot 1, from its settings (PCSX2's folder (`pcsx2_data_folders`), its
/// inis/PCSX2.ini: the memory card folder and slot 1's file), else where PCSX2 keeps it unless
/// told otherwise (memcards/Mcd001.ps2 there). The text says where it came from, and when slot 1
/// is off.
pub fn pcsx2_slot1() -> Option<(PathBuf, String)> {
    let data = pcsx2_data_folders();
    let first = data.first()?.clone();
    let (folder, settings) = data.iter().find_map(|d| Some((d.clone(), std::fs::read_to_string(d.join("inis").join("PCSX2.ini")).ok()?))).unwrap_or((first, String::new()));
    let cards = ini_value(&settings, "Folders", "MemoryCards").unwrap_or("memcards");
    let name = ini_value(&settings, "MemoryCards", "Slot1_Filename").filter(|n| !n.is_empty()).unwrap_or("Mcd001.ps2");
    let off = ini_value(&settings, "MemoryCards", "Slot1_Enable").is_some_and(|v| v.eq_ignore_ascii_case("false"));
    let path = tidy(&folder.join(cards).join(name));
    Some((path, if off { "PCSX2's slot 1, which is turned off in PCSX2".into() } else { "PCSX2's slot 1".into() }))
}

/// What kind of card a path is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// No card there yet, or an unformatted one: a new card is made with the save on it.
    New,
    /// A card image (`.ps2`).
    Image,
    /// A PCSX2 folder card: the save folder is a folder of real files.
    Folder,
}

/// A card's four saves as they are now.
#[derive(Clone, Debug)]
pub struct CardView {
    pub kind: Kind,
    pub slots: Vec<Slot>,
}

fn empty_slots() -> Vec<Slot> {
    vec![Slot::empty(); CARD_SLOTS]
}

fn parse_card_save(bytes: &[u8]) -> Result<Vec<Slot>, String> {
    if bytes.len() != save::ORIGINAL_FILE_SIZE {
        return Err(format!("The Neopets save on this card is {} bytes, not the {} the game makes, so it is left alone", bytes.len(), save::ORIGINAL_FILE_SIZE));
    }
    Ok(SaveFile::parse(bytes)?.slots[..CARD_SLOTS].to_vec())
}

/// The card at `path` and the game's saves on it.
pub fn read_card(path: &Path) -> Result<CardView, String> {
    let view = |kind, slots| Ok(CardView { kind, slots });
    if path.is_dir() {
        let file = path.join(memcard::FOLDER).join(memcard::SAVE_NAME);
        return match std::fs::read(&file) {
            Ok(b) => view(Kind::Folder, parse_card_save(&b)?),
            Err(_) => view(Kind::Folder, empty_slots()),
        };
    }
    let Ok(bytes) = std::fs::read(path) else {
        return if path.exists() { Err("The card could not be read (another program may have it open)".into()) } else { view(Kind::New, empty_slots()) };
    };
    if bytes.is_empty() || (bytes.len() == memcard::CARD_SIZE && bytes.iter().all(|&b| b == 0xFF)) {
        return view(Kind::New, empty_slots());
    }
    let card = memcard::Card::open(bytes).ok_or("This file is not a PS2 memory card")?;
    match card.file(memcard::FOLDER, memcard::SAVE_NAME) {
        Some(b) => view(Kind::Image, parse_card_save(&b)?),
        None => view(Kind::Image, empty_slots()),
    }
}

/// One of the player's saves going on the card.
#[derive(Clone, Debug)]
pub struct Pick {
    /// The card's slot (0 to 3).
    pub card: usize,
    /// The save slot here it comes from (0-based), for the report.
    pub mine: usize,
    /// The save as it goes on the card (`for_card`).
    pub slot: Slot,
}

/// A save's place, as the load screen shows it ("Empty" for none).
pub fn place(slot: &Slot) -> String {
    if slot.is_empty() { "Empty".into() } else { String::from_utf8_lossy(slot.location()).trim().to_string() }
}

/// A save's date, as the load screen shows it (none for an empty slot).
pub fn date(slot: &Slot) -> String {
    if slot.is_empty() { String::new() } else { String::from_utf8_lossy(slot.date()).trim().to_string() }
}

/// A save's place and date: "Farm Road (11.04.26 13:46)".
pub fn label(slot: &Slot) -> String {
    if slot.is_empty() { place(slot) } else { format!("{} ({})", place(slot), date(slot)) }
}

/// A place beside this build's save file for the card as it was: `card-backups\<name>-before-export.<ext>`,
/// numbered when that is taken.
fn backup_path(card: &Path, save_file: &Path) -> PathBuf {
    let dir = save_file.parent().unwrap_or(Path::new("")).join("card-backups");
    let stem = card.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "card".into());
    let ext = card.extension().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "ps2".into());
    (1..).map(|n| dir.join(if n == 1 { format!("{stem}-before-export.{ext}") } else { format!("{stem}-before-export-{n}.{ext}") })).find(|p| !p.exists()).unwrap_or_default()
}

/// The card file opened to read and write with no other program sharing it (Windows: refused while
/// PCSX2 has it open for a running game).
fn open_alone(path: &Path) -> Result<std::fs::File, String> {
    const HELD: &str = "PCSX2 (or another program) has this card open. Close the game in PCSX2, then try again.";
    // Linux has no sharing modes: another program with the card open is looked for instead.
    #[cfg(target_os = "linux")]
    if held_elsewhere(path) {
        return Err(HELD.into());
    }
    let mut o = std::fs::OpenOptions::new();
    o.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(0);
    }
    o.open(path).map_err(|e| if cfg!(windows) && e.raw_os_error() == Some(32) { HELD.to_string() } else { format!("The card could not be opened: {e}") })
}

/// Another program has the file at `path` open (Linux: one of the player's own programs, from
/// their open files in /proc; PCSX2 keeps its cards open while a game runs).
#[cfg(target_os = "linux")]
fn held_elsewhere(path: &Path) -> bool {
    let Ok(want) = std::fs::canonicalize(path) else { return false };
    let me = std::process::id().to_string();
    let Ok(programs) = std::fs::read_dir("/proc") else { return false };
    programs.flatten().any(|p| {
        let name = p.file_name();
        let name = name.to_string_lossy();
        name != me.as_str() && name.bytes().all(|b| b.is_ascii_digit()) && std::fs::read_dir(p.path().join("fd")).is_ok_and(|fds| fds.flatten().any(|fd| std::fs::read_link(fd.path()).is_ok_and(|t| t == want)))
    })
}

/// The time on the card: the console's clock is Japan time.
fn stamp() -> memcard::Stamp {
    let (year, month, day, hour, minute, second) = crate::clock(9 * 3600);
    memcard::Stamp { year: year as u16, month: month as u8, day: day as u8, hour: hour as u8, minute: minute as u8, second: second as u8 }
}

fn keep(backup: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = backup.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(backup, bytes).map_err(|e| format!("Could not keep a copy of the card, so nothing was written: {e}"))
}

/// Put `picks` on the card at `path` (the other card slots keep what they hold). The card as it
/// was is kept beside `save_file`. Returns the report's lines.
pub fn write(path: &Path, picks: &[Pick], save_file: &Path) -> Result<Vec<String>, String> {
    if picks.is_empty() {
        return Err("No save was chosen for the card.".into());
    }
    let now = read_card(path)?;
    let mut slots = now.slots.clone();
    for p in picks {
        *slots.get_mut(p.card).ok_or("The card has four save slots")? = p.slot.clone();
    }
    let bytes: Vec<u8> = slots.iter().flat_map(|s| s.0.iter().copied()).collect();
    let mut lines = Vec::new();
    match now.kind {
        Kind::New => {
            let card = memcard::game_card(bytes, stamp())?;
            if path.exists() {
                let backup = backup_path(path, save_file);
                keep(&backup, &std::fs::read(path).map_err(|e| e.to_string())?)?;
                lines.push(format!("The card was not formatted; it is now, with the Neopets save on it. As it was, it is kept as {}.", backup.display()));
            } else {
                lines.push(format!("There was no card there, so a new one was made: {}.", path.display()));
            }
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            std::fs::write(path, card).map_err(|e| e.to_string())?;
        }
        Kind::Image => {
            use std::io::{Read, Seek, Write};
            let mut f = open_alone(path)?;
            let mut was = Vec::new();
            f.read_to_end(&mut was).map_err(|e| e.to_string())?;
            let mut card = memcard::Card::open(was.clone()).ok_or("This file is not a PS2 memory card")?;
            let made = card.put_save(&bytes, stamp())?;
            let backup = backup_path(path, save_file);
            keep(&backup, &was)?;
            let new = card.into_bytes();
            f.seek(std::io::SeekFrom::Start(0)).and_then(|_| f.write_all(&new)).and_then(|_| f.set_len(new.len() as u64)).map_err(|e| format!("Writing the card failed ({e}); your card as it was is kept as {}", backup.display()))?;
            if made {
                lines.push("The card had no Neopets save yet, so its save folder was made (with a plain cube for its icon).".into());
            }
            lines.push(format!("Your card as it was is kept as {}.", backup.display()));
        }
        Kind::Folder => {
            let dir = path.join(memcard::FOLDER);
            let file = dir.join(memcard::SAVE_NAME);
            if file.is_file() {
                let backup = backup_path(&path.join(format!("{}.01", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())), save_file);
                keep(&backup, &std::fs::read(&file).map_err(|e| e.to_string())?)?;
                lines.push(format!("The card's save file as it was is kept as {}.", backup.display()));
            } else {
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                for (name, data) in memcard::game_files() {
                    std::fs::write(dir.join(name), data).map_err(|e| e.to_string())?;
                }
                lines.push("The card had no Neopets save yet, so its save folder was made.".into());
            }
            std::fs::write(&file, &bytes).map_err(|e| e.to_string())?;
        }
    }
    let back = read_card(path)?;
    if back.slots != slots {
        return Err("The card did not read back as it was written. Your card as it was is kept in the card-backups folder beside your saves.".into());
    }
    let mut report: Vec<String> = picks.iter().map(|p| format!("Card slot {}: {}, your save slot {}.", p.card + 1, label(&p.slot), p.mine + 1)).collect();
    report.extend(lines);
    report.push("In PCSX2, put this card in slot 1, start the game and choose Load Game.".into());
    Ok(report)
}

/// `--export-save PICKS [CARD]`: PICKS are `mine>card` pairs, 1-based (`9>3,2>4`: save slot 9 to
/// the card's slot 3 and save slot 2 to its slot 4); CARD is PCSX2's slot 1 card when not given.
pub fn run_cli(picks: &str, card: Option<PathBuf>, ids: &[u32]) -> Result<Vec<String>, String> {
    let path = match card {
        Some(p) => p,
        None => pcsx2_slot1().ok_or("PCSX2's folder was not found; give the card's path after the slots")?.0,
    };
    let file = crate::read_save(&crate::save_file()).ok_or("There is no save file yet")?;
    let mut chosen = Vec::new();
    for pair in picks.split(',').filter(|p| !p.trim().is_empty()) {
        let (a, b) = pair.split_once('>').ok_or_else(|| format!("{pair}: write it as your slot>card slot, like 9>3"))?;
        let (mine, card) = (a.trim().parse::<usize>().map_err(|e| e.to_string())?, b.trim().parse::<usize>().map_err(|e| e.to_string())?);
        if !(1..=CARD_SLOTS).contains(&card) || mine == 0 {
            return Err(format!("{pair}: the card's slots are 1 to 4"));
        }
        let slot = file.slot(mine - 1).ok_or_else(|| format!("You have no save slot {mine}"))?;
        let slot = for_card(slot, ids).map_err(|why| format!("Your save slot {mine} cannot go on the card: {why}"))?;
        chosen.push(Pick { card: card - 1, mine: mine - 1, slot });
    }
    write(&path, &chosen, Path::new(&crate::save_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcsx2_settings_read() {
        let ini = "[UI]\nX = 1\n[Folders]\nMemoryCards = ..\\..\\Games\\cards\n[MemoryCards]\nSlot1_Enable = true\nSlot1_Filename = Mcd002.ps2\nSlot2_Filename = Mcd001.ps2\n";
        assert_eq!(ini_value(ini, "Folders", "MemoryCards"), Some("..\\..\\Games\\cards"));
        assert_eq!(ini_value(ini, "memorycards", "slot1_filename"), Some("Mcd002.ps2"));
        assert_eq!(ini_value(ini, "UI", "MemoryCards"), None);
        assert_eq!(tidy(Path::new("a/b/c/../../d/./e")), PathBuf::from("a/d/e"));
    }

    fn slot(a: i32, b: i32, place: &[u8]) -> Slot {
        let mut s = Slot::empty();
        s.set_key(0, a);
        s.set_key(1, b);
        s.set_key(2, 77);
        s.set_location(place);
        s.set_date(b"12.07.26 10:00");
        s
    }

    #[test]
    fn saves_go_on_a_new_card_then_beside_what_is_there() {
        let dir = std::env::temp_dir().join(format!("neopets-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ids = [5, 9];
        assert_eq!(for_card(&slot(5, 3, b"Cut"), &ids).unwrap_err(), "saved in a place the PS2 game does not have");
        assert_eq!(for_card(&Slot::empty(), &ids).unwrap_err(), "empty");
        let a = for_card(&slot(5, 9, b"Farm Road"), &ids).unwrap();
        assert_eq!(a.key(2), -1);
        let save_file = dir.join("saves").join("savegame.bin");
        // No card: a new one is made with the save in the slot chosen.
        let card = dir.join("Mcd001.ps2");
        let lines = write(&card, &[Pick { card: 2, mine: 8, slot: a.clone() }], &save_file).unwrap();
        assert_eq!(lines[0], "Card slot 3: Farm Road (12.07.26 10:00), your save slot 9.");
        let view = read_card(&card).unwrap();
        assert_eq!((view.kind, view.slots[2].clone(), view.slots[0].is_empty()), (Kind::Image, a.clone(), true));
        // Another: the first stays, the card as it was is kept.
        let b = for_card(&slot(9, 5, b"Meridell"), &ids).unwrap();
        let lines = write(&card, &[Pick { card: 0, mine: 1, slot: b.clone() }], &save_file).unwrap();
        assert!(lines.iter().any(|l| l.contains("before-export")), "{lines:?}");
        let view = read_card(&card).unwrap();
        assert_eq!((view.slots[0].clone(), view.slots[2].clone()), (b.clone(), a.clone()));
        assert!(save_file.parent().unwrap().join("card-backups").join("Mcd001-before-export.ps2").is_file());
        // The card reads back through the import's reader too.
        assert_eq!(memcard::read_file(&std::fs::read(&card).unwrap(), memcard::FOLDER, memcard::SAVE_NAME).unwrap().len(), save::ORIGINAL_FILE_SIZE);
        // A folder card: the folder is made, then the save is written over (kept first).
        let folder = dir.join("Folder card");
        std::fs::create_dir_all(&folder).unwrap();
        write(&folder, &[Pick { card: 1, mine: 0, slot: a.clone() }], &save_file).unwrap();
        assert!(folder.join(memcard::FOLDER).join("icon.sys").is_file());
        write(&folder, &[Pick { card: 3, mine: 1, slot: b.clone() }], &save_file).unwrap();
        let view = read_card(&folder).unwrap();
        assert_eq!((view.kind, view.slots[1].clone(), view.slots[3].clone()), (Kind::Folder, a, b));
        // A stranger file is not a card, and nothing chosen writes nothing.
        std::fs::write(dir.join("other.ps2"), [1, 2, 3]).unwrap();
        assert!(read_card(&dir.join("other.ps2")).is_err());
        assert!(write(&card, &[], &save_file).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
