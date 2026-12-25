//! Where the effect definition table lives (SPEC-0034 Layout section 2): the type-34 chunk of
//! resource 9. Its records are read by `neopets_sim::effect::EffectTable::parse`.
pub const CHUNK_TYPE: u16 = 34;
/// The resource that holds the shared group (group 3) and its shader list (2.8).
pub const RESOURCE: u32 = 9;

/// The first type-34 chunk payload in a walked top-level chain.
pub fn table_in_chain(bytes: &[u8], chain: &[crate::resource::Chunk]) -> Option<std::ops::Range<usize>> {
    chain.iter().find(|c| c.kind == CHUNK_TYPE).map(|c| c.payload.clone()).filter(|r| r.end <= bytes.len())
}

/// One material group of the resource-9 shader list as the effect sprites draw it (2.8): its
/// decoded texture (None when it does not resolve) and whether it blends additively.
#[derive(Clone, Debug)]
pub struct GroupImage {
    pub image: Option<crate::texture::Image>,
    pub repeat: (bool, bool),
    pub additive: bool,
}

/// Decode every group of the first shader list in a walked chain with its texture chunks.
pub fn group_images(bytes: &[u8], chain: &[crate::resource::Chunk]) -> Result<Vec<GroupImage>, String> {
    images_of(bytes, chain, None)
}

/// The images of these groups alone, in this order (a world pack's list holds the whole level's materials).
pub fn some_group_images(bytes: &[u8], chain: &[crate::resource::Chunk], groups: &[usize]) -> Result<Vec<GroupImage>, String> {
    images_of(bytes, chain, Some(groups))
}

fn images_of(bytes: &[u8], chain: &[crate::resource::Chunk], only: Option<&[usize]>) -> Result<Vec<GroupImage>, String> {
    let lists = crate::material::lists_in_chain(bytes, chain)?;
    let Some(l) = lists.into_iter().find(|l| l.list.is_some()) else { return Ok(Vec::new()) };
    let list = l.list.unwrap();
    let mut memories: Vec<Option<crate::gsmem::GsMemory>> = (0..l.chunks.len()).map(|_| None).collect();
    let groups: Vec<Option<&crate::material::Group>> = match only {
        Some(only) => only.iter().map(|&k| list.groups.get(k)).collect(),
        None => list.groups.iter().map(Some).collect(),
    };
    Ok(groups
        .into_iter()
        .map(|g| {
            let Some(g) = g else { return GroupImage { image: None, repeat: (false, false), additive: false } };
            let image = crate::material::resolve(g, &l.chunks).zip(g.tex0).and_then(|(r, t0)| {
                let mem = memories[r.chunk].get_or_insert_with(|| l.chunks[r.chunk].gs_memory());
                l.chunks[r.chunk].decode_region(mem, r.texture, r.palette, 1 << t0.tw.min(10), 1 << t0.th.min(10)).ok()
            });
            GroupImage { image, repeat: g.repeats(), additive: g.additive() }
        })
        .collect())
}

/// The placed-effect chunk of a world pack (SPEC-0028 section 4; SPEC-0034 section 6).
pub const PLACED_CHUNK: u16 = 39;

/// A placed effect record (0x90 bytes): its frame rows (+0x00, +0x10, the direction +0x20),
/// position (+0x30), effect id (+0x40), zone number (+0x44) and cull (+0x84).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub frame: [[f32; 3]; 3],
    pub position: [f32; 3],
    pub id: i32,
    pub zone: u32,
    pub cull: f32,
    /// The per-placement motion scale S (+0x80; SPEC-0028 section 4, SPEC-0034 section 6).
    pub scale: f32,
}

/// The world packs that hold an effect group of their own (SPEC-0034 section 6, Pack-local effect groups).
pub const PACK_GROUPS: [u32; 4] = [906, 1246, 1250, 1254];

/// The id this build gives definition `k` of world pack `pack`'s own effect group, past every id of resource 9: the
/// group's own ids repeat resource 9's with other contents.
pub fn pack_effect_id(pack: u32, k: usize) -> i32 {
    100_000 + pack as i32 * 32 + k as i32
}

