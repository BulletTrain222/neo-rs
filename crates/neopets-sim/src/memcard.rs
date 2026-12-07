//! Console memory card images, a feature of this build (the original has no such thing): an 8 MB
//! card made holding one save folder (the F9 test tool), a card's files read (the import of the
//! original's saves), and the game's save put on a card the player already has, beside whatever
//! else it holds (the export of this build's saves; the user's request of 2026-12-07).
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

/// Cluster `cluster` (counted from the card's start) set to `data`, the rest of it zero. `stride` is
/// the bytes of a page in the image: with the spare area (PAGE + SPARE), each page gets its check
/// bytes there.
fn write_cluster(card: &mut [u8], stride: usize, cluster: usize, data: &[u8]) {
    let mut full = [0u8; CLUSTER];
    full[..data.len()].copy_from_slice(data);
    for (p, page) in full.chunks(PAGE).enumerate() {
        let at = (2 * cluster + p) * stride;
        card[at..at + PAGE].copy_from_slice(page);
        if stride > PAGE {
            let spare = &mut card[at + PAGE..at + PAGE + SPARE];
            spare.fill(0);
            for (k, part) in page.chunks(128).enumerate() {
                spare[3 * k..3 * k + 3].copy_from_slice(&ecc(part));
            }
        }
    }
}

fn read_cluster(card: &[u8], stride: usize, cluster: usize) -> Option<Vec<u8>> {
    let mut v = Vec::with_capacity(CLUSTER);
    for p in 0..2 {
        let at = (2 * cluster + p) * stride;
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
            write_cluster(card, PAGE + SPARE, ALLOC + first + k, part);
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
        write_cluster(&mut card, PAGE + SPARE, FAT + k, &words(part));
    }
    let mut indirect = vec![CHAIN_END; CLUSTER / 4];
    for (k, w) in indirect.iter_mut().take(FAT_CLUSTERS).enumerate() {
        *w = (FAT + k) as u32;
    }
    write_cluster(&mut card, PAGE + SPARE, INDIRECT, &words(&indirect));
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
    write_cluster(&mut card, PAGE + SPARE, 0, &sb);
    Ok(card)
}

/// A file of a folder of the root of a card image, by the names; None when the image is no such
/// card or the file is not there.
pub fn read_file(card: &[u8], folder: &str, name: &str) -> Option<Vec<u8>> {
    Card::open(card.to_vec())?.file(folder, name)
}

/// The name of a directory entry: its bytes up to the first zero.
fn name_of(e: &[u8]) -> &[u8] {
    let n = &e[0x40..0x60];
    &n[..n.iter().position(|&b| b == 0).unwrap_or(32)]
}

/// The live entry named `want` of a directory's entries (the mode's exists bit set).
fn find(entries: &[Vec<u8>], want: &str) -> Option<usize> {
    entries.iter().position(|e| e[1] & 0x80 != 0 && name_of(e) == want.as_bytes())
}

/// A card image opened to read its files and to put the game's save on it in place. The
/// superblock gives the card's size and tables (any size whose pages are 512 bytes, two to a
/// cluster); its pages have the spare area when the image is that size.
pub struct Card {
    bytes: Vec<u8>,
    /// Bytes of a page in the image: PAGE, or PAGE + SPARE.
    stride: usize,
    alloc: usize,
    alloc_end: usize,
    /// The root directory's first cluster (counted from `alloc`, as all chains are).
    root: u32,
    /// The indirect tables' clusters.
    indirect: [u32; 32],
}

/// What can go wrong putting the save on a card, in the player's words.
const BROKEN: &str = "The card's file tables could not be read, so nothing was written to it";

