//! A test tool of this build (the original has no such thing): an 8 MB console memory card image
//! holding one save folder, so a save made here can be loaded by the original in an emulator.
//!
//! The card layout is the public one ("PlayStation 2 Memory Card File System", Ross Ridge, public
//! domain). The folder and its files are SPEC-0025's (Card save header, Create directory job). The
//! icon is this build's own plain cube: nothing here comes from the disc.

const PAGE: usize = 512;
const SPARE: usize = 16;
/// Two pages make a cluster, 16 pages an erase block.
const CLUSTER: usize = 2 * PAGE;
const CLUSTERS: usize = 8192;
/// The indirect table's cluster, then the 32 clusters of the allocation table.
const INDIRECT: usize = 8;
const FAT: usize = INDIRECT + 1;
const FAT_CLUSTERS: usize = CLUSTERS * 4 / CLUSTER;
/// The first allocatable cluster; chains and entries count from it.
const ALLOC: usize = FAT + FAT_CLUSTERS;
/// The allocatable clusters end before the two backup blocks (8 clusters each).
const ALLOC_END: usize = CLUSTERS - ALLOC - 16;
/// The whole image: 16384 pages, each with its spare area.
pub const CARD_SIZE: usize = CLUSTERS * 2 * (PAGE + SPARE);

const CHAIN_END: u32 = 0xFFFF_FFFF;
const USED: u32 = 0x8000_0000;
const FREE: u32 = 0x7FFF_FFFF;
const MODE_DIR: u16 = 0x8427;
const MODE_ROOT_UP: u16 = 0xA426;
const MODE_FILE: u16 = 0x8497;

/// The save folder's name on the card, and the save file's (SPEC-0025).
pub const FOLDER: &str = "BASCUS-97367-0";
pub const SAVE_NAME: &str = "savegame.01";

