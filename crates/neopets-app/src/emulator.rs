//! A test tool of this build (the original has no such thing): a save state or the save slots put on
//! a memory card image, so the original can load them in the player's emulator for comparison.
//! F9's list, E key. The card keeps up to four saves, the newest first.

use neopets_sim::memcard;
use neopets_sim::save::{self, SaveFile, Slot};

/// The slots the original shows.
const ROWS: usize = 4;

/// The card image, under the name emulators give their second card (the user asked for it; the
/// original reads only card slot 1, SPEC-0025, so it has to be put there). NEOPETS_CARD_FILE moves
/// it (diagnostic, so a test never touches the player's).
fn card_file() -> String {
    std::env::var("NEOPETS_CARD_FILE").unwrap_or_else(|_| "private/emulator/Mcd002.ps2".to_string())
}

/// The slot as the original can load it: key B must name one of its worlds (the hero starts there;
/// SPEC-0025 Loading, step 5), and key A must not read as an empty slot. Key C is never read.
fn loadable(slot: &Slot, ids: &[u32]) -> Option<Slot> {
    let mut s = slot.clone();
    s.set_key(2, -1);
    (s.present() && s.key(1) >= 0 && save::reverse(ids, s.key(1) as u32) < ids.len()).then_some(s)
}

/// `new` in the first row, then the rows of the card's last save file (the same save once only).
fn stacked(new: Slot, old: Option<&SaveFile>) -> Vec<Slot> {
    let kept = old.into_iter().flat_map(|f| f.slots.iter()).filter(|s| !s.is_empty() && s.0 != new.0).cloned();
    std::iter::once(new.clone()).chain(kept).take(ROWS).collect()
}

/// Write `rows` as the card's whole save file. A card that was there is kept beside it as `.bak`.
fn write_card(rows: &[Slot]) -> Result<String, String> {
    let path = card_file();
    let bytes: Vec<u8> = (0..ROWS).flat_map(|k| rows.get(k).cloned().unwrap_or_default().0).collect();
    let (year, month, day, hour, minute, second) = crate::clock(9 * 3600);
    let stamp = memcard::Stamp { year: year as u16, month: month as u8, day: day as u8, hour: hour as u8, minute: minute as u8, second: second as u8 };
    let card = memcard::game_card(bytes, stamp)?;
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if std::path::Path::new(&path).exists() {
        std::fs::copy(&path, format!("{path}.bak")).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, card).map_err(|e| e.to_string())?;
    Ok(path)
}

/// The save file on the card now.
fn read_card() -> Option<SaveFile> {
    let card = std::fs::read(card_file()).ok()?;
    SaveFile::parse(&memcard::read_file(&card, memcard::FOLDER, memcard::SAVE_NAME)?).ok()
}

/// Save state `id` as the card's first row; the card's path.
pub fn export_state(id: &str, ids: &[u32]) -> Result<String, String> {
    let file = crate::read_save(&format!("{}/{id}.bin", crate::states_dir())).ok_or("that state's files are gone")?;
    let slot = loadable(&file.slots[0], ids).ok_or("the original cannot load a save made there")?;
    write_card(&stacked(slot, read_card().as_ref()))
}

/// The first four save slots in use as the card's rows; the card's path and the slots' numbers.
pub fn export_slots(ids: &[u32]) -> Result<(String, Vec<usize>), String> {
    let file = crate::read_save(&crate::save_file()).ok_or("there is no save file yet")?;
    let (numbers, rows): (Vec<usize>, Vec<Slot>) = file.slots.iter().enumerate().filter_map(|(k, s)| Some((k + 1, loadable(s, ids)?))).take(ROWS).unzip();
    if rows.is_empty() {
        return Err("no save slot is in use".into());
    }
    Ok((write_card(&rows)?, numbers))
}

/// The card in File Explorer, unless a test moved it.
pub fn show(path: &str) {
    if std::env::var_os("NEOPETS_CARD_FILE").is_none() {
        crate::report_send::reveal(std::path::Path::new(path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(a: i32, b: i32, tag: u8) -> Slot {
        let mut s = Slot::empty();
        s.set_key(0, a);
        s.set_key(1, b);
        s.0[0x300] = tag;
        s
    }

    #[test]
    fn only_saves_the_original_can_load() {
        let ids = [5, 9];
        // A known world in E; the transition may be any id that is not negative.
        let mut s = slot(0xFFFF, 9, 0);
        s.set_key(2, 0xFFFF);
        assert_eq!(loadable(&s, &ids).map(|s| s.key(2)), Some(-1));
        assert!(loadable(&slot(5, 0xFFFF, 0), &ids).is_none());
        assert!(loadable(&slot(5, -1, 0), &ids).is_none());
        assert!(loadable(&slot(-1, 9, 0), &ids).is_none());
    }

    #[test]
    fn the_newest_four_stay_on_the_card() {
        let mut old = SaveFile::empty();
        for k in 0..4 {
            old.slots[k] = slot(5, 9, k as u8 + 1);
        }
        let tags = |v: Vec<Slot>| v.iter().map(|s| s.0[0x300]).collect::<Vec<_>>();
        assert_eq!(tags(stacked(slot(5, 9, 7), Some(&old))), [7, 1, 2, 3]);
        // A save already there moves up and is not there twice.
        assert_eq!(tags(stacked(slot(5, 9, 3), Some(&old))), [3, 1, 2, 4]);
        assert_eq!(tags(stacked(slot(5, 9, 7), None)), [7]);
    }
}