impl Card {
    /// A formatted card image; None for anything else (an unformatted one included).
    pub fn open(bytes: Vec<u8>) -> Option<Card> {
        if !bytes.starts_with(b"Sony PS2 Memory Card Format ") {
            return None;
        }
        let half = |o: usize| Some(u16::from_le_bytes(bytes.get(o..o + 2)?.try_into().ok()?));
        if half(0x28)? as usize != PAGE || half(0x2A)? != 2 {
            return None;
        }
        let clusters = get32(&bytes, 0x30)? as usize;
        let stride = [PAGE + SPARE, PAGE].into_iter().find(|s| bytes.len() == clusters * 2 * s)?;
        let (alloc, alloc_end, root) = (get32(&bytes, 0x34)? as usize, get32(&bytes, 0x38)? as usize, get32(&bytes, 0x3C)?);
        if alloc + alloc_end > clusters {
            return None;
        }
        let mut indirect = [0u32; 32];
        for (k, w) in indirect.iter_mut().enumerate() {
            *w = get32(&bytes, 0x50 + 4 * k)?;
        }
        Some(Card { bytes, stride, alloc, alloc_end, root, indirect })
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    fn cluster(&self, c: usize) -> Option<Vec<u8>> {
        read_cluster(&self.bytes, self.stride, c)
    }

    fn put_cluster(&mut self, c: usize, data: &[u8]) -> Option<()> {
        if (2 * c + 2) * self.stride > self.bytes.len() {
            return None;
        }
        write_cluster(&mut self.bytes, self.stride, c, data);
        Some(())
    }

    /// Where the allocation table keeps chain cluster `n`'s word: a cluster of the card and the
    /// byte in it (through the indirect table, 256 words a cluster).
    fn fat_at(&self, n: usize) -> Option<(usize, usize)> {
        let per = CLUSTER / 4;
        let table = n / per;
        let indirect = *self.indirect.get(table / per)? as usize;
        let at = get32(&self.cluster(indirect)?, 4 * (table % per))? as usize;
        Some((at, 4 * (n % per)))
    }

    fn fat(&self, n: usize) -> Option<u32> {
        let (c, o) = self.fat_at(n)?;
        get32(&self.cluster(c)?, o)
    }

    fn set_fat(&mut self, n: usize, v: u32) -> Option<()> {
        let (c, o) = self.fat_at(n)?;
        let mut d = self.cluster(c)?;
        put32(&mut d, o, v);
        self.put_cluster(c, &d)
    }

    /// The first `n` clusters of the chain from `first`; None when it is shorter or a word of it
    /// is not a used one.
    fn chain(&self, first: u32, n: usize) -> Option<Vec<usize>> {
        let mut v = Vec::with_capacity(n);
        let mut c = first;
        while v.len() < n {
            if c == CHAIN_END || c as usize >= self.alloc_end {
                return None;
            }
            v.push(c as usize);
            let w = self.fat(c as usize)?;
            c = if w == CHAIN_END {
                w
            } else if w & USED != 0 {
                w & FREE
            } else {
                return None;
            };
        }
        Some(v)
    }

    fn read(&self, first: u32, length: usize) -> Option<Vec<u8>> {
        let mut v = Vec::with_capacity(length);
        for c in self.chain(first, length.div_ceil(CLUSTER))? {
            v.extend(self.cluster(self.alloc + c)?);
        }
        v.truncate(length);
        Some(v)
    }

    /// `data` written over the chain from `first`, which is long enough for it.
    fn overwrite(&mut self, first: u32, data: &[u8]) -> Option<()> {
        for (c, part) in self.chain(first, data.len().div_ceil(CLUSTER))?.into_iter().zip(data.chunks(CLUSTER)) {
            self.put_cluster(self.alloc + c, part)?;
        }
        Some(())
    }

    /// The `count` entries of the directory from `first`.
    fn entries(&self, first: u32, count: usize) -> Option<Vec<Vec<u8>>> {
        Some(self.read(first, count.min(self.alloc_end * 2) * PAGE)?.chunks(PAGE).map(<[u8]>::to_vec).collect())
    }

    /// Entry `k` of the directory from `first` set to `e`.
    fn put_entry(&mut self, first: u32, k: usize, e: &[u8]) -> Option<()> {
        let c = *self.chain(first, k / 2 + 1)?.last()?;
        let mut d = self.cluster(self.alloc + c)?;
        d[(k % 2) * PAGE..(k % 2 + 1) * PAGE].copy_from_slice(e);
        self.put_cluster(self.alloc + c, &d)
    }

    /// The root's entries.
    fn root_entries(&self) -> Option<Vec<Vec<u8>>> {
        let count = get32(&self.read(self.root, PAGE)?, 4)? as usize;
        self.entries(self.root, count)
    }

    /// A file of a folder of the root, by the names.
    pub fn file(&self, folder: &str, name: &str) -> Option<Vec<u8>> {
        let root = self.root_entries()?;
        let f = &root[find(&root, folder)?];
        let files = self.entries(get32(f, 0x10)?, get32(f, 4)? as usize)?;
        let e = &files[find(&files, name)?];
        self.read(get32(e, 0x10)?, (get32(e, 4)? as usize).min(self.bytes.len()))
    }

    /// The first `n` free clusters, or how short the card is.
    fn free(&self, n: usize) -> Result<Vec<usize>, String> {
        let mut v = Vec::with_capacity(n);
        for c in 0..self.alloc_end {
            if v.len() == n {
                break;
            }
            if self.fat(c).ok_or(BROKEN)? & USED == 0 {
                v.push(c);
            }
        }
        if v.len() < n {
            return Err(format!("The card is too full: it needs {} KB free and has {} KB", n, v.len()));
        }
        Ok(v)
    }

    /// `data` in a new chain of the clusters `free` gives; its first cluster (CHAIN_END when empty).
    fn new_chain(&mut self, free: &mut impl Iterator<Item = usize>, data: &[u8]) -> Option<u32> {
        let clusters: Vec<usize> = free.take(data.len().div_ceil(CLUSTER)).collect();
        if clusters.len() < data.len().div_ceil(CLUSTER) {
            return None;
        }
        for (k, part) in data.chunks(CLUSTER).enumerate() {
            self.put_cluster(self.alloc + clusters[k], part)?;
            self.set_fat(clusters[k], clusters.get(k + 1).map_or(CHAIN_END, |&n| USED | n as u32))?;
        }
        Some(clusters.first().map_or(CHAIN_END, |&c| c as u32))
    }

    /// A place for one more entry in the directory from `first` that has `count`: a dead entry
    /// (one deleted) when there is one, else a new last entry, with a cluster added to the chain
    /// when that entry starts one. Returns the place and whether it is a new last entry.
    fn make_room(&mut self, first: u32, entries: &[Vec<u8>], free: &mut impl Iterator<Item = usize>) -> Option<(usize, bool)> {
        if let Some(k) = entries.iter().position(|e| e[1] & 0x80 == 0) {
            return Some((k, false));
        }
        let count = entries.len();
        if count % 2 == 0 && self.chain(first, count / 2 + 1).is_none() {
            let last = *self.chain(first, count / 2)?.last()?;
            let new = free.next()?;
            self.put_cluster(self.alloc + new, &[])?;
            self.set_fat(new, CHAIN_END)?;
            self.set_fat(last, USED | new as u32)?;
        }
        Some((count, true))
    }

    /// Put `save` (the game's whole save file) on the card: over the save file in the game's
    /// folder when there is one, added to the folder when it has none, else in a new folder made
    /// as the game makes it (game_card's four files). Nothing else on the card changes. Returns
    /// whether the folder was made.
    pub fn put_save(&mut self, save: &[u8], time: Stamp) -> Result<bool, String> {
        let t = time.bytes();
        let root = self.root_entries().ok_or(BROKEN)?;
        if let Some(fi) = find(&root, FOLDER) {
            let (count, first) = (get32(&root[fi], 4).ok_or(BROKEN)? as usize, get32(&root[fi], 0x10).ok_or(BROKEN)?);
            let folder = self.entries(first, count).ok_or(BROKEN)?;
            if let Some(si) = find(&folder, SAVE_NAME) {
                let mut e = folder[si].clone();
                if get32(&e, 4) != Some(save.len() as u32) {
                    return Err("The Neopets save already on the card is not the size the game makes, so nothing was written to it".into());
                }
                self.overwrite(get32(&e, 0x10).ok_or(BROKEN)?, save).ok_or(BROKEN)?;
                e[0x18..0x20].copy_from_slice(&t);
                self.put_entry(first, si, &e).ok_or(BROKEN)?;
                return Ok(false);
            }
            let mut free = self.free(save.len().div_ceil(CLUSTER) + 1)?.into_iter();
            let start = self.new_chain(&mut free, save).ok_or(BROKEN)?;
            let (at, last) = self.make_room(first, &folder, &mut free).ok_or(BROKEN)?;
            self.put_entry(first, at, &entry(&Entry { mode: MODE_FILE, length: save.len() as u32, cluster: start, index: 0, name: SAVE_NAME }, t)).ok_or(BROKEN)?;
            if last {
                let mut f = root[fi].clone();
                put32(&mut f, 4, count as u32 + 1);
                f[0x18..0x20].copy_from_slice(&t);
                self.put_entry(self.root, fi, &f).ok_or(BROKEN)?;
            }
            return Ok(false);
        }
        let mut files = game_files();
        files.push((SAVE_NAME, save.to_vec()));
        let dir_clusters = ((2 + files.len()) * PAGE).div_ceil(CLUSTER);
        let need = files.iter().map(|f| f.1.len().div_ceil(CLUSTER)).sum::<usize>() + dir_clusters + 1;
        let mut free = self.free(need)?.into_iter();
        let (fi, last) = self.make_room(self.root, &root, &mut free).ok_or(BROKEN)?;
        // The folder: ".", holding the way back to its own entry in the root, "..", and the files.
        let mut dir = Vec::new();
        dir.extend(entry(&Entry { mode: MODE_DIR, length: 0, cluster: self.root, index: fi as u32, name: "." }, t));
        dir.extend(entry(&Entry { mode: MODE_DIR, length: 0, cluster: 0, index: 0, name: ".." }, t));
        for (name, data) in &files {
            let start = self.new_chain(&mut free, data).ok_or(BROKEN)?;
            dir.extend(entry(&Entry { mode: MODE_FILE, length: data.len() as u32, cluster: start, index: 0, name }, t));
        }
        let start = self.new_chain(&mut free, &dir).ok_or(BROKEN)?;
        self.put_entry(self.root, fi, &entry(&Entry { mode: MODE_DIR, length: 2 + files.len() as u32, cluster: start, index: 0, name: FOLDER }, t)).ok_or(BROKEN)?;
        if last {
            let mut dot = root[0].clone();
            put32(&mut dot, 4, root.len() as u32 + 1);
            self.put_entry(self.root, 0, &dot).ok_or(BROKEN)?;
        }
        Ok(true)
    }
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
    let mut files = game_files();
    files.push((SAVE_NAME, save));
    card(FOLDER, &files, time)
}

/// The save folder's three files other than the save, in the order the game makes them: the
/// description, the 100-byte file named like the folder, and the icon (SPEC-0025 Create directory
/// job; the icon is this build's cube).
pub fn game_files() -> Vec<(&'static str, Vec<u8>)> {
    vec![("icon.sys", icon_sys()), (FOLDER, vec![0; 100]), ("icon1.ico", cube_icon())]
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
        let root = read_cluster(&c, PAGE + SPARE, 41 + 1).unwrap();
        assert_eq!(&root[0x40..0x4E], FOLDER.as_bytes());
        assert_eq!((root[0x04], &root[0x08..0x10]), (6, &[0, 5, 4, 23, 2, 12, 0xEA, 0x07][..]));
        assert!(game_card(vec![0; 5], t).is_err());
    }