/// A time of day as the card stores it (Japan time).
#[derive(Clone, Copy, Debug, Default)]
pub struct Stamp {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl Stamp {
    fn bytes(self) -> [u8; 8] {
        let y = self.year.to_le_bytes();
        [0, self.second, self.minute, self.hour, self.day, self.month, y[0], y[1]]
    }
}

/// The three check bytes of 128 data bytes: the column parities (even groups in the low nibble, odd
/// in the high one), then the even and the odd line parities, all inverted.
fn ecc(data: &[u8]) -> [u8; 3] {
    const COLUMNS: [u8; 7] = [0x55, 0x33, 0x0F, 0x00, 0xAA, 0xCC, 0xF0];
    let mut e = [0x77u8, 0x7F, 0x7F];
    for (i, &b) in data.iter().enumerate() {
        for (k, m) in COLUMNS.iter().enumerate() {
            e[0] ^= ((b & m).count_ones() as u8 & 1) << k;
        }
        if b.count_ones() & 1 == 1 {
            e[1] ^= !(i as u8) & 0x7F;
            e[2] ^= i as u8;
        }
    }
    e
}

fn write_cluster(card: &mut [u8], cluster: usize, data: &[u8]) {
    let mut full = [0u8; CLUSTER];
    full[..data.len()].copy_from_slice(data);
    for (p, page) in full.chunks(PAGE).enumerate() {
        let at = (2 * cluster + p) * (PAGE + SPARE);
        card[at..at + PAGE].copy_from_slice(page);
        let spare = &mut card[at + PAGE..at + PAGE + SPARE];
        spare.fill(0);
        for (k, part) in page.chunks(128).enumerate() {
            spare[3 * k..3 * k + 3].copy_from_slice(&ecc(part));
        }
    }
}

fn read_cluster(card: &[u8], cluster: usize) -> Option<Vec<u8>> {
    let mut v = Vec::with_capacity(CLUSTER);
    for p in 0..2 {
        let at = (2 * cluster + p) * (PAGE + SPARE);
        v.extend_from_slice(card.get(at..at + PAGE)?);
    }
    Some(v)
}

fn put32(b: &mut [u8], o: usize, v: u32) {
    b[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

fn get32(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

struct Entry<'a> {
    mode: u16,
    length: u32,
    cluster: u32,
    /// Only a save folder's "." has one: its own place in the parent.
    index: u32,
    name: &'a str,
}

fn entry(e: &Entry, time: [u8; 8]) -> [u8; PAGE] {
    let mut b = [0u8; PAGE];
    b[0..2].copy_from_slice(&e.mode.to_le_bytes());
    put32(&mut b, 0x04, e.length);
    b[0x08..0x10].copy_from_slice(&time);
    put32(&mut b, 0x10, e.cluster);
    put32(&mut b, 0x14, e.index);
    b[0x18..0x20].copy_from_slice(&time);
    let n = e.name.as_bytes();
    b[0x40..0x40 + n.len()].copy_from_slice(n);
    b
}

/// A formatted card with `folder` in its root, holding `files` in that order.
pub fn card(folder: &str, files: &[(&str, Vec<u8>)], time: Stamp) -> Result<Vec<u8>, String> {
    if std::iter::once(folder).chain(files.iter().map(|f| f.0)).any(|n| n.len() > 31) {
        return Err("A name is too long for the card".into());
    }
    let time = time.bytes();
    let mut card = vec![0xFF; CARD_SIZE];
    let mut fat = vec![FREE; CLUSTERS];
    // Past the allocatable clusters nothing is ever free.
    fat[ALLOC_END..].fill(CHAIN_END);
    let mut next = 0usize;
    // Each thing written is one run of clusters; an empty file has none.
    let mut put = |card: &mut Vec<u8>, data: &[u8]| -> Result<u32, String> {
        let first = next;
        let n = data.len().div_ceil(CLUSTER);
        if first + n > ALLOC_END {
            return Err("The card is full".into());
        }
        for (k, part) in data.chunks(CLUSTER).enumerate() {
            write_cluster(card, ALLOC + first + k, part);
            fat[first + k] = if k + 1 == n { CHAIN_END } else { USED | (first + k + 1) as u32 };
        }
        next += n;
        Ok(if n == 0 { CHAIN_END } else { first as u32 })
    };
    // The root: its own entry, "..", and the save folder (its clusters come right after the root's).
    let root_clusters = (3 * PAGE).div_ceil(CLUSTER) as u32;
    let mut root = Vec::new();
    root.extend(entry(&Entry { mode: MODE_DIR, length: 3, cluster: 0, index: 0, name: "." }, time));
    root.extend(entry(&Entry { mode: MODE_ROOT_UP, length: 0, cluster: 0, index: 0, name: ".." }, time));
    root.extend(entry(&Entry { mode: MODE_DIR, length: 2 + files.len() as u32, cluster: root_clusters, index: 0, name: folder }, time));
    put(&mut card, &root)?;
    // The folder: ".", holding the way back to the root (entry 2 of cluster 0), "..", and the files.
    let folder_clusters = ((2 + files.len()) * PAGE).div_ceil(CLUSTER) as u32;
    let mut dir = Vec::new();
    dir.extend(entry(&Entry { mode: MODE_DIR, length: 0, cluster: 0, index: 2, name: "." }, time));
    dir.extend(entry(&Entry { mode: MODE_DIR, length: 0, cluster: 0, index: 0, name: ".." }, time));
    let mut at = root_clusters + folder_clusters;
    for (name, data) in files {
        let cluster = if data.is_empty() { CHAIN_END } else { at };
        dir.extend(entry(&Entry { mode: MODE_FILE, length: data.len() as u32, cluster, index: 0, name }, time));
        at += data.len().div_ceil(CLUSTER) as u32;
    }
    put(&mut card, &dir)?;
    for (_, data) in files {
        put(&mut card, data)?;
    }
    // The allocation table, its indirect table and the superblock.
    let words = |v: &[u32]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    for (k, part) in fat.chunks(CLUSTER / 4).enumerate() {
        write_cluster(&mut card, FAT + k, &words(part));
    }
    let mut indirect = vec![CHAIN_END; CLUSTER / 4];
    for (k, w) in indirect.iter_mut().take(FAT_CLUSTERS).enumerate() {
        *w = (FAT + k) as u32;
    }
    write_cluster(&mut card, INDIRECT, &words(&indirect));
    let mut sb = [0u8; PAGE];
    sb[..28].copy_from_slice(b"Sony PS2 Memory Card Format ");
    sb[0x1C..0x23].copy_from_slice(b"1.2.0.0");
    for (o, v) in [(0x28, PAGE as u16), (0x2A, 2), (0x2C, 16), (0x2E, 0xFF00)] {
        sb[o..o + 2].copy_from_slice(&v.to_le_bytes());
    }
    for (o, v) in [(0x30, CLUSTERS as u32), (0x34, ALLOC as u32), (0x38, ALLOC_END as u32), (0x3C, 0), (0x40, 1023), (0x44, 1022), (0x50, INDIRECT as u32)] {
        put32(&mut sb, o, v);
    }
    sb[0xD0..0x150].fill(0xFF);
    sb[0x150] = 2;
    sb[0x151] = 0x52;
    write_cluster(&mut card, 0, &sb);
    Ok(card)
}

/// A file of a folder of the root of a card image (with spare areas), by the names; None when the
/// image is no such card or the file is not there.
pub fn read_file(card: &[u8], folder: &str, name: &str) -> Option<Vec<u8>> {
    if card.len() != CARD_SIZE || !card.starts_with(b"Sony PS2 Memory Card Format ") {
        return None;
    }
    let alloc = get32(card, 0x34)? as usize;
    let indirect = read_cluster(card, get32(card, 0x50)? as usize)?;
    let chain = |first: u32, length: usize| -> Option<Vec<u8>> {
        let mut v = Vec::new();
        let mut c = first;
        while v.len() < length {
            if c == CHAIN_END {
                return None;
            }
            v.extend(read_cluster(card, alloc + c as usize)?);
            let table = read_cluster(card, get32(&indirect, 4 * (c as usize / 256))? as usize)?;
            let w = get32(&table, 4 * (c as usize % 256))?;
            c = if w == CHAIN_END { w } else if w & USED != 0 { w & FREE } else { return None };
        }
        v.truncate(length);
        Some(v)
    };
    // (length, first cluster) of the live entry `want` of a directory.
    let find = |dir: &[u8], want: &str| {
        dir.chunks(PAGE).find_map(|e| {
            let n = &e[0x40..0x60];
            let n = &n[..n.iter().position(|&b| b == 0).unwrap_or(32)];
            (e[1] & 0x80 != 0 && n == want.as_bytes()).then(|| Some((get32(e, 4)? as usize, get32(e, 0x10)?)))?
        })
    };
    let count = get32(&read_cluster(card, alloc)?, 4)? as usize;
    let (count, first) = find(&chain(0, count.min(CLUSTERS) * PAGE)?, folder)?;
    let (length, first) = find(&chain(first, count.min(CLUSTERS) * PAGE)?, name)?;
    chain(first, length.min(CARD_SIZE))
}

/// The save-description file (964 bytes): the tag, plain colours of this build's own, the title and
/// the icon's name for the three views (SPEC-0025 Card save header, less its 0x40).
fn icon_sys() -> Vec<u8> {
    let mut b = vec![0u8; 964];
    b[..4].copy_from_slice(b"PS2D");
    // The title's second line starts after "Neopets: " (two bytes a letter).
    b[6] = 18;
    put32(&mut b, 0x0C, 0x60);
    for corner in 0..4 {
        for (k, v) in [20u32, 30, 90 + 20 * corner as u32].into_iter().enumerate() {
            put32(&mut b, 0x10 + 16 * corner + 4 * k, v);
        }
    }
    let floats = |b: &mut Vec<u8>, o: usize, v: [f32; 3]| v.iter().enumerate().for_each(|(k, x)| put32(b, o + 4 * k, x.to_bits()));
    for (k, d) in [[0.5, 0.5, 0.5], [0.0, -0.4, -0.1], [-0.5, -0.5, 0.5]].into_iter().enumerate() {
        floats(&mut b, 0x50 + 16 * k, d);
        floats(&mut b, 0x80 + 16 * k, [0.4; 3]);
    }
    floats(&mut b, 0xB0, [0.5; 3]);
    for (k, c) in "Neopets: The Darkest Faerie".bytes().enumerate() {
        // The full-width letters of Shift-JIS, the high byte first.
        let code: u16 = match c {
            b'A'..=b'Z' => 0x8260 + (c - b'A') as u16,
            b'a'..=b'z' => 0x8281 + (c - b'a') as u16,
            b':' => 0x8146,
            _ => 0x8140,
        };
        b[0xC0 + 2 * k..0xC2 + 2 * k].copy_from_slice(&code.to_be_bytes());
    }
    for o in [0x104, 0x144, 0x184] {
        b[o..o + 9].copy_from_slice(b"icon1.ico");
    }
    b
}

/// A plain violet cube as a console icon: one shape, 36 corners, one still frame and an untouched
/// white texture.
fn cube_icon() -> Vec<u8> {
    let mut b = Vec::new();
    for w in [0x0001_0000u32, 1, 7, 1.0f32.to_bits(), 36] {
        b.extend(w.to_le_bytes());
    }
    for axis in 0..3usize {
        for side in [-1i16, 1] {
            for (u, v) in [(-1i16, -1i16), (1, -1), (1, 1), (-1, -1), (1, 1), (-1, 1)] {
                // The winding is turned over on the far sides, so every face looks out.
                let (u, v) = if side < 0 { (v, u) } else { (u, v) };
                let mut p = [0i16; 4];
                let mut n = [0i16; 4];
                p[axis] = 8192 * side;
                p[(axis + 1) % 3] = 8192 * u;
                p[(axis + 2) % 3] = 8192 * v;
                // The icon stands on y 0, and y grows downward.
                p[1] -= 8192;
                n[axis] = 4096 * side;
                for x in p.into_iter().chain(n).chain([0, 0]) {
                    b.extend(x.to_le_bytes());
                }
                b.extend([0x90, 0x60, 0xD0, 0x80]);
            }
        }
    }
    for w in [1u32, 1, 1.0f32.to_bits(), 0, 1, 0, 1, 0, 0, 0, 1.0f32.to_bits()] {
        b.extend(w.to_le_bytes());
    }
    b.extend(std::iter::repeat_n([0xFF, 0xFF], 128 * 128).flatten());
    b
}

/// A card with the game's save folder: its four files, made in the order the game makes them, with
/// `save` (0xC400 bytes) as the save file.
pub fn game_card(save: Vec<u8>, time: Stamp) -> Result<Vec<u8>, String> {
    if save.len() != crate::save::ORIGINAL_FILE_SIZE {
        return Err(format!("The save is {} bytes, not {}", save.len(), crate::save::ORIGINAL_FILE_SIZE));
    }
    card(FOLDER, &[("icon.sys", icon_sys()), (FOLDER, vec![0; 100]), ("icon1.ico", cube_icon()), (SAVE_NAME, save)], time)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_bytes() {
        assert_eq!(ecc(&[0; 128]), [0x77, 0x7F, 0x7F]);
        assert_eq!(ecc(&[0xFF; 128]), [0x77, 0x7F, 0x7F]);
        // Each single bit leaves its own place: the odd groups spell it, the even ones its inverse.
        for i in [0usize, 1, 77, 127] {
            for bit in 0..8u8 {
                let mut d = [0x5Au8; 128];
                let good = ecc(&d);
                d[i] ^= 1 << bit;
                let bad = ecc(&d);
                let x: [u8; 3] = std::array::from_fn(|k| good[k] ^ bad[k]);
                assert_eq!((x[0] >> 4, x[0] & 7), (bit, 7 ^ bit));
                assert_eq!((x[2], x[1]), (i as u8, 0x7F ^ i as u8));
            }
        }
    }

    #[test]
    fn the_card_reads_back() {
        let save: Vec<u8> = (0..crate::save::ORIGINAL_FILE_SIZE).map(|k| (k * 7 + k / 251) as u8).collect();
        let t = Stamp { year: 2026, month: 12, day: 2, hour: 23, minute: 4, second: 5 };
        let c = game_card(save.clone(), t).unwrap();
        assert_eq!(c.len(), 8_650_752);
        assert_eq!(read_file(&c, FOLDER, SAVE_NAME), Some(save));
        assert_eq!(read_file(&c, FOLDER, FOLDER), Some(vec![0; 100]));
        let sys = read_file(&c, FOLDER, "icon.sys").unwrap();
        assert_eq!((sys.len(), &sys[..4], &sys[0xC0..0xC4]), (964, &b"PS2D"[..], &[0x82, 0x6D, 0x82, 0x85][..]));
        let icon = read_file(&c, FOLDER, "icon1.ico").unwrap();
        assert_eq!(icon.len(), 20 + 36 * 24 + 44 + 0x8000);
        assert_eq!(read_file(&c, FOLDER, "other"), None);
        assert_eq!(read_file(&c, "other", SAVE_NAME), None);
        assert_eq!(read_file(&c[1..], FOLDER, SAVE_NAME), None);
        // The geometry words, and the two backup blocks left erased (a card in their middle of a
        // write would not be).
        assert_eq!((get32(&c, 0x34), get32(&c, 0x38)), (Some(41), Some(8135)));
        assert!(c[1022 * 16 * 528..].iter().all(|&b| b == 0xFF));
        // Every page that was written carries the check bytes of its own data.
        for page in c.chunks(528).filter(|p| p.iter().any(|&b| b != 0xFF)) {
            for k in 0..4 {
                assert_eq!(page[512 + 3 * k..515 + 3 * k], ecc(&page[128 * k..128 * k + 128]));
            }
        }
        // The folder is entry 2 of the root: its name, its six entries and its time.
        let root = read_cluster(&c, 41 + 1).unwrap();
        assert_eq!(&root[0x40..0x4E], FOLDER.as_bytes());
        assert_eq!((root[0x04], &root[0x08..0x10]), (6, &[0, 5, 4, 23, 2, 12, 0xEA, 0x07][..]));
        assert!(game_card(vec![0; 5], t).is_err());
    }
}
