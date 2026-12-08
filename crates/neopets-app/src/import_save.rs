//! The original's saves brought over from the player's PS2 emulator (this build's own feature,
//! the user's request of 2026-12-06: "Anyway to convert a ps2 save to our build?"). The original's
//! save file is the same per-slot layout as this build's (SPEC-0025), so nothing is converted:
//! each save in use is copied whole into the first empty slot of this build's save file
//! (`SaveFile::import`), and no slot here is written over.
//!
//! Where the saves come from: a PCSX2 memory card file (`.ps2`, read with `neopets_sim::memcard`),
//! a PCSX2 folder card or the save folder itself (`BASCUS-97367-0\savegame.01`), or the save file
//! alone (0xC400 bytes). With no place given, every card in PCSX2's memory card folder
//! (Documents\PCSX2\memcards on Windows, ~/.config/PCSX2/memcards on Linux) is read. Cards are
//! only read, never written.

use neopets_sim::memcard;
use neopets_sim::save::{self, SaveFile};
use std::path::{Path, PathBuf};

/// PCSX2's memory card folders where it keeps them unless told otherwise: memcards in each of
/// PCSX2's own folders (export_save.rs `pcsx2_data_folders`: Documents\PCSX2, or the one
/// OneDrive keeps, on Windows; ~/.config/PCSX2 or the Flatpak's on Linux). Not the folder
/// PCSX2's settings name: that can be this build's own emulator card (emulator.rs), whose saves
/// came from here.
fn pcsx2_folders() -> Vec<PathBuf> {
    crate::export_save::pcsx2_data_folders().into_iter().map(|d| d.join("memcards")).filter(|d| d.is_dir()).collect()
}

/// The cards in a memory card folder: `.ps2` files and folder cards, by name.
fn cards_in(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir() || p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ps2"))).collect();
    found.sort();
    found
}

/// The original's save file at `path`: in a card file, a folder card or the save folder, or the
/// file itself.
fn original_save(path: &Path) -> Result<Vec<u8>, String> {
    if path.is_dir() {
        let file = [path.join(memcard::FOLDER).join(memcard::SAVE_NAME), path.join(memcard::SAVE_NAME)].into_iter().find(|p| p.is_file()).ok_or("no Neopets save in this folder")?;
        return original_save(&file);
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let card = bytes.len() == memcard::CARD_SIZE || bytes.starts_with(b"Sony PS2 Memory Card Format ");
    let save = if card { memcard::read_file(&bytes, memcard::FOLDER, memcard::SAVE_NAME).ok_or("no Neopets save on this memory card")? } else { bytes };
    if save.len() != save::ORIGINAL_FILE_SIZE {
        return Err(format!("not a PS2 memory card or a Neopets save file ({} bytes)", save.len()));
    }
    Ok(save)
}

/// A place beside `path` for the save file as it was: `<name>-before-import.bin`, numbered when
/// that is taken.
fn backup_path(path: &Path) -> PathBuf {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "savegame".into());
    let dir = path.parent().unwrap_or(Path::new(""));
    (1..).map(|n| dir.join(if n == 1 { format!("{stem}-before-import.bin") } else { format!("{stem}-before-import-{n}.bin") })).find(|p| !p.exists()).unwrap_or_default()
}

/// What a save is called in the report: its place and date.
fn label(slot: &save::Slot) -> String {
    format!("{} ({})", String::from_utf8_lossy(slot.location()), String::from_utf8_lossy(slot.date()).trim())
}