    /// Every cluster the allocation table marks used is in exactly one chain of a live entry (or
    /// of the root), and every chain's clusters are marked used.
    fn tables_agree(c: &Card) {
        let mut seen = vec![false; c.alloc_end];
        let mark = |first: u32, length: usize, seen: &mut Vec<bool>| {
            for k in c.chain(first, length.div_ceil(CLUSTER)).expect("a chain") {
                assert!(!seen[k], "cluster {k} in two chains");
                seen[k] = true;
            }
        };
        let root = c.root_entries().unwrap();
        mark(c.root, root.len() * PAGE, &mut seen);
        for d in root.iter().skip(2).filter(|e| e[1] & 0x80 != 0) {
            let (count, first) = (get32(d, 4).unwrap() as usize, get32(d, 0x10).unwrap());
            mark(first, count * PAGE, &mut seen);
            for f in c.entries(first, count).unwrap().iter().skip(2).filter(|e| e[1] & 0x80 != 0 && get32(e, 4) != Some(0)) {
                mark(get32(f, 0x10).unwrap(), get32(f, 4).unwrap() as usize, &mut seen);
            }
        }
        for (k, &s) in seen.iter().enumerate() {
            assert_eq!(c.fat(k).unwrap() & USED != 0, s, "cluster {k}");
        }
    }

