//! A test tool of this build (the original has no such thing): a save state or the save slots put on
//! a memory card image, so the original can load them in the player's emulator for comparison.
//! F9's list shows the card's four saves; 1 to 4 put the picked state on one of them.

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

/// Write `rows` as the card's whole save file. A card that was there is kept beside it as `.bak`, and
/// the save file alone as `.saves`, so a card moved into the emulator's folder is still known here.
fn write_card(rows: &[Slot]) -> Result<String, String> {
    let path = card_file();
    let bytes: Vec<u8> = (0..ROWS).flat_map(|k| rows.get(k).cloned().unwrap_or_default().0).collect();
    let (year, month, day, hour, minute, second) = crate::clock(9 * 3600);
    let stamp = memcard::Stamp { year: year as u16, month: month as u8, day: day as u8, hour: hour as u8, minute: minute as u8, second: second as u8 };
    let card = memcard::game_card(bytes.clone(), stamp)?;
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if std::path::Path::new(&path).exists() {
        std::fs::copy(&path, format!("{path}.bak")).map_err(|e| e.to_string())?;
    }
    std::fs::write(format!("{path}.saves"), bytes).map_err(|e| e.to_string())?;
    std::fs::write(&path, card).map_err(|e| e.to_string())?;
    Ok(path)
}

/// The card's four saves now (empty ones with no card yet). A file that is no such card is an error,
/// so it is never written over.
fn read_card() -> Result<Vec<Slot>, String> {
    let path = card_file();
    let Ok(card) = std::fs::read(&path) else {
        return Ok(crate::read_save(&format!("{path}.saves")).map_or(vec![Slot::empty(); ROWS], |f| f.slots[..ROWS].to_vec()));
    };
    let save = memcard::read_file(&card, memcard::FOLDER, memcard::SAVE_NAME).and_then(|b| SaveFile::parse(&b).ok());
    Ok(save.ok_or(format!("{path} holds no saves this game can read"))?.slots[..ROWS].to_vec())
}

/// Save state `id` as the card's save `row` (0 to 3), over what was there; the others stay.
pub fn put_state(id: &str, row: usize, ids: &[u32]) -> Result<String, String> {
    let file = crate::read_save(&format!("{}/{id}.bin", crate::states_dir())).ok_or("that state's files are gone")?;
    let slot = loadable(&file.slots[0], ids).ok_or("the original cannot load a save made there")?;
    let mut rows = read_card()?;
    *rows.get_mut(row).ok_or("the card has four saves")? = slot;
    write_card(&rows)
}

/// The card's save `row` emptied.
pub fn empty_row(row: usize) -> Result<String, String> {
    let mut rows = read_card()?;
    *rows.get_mut(row).ok_or("the card has four saves")? = Slot::empty();
    write_card(&rows)
}

/// The first four save slots in use as the card's saves; the card's path and the slots' numbers.
pub fn put_slots(ids: &[u32]) -> Result<(String, Vec<usize>), String> {
    let file = crate::read_save(&crate::save_file()).ok_or("there is no save file yet")?;
    let (numbers, rows): (Vec<usize>, Vec<Slot>) = file.slots.iter().enumerate().filter_map(|(k, s)| Some((k + 1, loadable(s, ids)?))).take(ROWS).unzip();
    if rows.is_empty() {
        return Err("no save slot is in use".into());
    }
    read_card()?;
    Ok((write_card(&rows)?, numbers))
}

/// What a save of the card is called: the state or save slot it was made from, then its place and date.
fn label(row: &Slot, known: &[(String, Slot)]) -> String {
    if row.is_empty() {
        return "(empty)".into();
    }
    let name = known.iter().find(|(_, s)| s.0 == row.0).map_or("(not from this list)", |(n, _)| n);
    let text = |o: usize, n: usize| String::from_utf8_lossy(row.text(o, n)).into_owned();
    format!("{name}   ({}, {})", text(save::at::LOCATION, 59), text(save::at::DATE, 15))
}

/// The four saves of the card as F9's list shows them; `states` are the ids and names of its rows.
pub fn card_lines<'a>(states: impl Iterator<Item = (&'a str, &'a str)>, ids: &[u32]) -> Vec<String> {
    let rows = match read_card() {
        Ok(rows) => rows,
        Err(e) => return vec![e],
    };
    let states = states.filter_map(|(id, name)| Some((name.to_string(), crate::read_save(&format!("{}/{id}.bin", crate::states_dir()))?.slots.into_iter().next()?)));
    let slots = crate::read_save(&crate::save_file()).into_iter().flat_map(|f| f.slots).enumerate().map(|(k, s)| (format!("save slot {}", k + 1), s));
    let known: Vec<(String, Slot)> = states.chain(slots).filter_map(|(n, s)| Some((n, loadable(&s, ids)?))).collect();
    rows.iter().enumerate().map(|(k, r)| format!("{}  {}", k + 1, label(r, &known))).collect()
}

/// The card's path if it has saves; the file is made again when it was moved away.
pub fn made() -> Option<String> {
    let path = card_file();
    if std::path::Path::new(&path).exists() {
        return Some(path);
    }
    let rows = read_card().ok().filter(|r| r.iter().any(|s| !s.is_empty()))?;
    write_card(&rows).ok()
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
    fn a_card_save_is_named_by_what_it_was_made_from() {
        let mut a = slot(5, 9, 1);
        a.set_text(save::at::LOCATION, 59, b"Here");
        a.set_date(b"12.02.26 11:00");
        let known = [("other".to_string(), slot(5, 9, 2)), ("save15".to_string(), a.clone())];
        assert_eq!(label(&a, &known), "save15   (Here, 12.02.26 11:00)");
        a.0[0x300] = 3;
        assert!(label(&a, &known).starts_with("(not from this list)"));
        assert_eq!(label(&Slot::empty(), &known), "(empty)");
    }
}