/// Bring the saves at `from` (None: every PCSX2 card) into the save file at `to`. Returns the
/// report's lines; an error when nothing could be read or the save file cannot be. Looking
/// through every PCSX2 card, a card without the game's save (another game's, or never
/// formatted) is passed over quietly unless no card has one.
pub fn run(from: Option<PathBuf>, to: &Path) -> Result<Vec<String>, String> {
    let every = from.is_none();
    let sources = match from {
        Some(p) => vec![p],
        None => {
            let found: Vec<PathBuf> = pcsx2_folders().iter().flat_map(|d| cards_in(d)).collect();
            if found.is_empty() {
                return Err(format!("No PCSX2 memory cards were found in {}.", crate::export_save::PCSX2_PLACE));
            }
            found
        }
    };
    let mut file = if to.exists() { std::fs::read(to).ok().and_then(|b| SaveFile::parse(&b).ok()).ok_or_else(|| format!("{} is not a save file this game reads, so nothing was imported.", to.display()))? } else { SaveFile::empty() };
    let before = file.clone();
    let mut lines = Vec::new();
    let mut without = Vec::new();
    for source in &sources {
        let name = source.file_name().map_or_else(|| source.display().to_string(), |n| n.to_string_lossy().into_owned());
        let original = match original_save(source).and_then(|b| SaveFile::parse(&b)) {
            Ok(f) => f,
            Err(e) => {
                if every {
                    without.push(name);
                } else {
                    lines.push(format!("{name}: {e}."));
                }
                continue;
            }
        };
        let placed = file.import(&original);
        if placed.is_empty() {
            lines.push(format!("{name}: the Neopets save on it has no slots in use."));
        }
        for (k, at) in placed {
            let what = format!("{name}, PS2 slot {}: {}", k + 1, label(&original.slots[k]));
            lines.push(match at {
                Some(at) => format!("{what} is now save slot {}.", at + 1),
                None => format!("{what} is already in your saves."),
            });
        }
    }
    if every && without.len() == sources.len() {
        return Err(format!("No Neopets save was found on your PCSX2 memory cards ({}).", without.join(", ")));
    }
    if file == before {
        lines.push("Nothing new was imported; your save file is unchanged.".into());
        return Ok(lines);
    }
    if to.exists() {
        let backup = backup_path(to);
        std::fs::copy(to, &backup).map_err(|e| format!("Could not keep a copy of your save file: {e}"))?;
        lines.push(format!("Your save file as it was is kept beside it as {}.", backup.file_name().unwrap_or_default().to_string_lossy()));
    }
    crate::write_save(&to.to_string_lossy(), &file)?;
    if file.slots.iter().skip(4).any(|s| !s.is_empty()) {
        lines.push("Slots past 4 show on the load screen with Extra save slots on (Options, Mods).".into());
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn original() -> Vec<u8> {
        let mut f = SaveFile::empty();
        f.slots.truncate(4);
        f.slots[1].set_key(0, 7);
        f.slots[1].set_location(b"Farm Road");
        f.slots[1].set_date(b"11.04.26 13:46");
        f.to_bytes().into_iter().take(save::ORIGINAL_FILE_SIZE).collect()
    }

    #[test]
    fn imports_from_a_card_a_folder_and_the_file_and_keeps_the_old_file() {
        let dir = std::env::temp_dir().join(format!("neopets-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("folder card").join(memcard::FOLDER)).unwrap();
        std::fs::write(dir.join("Mcd001.ps2"), memcard::game_card(original(), memcard::Stamp::default()).unwrap()).unwrap();
        std::fs::write(dir.join("folder card").join(memcard::FOLDER).join(memcard::SAVE_NAME), original()).unwrap();
        std::fs::write(dir.join("savegame.01"), original()).unwrap();
        std::fs::write(dir.join("Mcd002.ps2"), vec![0xFF; memcard::CARD_SIZE]).unwrap();
        let to = dir.join("saves").join("savegame.bin");
        // No save file yet: the card's save goes to slot 1 and nothing is kept beside it.
        let lines = run(Some(dir.join("Mcd001.ps2")), &to).unwrap();
        assert_eq!(lines, ["Mcd001.ps2, PS2 slot 2: Farm Road (11.04.26 13:46) is now save slot 1."]);
        // The same save again, from the folder card and the file: already there, nothing written.
        for from in [dir.join("folder card"), dir.join("savegame.01")] {
            let lines = run(Some(from), &to).unwrap();
            assert!(lines[0].ends_with("is already in your saves."), "{lines:?}");
            assert!(lines[1].starts_with("Nothing new"));
        }
        // A save of its own in slot 1 stays; the card's goes to slot 2 and the old file is kept.
        let mut mine = SaveFile::empty();
        mine.slots[0].set_key(0, 3);
        crate::write_save(&to.to_string_lossy(), &mine).unwrap();
        let lines = run(Some(dir.join("Mcd001.ps2")), &to).unwrap();
        assert!(lines[0].ends_with("is now save slot 2."), "{lines:?}");
        assert_eq!(std::fs::read(dir.join("saves").join("savegame-before-import.bin")).unwrap(), mine.to_bytes());
        let now = SaveFile::parse(&std::fs::read(&to).unwrap()).unwrap();
        assert_eq!((now.slots[0].key(0), now.slots[1].location()), (3, &b"Farm Road"[..]));
        // An unformatted card and a stranger file are reported, not imported.
        assert_eq!(run(Some(dir.join("Mcd002.ps2")), &to).unwrap()[0], "Mcd002.ps2: no Neopets save on this memory card.");
        std::fs::write(dir.join("other.bin"), [1, 2, 3]).unwrap();
        assert!(run(Some(dir.join("other.bin")), &to).unwrap()[0].contains("not a PS2 memory card"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