    fn save(tag: u8) -> Vec<u8> {
        (0..crate::save::ORIGINAL_FILE_SIZE).map(|k| (k as u8).wrapping_mul(3) ^ tag).collect()
    }

    #[test]
    fn the_save_goes_on_a_card_beside_another_games() {
        let t = Stamp { year: 2026, month: 12, day: 7, hour: 10, minute: 0, second: 0 };
        let other: Vec<u8> = (0..5000).map(|k| (k % 251) as u8).collect();
        let mut c = Card::open(card("BASLUS-00000GAME", &[("data.bin", other.clone())], t).unwrap()).unwrap();
        tables_agree(&c);
        // No folder: it is made with the game's four files, after the other game's.
        assert_eq!(c.put_save(&save(1), t), Ok(true));
        tables_agree(&c);
        assert_eq!(c.file(FOLDER, SAVE_NAME), Some(save(1)));
        assert_eq!(c.file(FOLDER, "icon.sys").map(|b| b.len()), Some(964));
        assert_eq!(c.file("BASLUS-00000GAME", "data.bin"), Some(other.clone()));
        assert_eq!(c.root_entries().unwrap().len(), 4);
        // The folder there: the save is written over in place, nothing else moves.
        let used = (0..c.alloc_end).filter(|&k| c.fat(k).unwrap() & USED != 0).count();
        assert_eq!(c.put_save(&save(2), t), Ok(false));
        tables_agree(&c);
        assert_eq!(c.file(FOLDER, SAVE_NAME), Some(save(2)));
        assert_eq!((0..c.alloc_end).filter(|&k| c.fat(k).unwrap() & USED != 0).count(), used);
        assert_eq!(c.file("BASLUS-00000GAME", "data.bin"), Some(other));
        // It reads back the same through the image, and every written page has its check bytes.
        let bytes = c.into_bytes();
        assert_eq!(read_file(&bytes, FOLDER, SAVE_NAME), Some(save(2)));
        for page in bytes.chunks(528).filter(|p| p.iter().any(|&b| b != 0xFF)) {
            for k in 0..4 {
                assert_eq!(page[512 + 3 * k..515 + 3 * k], ecc(&page[128 * k..128 * k + 128]));
            }
        }
        // The same card without its spare areas reads and takes the save too.
        let bare: Vec<u8> = bytes.chunks(528).flat_map(|p| p[..512].to_vec()).collect();
        let mut c = Card::open(bare).unwrap();
        assert_eq!(c.put_save(&save(3), t), Ok(false));
        assert_eq!(read_file(&c.into_bytes(), FOLDER, SAVE_NAME), Some(save(3)));
    }