/// The standing effects of a world pack's own effect group: each definition stands at its own frame (+0x00 to +0x3F),
/// shown while the zone in its +0x44 is (SPEC-0034 section 6). Empty for a pack with no such group.
pub fn pack_standing(bytes: &[u8], chain: &[crate::resource::Chunk], pack: u32) -> Vec<Placed> {
    let Some(p) = table_in_chain(bytes, chain).and_then(|r| bytes.get(r)) else { return Vec::new() };
    let f = |at: usize| p.get(at..at + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()));
    let u = |at: usize| p.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let count = |at: usize| u(at).unwrap_or(0).min(100_000) as usize;
    let (children, defs, a, b, c) = (count(0), count(8), count(0xC), count(0x10), count(0x14));
    let table = (0x20 + a * 0x90 + b * 0x90 + c * 0x50 + children * 4 + 15) & !15;
    (0..defs.min(32))
        .filter_map(|k| {
            let entry = table + 4 * k;
            let r = usize::try_from(entry as i64 + u(entry)? as i32 as i64).ok()?;
            let v = |at: usize| Some([f(r + at)?, f(r + at + 4)?, f(r + at + 8)?]);
            let shown = u(r + 0x48)? != 0;
            shown.then_some(Placed { frame: [v(0)?, v(0x10)?, v(0x20)?], position: v(0x30)?, id: pack_effect_id(pack, k), zone: u(r + 0x44)? & 0xFF, cull: f(r + 0x84)?, scale: f(r + 0x80)? })
        })
        .collect()
}

/// The placed-effect records of a walked world pack chain, in slot order (a u32 count at +0,
/// records from +0x10, stride 0x90).
pub fn placed(bytes: &[u8], chain: &[crate::resource::Chunk]) -> Vec<Placed> {
    let Some(c) = chain.iter().find(|c| c.kind == PLACED_CHUNK) else { return Vec::new() };
    let Some(p) = bytes.get(c.payload.clone()) else { return Vec::new() };
    let f = |at: usize| p.get(at..at + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()));
    let u = |at: usize| p.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let n = u(0).unwrap_or(0) as usize;
    (0..n.min(4096))
        .map_while(|i| {
            let r = 0x10 + 0x90 * i;
            let v = |at: usize| Some([f(r + at)?, f(r + at + 4)?, f(r + at + 8)?]);
            Some(Placed { frame: [v(0)?, v(0x10)?, v(0x20)?], position: v(0x30)?, id: u(r + 0x40)? as i32, zone: u(r + 0x44)?, cull: f(r + 0x84)?, scale: f(r + 0x80).unwrap_or(1.0) })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A synthetic group: no children, one node, three definitions (the second one off), one A, B and C record.
    #[test]
    fn a_packs_own_effects_stand_where_their_definitions_say() {
        let mut p = vec![0u8; 0x20 + 0x90 + 0x90 + 0x50];
        for (at, v) in [(4usize, 1u32), (8, 3), (0xC, 1), (0x10, 1), (0x14, 1)] {
            p[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        let table = p.len();
        assert_eq!(table % 16, 0);
        p.resize(table + 0x10, 0);
        for k in 0..3usize {
            let at = p.len();
            let entry = table + 4 * k;
            p[entry..entry + 4].copy_from_slice(&((at - entry) as u32).to_le_bytes());
            let mut d = vec![0u8; 0x90];
            for (o, v) in [(0usize, 1.0f32), (0x14, 1.0), (0x28, 1.0), (0x30, 10.0 + k as f32), (0x34, 2.0), (0x38, -3.0), (0x80, 1.0), (0x84, -1.0)] {
                d[o..o + 4].copy_from_slice(&v.to_le_bytes());
            }
            d[0x44..0x48].copy_from_slice(&(0x305u32).to_le_bytes());
            d[0x48..0x4C].copy_from_slice(&u32::from(k != 1).to_le_bytes());
            p.extend(d);
        }
        let chain = [crate::resource::Chunk { offset: 0, tag: *b"SYN\0", kind: CHUNK_TYPE, extra: 0, size: 0, role_id: 0, payload: 0..p.len() }];
        let s = pack_standing(&p, &chain, 1250);
        assert_eq!(s.iter().map(|e| (e.id, e.position, e.zone)).collect::<Vec<_>>(), [(pack_effect_id(1250, 0), [10.0, 2.0, -3.0], 5), (pack_effect_id(1250, 2), [12.0, 2.0, -3.0], 5)]);
        assert_eq!((s[0].scale, s[0].cull, s[0].frame[1]), (1.0, -1.0, [0.0, 1.0, 0.0]));
        // Another pack's ids are others, and a pack without the chunk has none.
        assert_ne!(pack_effect_id(1246, 3), pack_effect_id(1250, 3));
        assert!(pack_standing(&p, &[], 1250).is_empty());
    }
}