    #[test]
    fn a_folder_without_its_save_a_dead_entry_and_a_full_card() {
        let t = Stamp::default();
        // The folder with only its icon files: the save is added as a new last entry (a new
        // cluster for the folder's chain, as two entries fill one), and the folder's count grows.
        let mut c = Card::open(card(FOLDER, &[("icon.sys", icon_sys()), ("icon1.ico", vec![7; 3000])], t).unwrap()).unwrap();
        assert_eq!(c.put_save(&save(4), t), Ok(false));
        tables_agree(&c);
        assert_eq!(c.file(FOLDER, SAVE_NAME), Some(save(4)));
        let root = c.root_entries().unwrap();
        assert_eq!(get32(&root[2], 4), Some(5));
        // A deleted folder's entry in the root is used again for the new folder.
        let mut c = Card::open(card("DELETED", &[("x", vec![1; 10])], t).unwrap()).unwrap();
        let mut dead = c.root_entries().unwrap()[2].clone();
        dead[1] &= 0x7F;
        c.put_entry(c.root, 2, &dead).unwrap();
        // Its clusters freed, as the console does when it deletes.
        for k in [2, 3, 4] {
            c.set_fat(k, FREE).unwrap();
        }
        assert_eq!(c.put_save(&save(5), t), Ok(true));
        tables_agree(&c);
        assert_eq!((c.root_entries().unwrap().len(), c.file(FOLDER, SAVE_NAME)), (3, Some(save(5))));
        // A card with too little room is left as it was.
        let big = vec![0; (ALLOC_END - 60) * CLUSTER];
        let full = card("BIG", &[("big", big)], t).unwrap();
        let mut c = Card::open(full.clone()).unwrap();
        assert!(c.put_save(&save(6), t).unwrap_err().starts_with("The card is too full"));
        assert!(c.into_bytes() == full);
        // An unformatted card is no card, and a save of the wrong size on the card is not written over.
        assert!(Card::open(vec![0xFF; CARD_SIZE]).is_none());
        let mut c = Card::open(card(FOLDER, &[(SAVE_NAME, vec![0; 100])], t).unwrap()).unwrap();
        assert!(c.put_save(&save(7), t).is_err());
    }
}
