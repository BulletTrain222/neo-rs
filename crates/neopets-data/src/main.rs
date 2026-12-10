mod inspect_anim;
mod inspect_mesh;

use neopets_data::archive::ArchiveIndex;
use neopets_data::resource::{self, ChainEnd, Family};
use neopets_data::material;
use neopets_data::texture::{self, TextureChunk};
use neopets_data::{Disc, fingerprint, iso_path, png};
use std::collections::BTreeMap;

const USAGE: &str = "usage: neopets-data [--iso <path>] [--sha256 <disc file>]... \
                     [--resources] [--resource <n>]... [--stream <n>]... [--texture <n>]... [--materials] [--meshes] [--clips] [--ground] [--areas] [--scene <n>]... [--coverage] [--lights]";

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let mut args = std::env::args().skip(1);
    let mut explicit = None;
    let mut hash = Vec::new();
    let mut survey = false;
    let mut coverage = false;
    let mut materials = false;
    let mut meshes = false;
    let mut clips = false;
    let mut ground = false;
    let mut areas = false;
    let mut effects = false;
    let mut show = Vec::new();
    let mut textures = Vec::new();
    let mut scenes = Vec::new();
    let mut registries = Vec::new();
    let mut lights = false;
    let mut blocks = false;
    let mut aim = false;
    let mut monster_word: Option<usize> = None;
    let mut monster_row: Option<usize> = None;
    let mut boot_words: Option<(u32, usize)> = None;
    let mut panels = false;
    let mut object_headers = false;
    let mut groups: Option<u32> = None;
    let mut shadow: Option<u32> = None;
    let mut movie: Option<(usize, usize)> = None;
    let mut parts_of: Vec<u32> = Vec::new();
    let mut streams: Vec<u32> = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--iso" => explicit = Some(args.next().ok_or("--iso needs a path")?.into()),
            "--sha256" => hash.push(args.next().ok_or("--sha256 needs a disc file name")?),
            "--resources" => survey = true,
            "--coverage" => coverage = true,
            "--materials" => materials = true,
            "--meshes" => meshes = true,
            "--clips" => clips = true,
            "--ground" => ground = true,
            "--areas" => areas = true,
            "--effects" => effects = true,
            "--lights" => lights = true,
            "--blocks" => blocks = true,
            "--aim-targets" => aim = true,
            "--panels" => panels = true,
            "--object-headers" => object_headers = true,
            "--parts" => {
                let n = args.next().ok_or("--parts needs a pack")?;
                parts_of.push(n.parse().map_err(|_| format!("Bad pack {n}"))?);
            }
            "--movie" => {
                // `--movie INDEX [FRAMES]`: decode movie INDEX of the name table, check each
                // plane ends where the next begins, and write frames 0, 30, 90 and the last as
                // PNG files under private/movies.
                let n = args.next().ok_or("--movie needs a movie index")?;
                let f = args.next().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
                movie = Some((n.parse().map_err(|_| format!("Bad movie index {n}"))?, f));
            }
            "--shadow" => {
                let n = args.next().ok_or("--shadow needs a resource")?;
                shadow = Some(n.parse().map_err(|_| format!("Bad resource {n}"))?);
            }
            "--groups" => {
                let n = args.next().ok_or("--groups needs a pack")?;
                groups = Some(n.parse().map_err(|_| format!("Bad pack {n}"))?);
            }
            "--registry" => {
                let n = args.next().ok_or("--registry needs a resource number")?;
                registries.push(n.parse::<u32>().map_err(|_| format!("Bad resource number {n}"))?);
            }
            "--scene" => {
                let n = args.next().ok_or("--scene needs a resource number")?;
                scenes.push(n.parse::<u32>().map_err(|_| format!("Bad resource number {n}"))?);
            }
            "--texture" => {
                let n = args.next().ok_or("--texture needs a resource number")?;
                textures.push(n.parse::<u32>().map_err(|_| format!("Bad resource number {n}"))?);
            }
            "--boot-words" => {
                let a = args.next().ok_or("--boot-words needs an address and a count")?;
                let n = args.next().ok_or("--boot-words needs a count")?;
                let a = u32::from_str_radix(a.trim_start_matches("0x"), 16).map_err(|_| format!("Bad address {a}"))?;
                boot_words = Some((a, n.parse().map_err(|_| format!("Bad count {n}"))?));
            }
            "--monster-word" => {
                let n = args.next().ok_or("--monster-word needs a row offset")?;
                monster_word = Some(usize::from_str_radix(n.trim_start_matches("0x"), 16).map_err(|_| format!("Bad offset {n}"))?);
            }
            "--monster-row" => {
                let n = args.next().ok_or("--monster-row needs a row index")?;
                monster_row = Some(n.parse().map_err(|_| format!("Bad row {n}"))?);
            }
            "--stream" => {
                // `--stream N`: decode music stream resource N (a KPV stream, SPEC-0009) to
                // private/audio/stream-N.wav, for listening to what a world plays.
                let n = args.next().ok_or("--stream needs a resource number")?;
                streams.push(n.parse::<u32>().map_err(|_| format!("Bad resource number {n}"))?);
            }
            "--resource" => {
                let n = args.next().ok_or("--resource needs a number")?;
                show.push(n.parse::<u32>().map_err(|_| format!("Bad resource number {n}"))?);
            }
            _ => return Err(format!("Unknown argument {arg}; {USAGE}")),
        }
    }
    let path = iso_path(&root, explicit)?;
    let mut disc = Disc::open(&path)?;
    println!("{}", disc.verify_neopets()?);
    println!(
        "{} files indexed; ISO opened read-only.",
        disc.files().len()
    );
    for key in ["SYSTEM.CNF", "SCUS_973.67", "GAMEFILE.DAT"] {
        let entry = disc.files().get(key).ok_or("Missing required file")?;
        println!("{key}: {} bytes", entry.size);
    }
    for name in &hash {
        let digest = fingerprint::sha256_file(&mut disc, name)?;
        println!("SHA-256 {name}: {}", fingerprint::to_hex(&digest));
    }
    println!("Disc identity checks passed. This does not validate gameplay or all asset formats.");
    if let Some((a, n)) = boot_words {
        // Boot-program data words by virtual address, as u32, i32 and f32.
        let boot = neopets_data::archive::verified_boot_program(&mut disc)?;
        for (k, w) in neopets_data::archive::boot_u32_table(&boot, a, n)?.into_iter().enumerate() {
            println!("{:#08x}: {w:#010x} i32 {} f32 {}", a + 4 * k as u32, w as i32, f32::from_bits(w));
        }
    }
    if let Some((m, limit)) = movie {
        let boot = neopets_data::archive::verified_boot_program(&mut disc)?;
        let tables = neopets_data::bink::Tables::read(&boot)?;
        let names = neopets_data::movie::names(&boot)?;
        let name = names.get(m).ok_or("No such movie index")?;
        let file = disc.read_large(&neopets_data::movie::disc_path(name), neopets_data::movie::FILE_LIMIT)?;
        let mut mv = neopets_data::bink::Movie::open(&file)?;
        let n = mv.frames().min(limit);
        let out = root.join("private").join("movies");
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        let (mut exact, mut samples) = (0usize, 0usize);
        // The 48 kHz mixer stage's output length, against the play time.
        let mut mixer = mv.audio_format().map(|(r, c)| neopets_data::bink::Mixer::new(r, c));
        let mut mixed = 0usize;
        let t0 = std::time::Instant::now();
        for i in 0..n {
            let f = mv.decode(&file, i, &tables).map_err(|e| format!("frame {i}: {e}"))?;
            let len = (mv.offsets[i + 1] - mv.offsets[i]) as usize;
            if f.plane_ends[0] == f.u_start && f.plane_ends[2] == len {
                exact += 1;
            } else if i < 5 || exact + 5 > i {
                println!("frame {i}: Y ends {} (U at {}), V ends {} of {len}", f.plane_ends[0], f.u_start, f.plane_ends[2]);
            }
            samples += f.samples.len();
            if let Some(m) = mixer.as_mut() {
                mixed += m.convert(&f.samples).len();
            }
            if [0, 30, 90, n - 1].contains(&i) {
                let png = neopets_data::png::encode_rgba(mv.header.width, mv.header.height, &mv.picture.rgba())?;
                std::fs::write(out.join(format!("movie{m}-{i}.png")), png).map_err(|e| e.to_string())?;
            }
        }
        println!("movie {m} ({name}): {n} frames decoded in {:.1} s, {exact} with every plane ending exactly; {samples} audio samples in {} packets ({} ending exactly); format {:?}", t0.elapsed().as_secs_f64(), mv.audio_packets.0, mv.audio_packets.1, mv.audio_format());
        if let Some((rate, channels)) = mv.audio_format() {
            let c = channels.max(1) as f64;
            println!("  audio {:.3} s at {rate} Hz; mixed {:.3} s at {} Hz; {n} frames play {:.3} s", samples as f64 / c / rate as f64, mixed as f64 / c / neopets_data::bink::MIX_RATE as f64, neopets_data::bink::MIX_RATE, n as f64 / mv.header.fps());
        }
    }
    if !(monster_word.is_some() || monster_row.is_some() || groups.is_some() || shadow.is_some() || !parts_of.is_empty() || object_headers || panels || blocks || aim || lights || effects || survey || coverage || materials || meshes || clips || ground || areas || !show.is_empty() || !streams.is_empty() || !textures.is_empty() || !scenes.is_empty() || !registries.is_empty()) {
        return Ok(());
    }
    let index = ArchiveIndex::from_disc(&mut disc)?;
    println!(
        "Boot program fingerprint matches SPEC-0001; archive index: {} resources, invariants hold.",
        index.len()
    );
    for &n in &show {
        describe(&mut disc, &index, n)?;
    }
    for &n in &streams {
        let pcm = neopets_data::audio::kpv(&index.read(&mut disc, n)?)?;
        let out = root.join("private").join("audio");
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        let path = out.join(format!("stream-{n}.wav"));
        std::fs::write(&path, wav(&pcm)).map_err(|e| e.to_string())?;
        println!("Stream {n}: {:.1} s, {} channels at {} Hz: {}", pcm.seconds(), pcm.channels, pcm.rate, path.display());
    }
    for &n in &textures {
        export_textures(&root, &mut disc, &index, n)?;
    }
    if materials {
        material_census(&mut disc, &index)?;
    }
    if effects {
        effect_census(&mut disc, &index)?;
    }
    if lights {
        light_census(&mut disc, &index)?;
    }
    for &n in &registries {
        // SPEC-0060 / SPEC-0004: the trees of a resource with their kind, depth and the u16 at
        // chunk +0x0E (the registry id of a type-8 child).
        let bytes = index.read(&mut disc, n)?;
        let chain = resource::walk_chunks(&bytes, None)?;
        let (trees, _) = neopets_data::model::find_trees(&bytes, &chain.chunks);
        let list: Vec<String> = trees.iter().filter(|t| t.depth > 0).map(|t| format!("{}:{}", t.kind, t.role_id)).collect();
        println!("Resource {n}: {} trees; children (kind:id) {}", trees.len(), list.join(" "));
        let patches = neopets_data::foliage::patches(&bytes, &chain.chunks);
        if let Some(p) = patches.first() {
            let rows: Vec<String> = p.rows.iter().map(|r| format!("({}, {:.4})", r.plants.len(), r.offset)).collect();
            println!(
                "  foliage: {} patches, {} plants; patch 0 box {:?} key {} height {:.4} rows {} plant 1 of row 0 at {:?}",
                patches.len(),
                patches.iter().flat_map(|p| &p.rows).map(|r| r.plants.len()).sum::<usize>(),
                p.area,
                p.key,
                p.height,
                rows.join(" "),
                p.rows.first().and_then(|r| r.plants.get(1)).map(|q| q.offset)
            );
        }
    }
    for &n in &scenes {
        inspect_mesh::scene(&mut disc, &index, n)?;
    }
    if meshes {
        inspect_mesh::run(&mut disc, &index)?;
    }
    if clips {
        inspect_anim::run(&mut disc, &index)?;
    }
    if areas {
        inspect_mesh::areas(&mut disc, &index)?;
    }
    if ground {
        inspect_mesh::ground(&mut disc, &index)?;
    }
    if blocks {
        block_census(&mut disc, &index)?;
    }
    if aim {
        aim_census(&mut disc, &index)?;
    }
    if let Some(o) = monster_word {
        // The 32-bit word at row offset `o` of every monster row (resource 530), as u16, u32
        // and f32, with the count of each distinct value.
        let t = neopets_data::monster::MonsterTable::parse(&index.read(&mut disc, 530)?, &index.read(&mut disc, 531)?)?;
        let mut seen: std::collections::BTreeMap<u32, usize> = Default::default();
        for i in 0..t.row_count() {
            if let Some(b) = t.row_bytes(i).and_then(|b| b.get(o..o + 4)) {
                *seen.entry(u32::from_le_bytes([b[0], b[1], b[2], b[3]])).or_default() += 1;
            }
        }
        for (w, n) in seen {
            println!("{w:#010x} u16 {} u32 {} f32 {}: {n} rows", w & 0xFFFF, w, f32::from_bits(w));
        }
    }
    if let Some(i) = monster_row {
        // The class-17 values of one monster row (resource 530), as parsed.
        let t = neopets_data::monster::MonsterTable::parse(&index.read(&mut disc, 530)?, &index.read(&mut disc, 531)?)?;
        println!("{:#?}", t.tuning_at(i).ok_or(format!("No row {i}"))?);
    }
    if panels {
        panel_census(&mut disc, &index)?;
    }
    if object_headers {
        object_header_census(&mut disc, &index)?;
    }
    for &n in &parts_of {
        // A world pack's scene parts (every story layer, no placed objects): vertex count and
        // bounds.
        let bytes = index.read(&mut disc, n)?;
        let chain = resource::walk_chunks(&bytes, None)?;
        let m = neopets_data::model::build_world_parts(&bytes, &chain.chunks, u32::MAX, false)?;
        for (i, p) in m.parts.iter().enumerate() {
            let (lo, hi) = p.positions.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|k| lo[k].min(q[k])), std::array::from_fn(|k| hi[k].max(q[k]))));
            let flat = p.normals.iter().filter(|q| q[0] * q[0] + q[1] * q[1] + q[2] * q[2] < 0.01).count();
            let down = p.normals.iter().filter(|q| q[1] < -0.5).count();
            let (ulo, uhi) = p.uvs.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(a, b), q| ([a[0].min(q[0]), a[1].min(q[1])], [b[0].max(q[0]), b[1].max(q[1])]));
            let wrap = p.texture.and_then(|t| m.textures.get(t)).map(|t| {
                let a = t.image.rgba.chunks_exact(4).map(|q| q[3]);
                (t.repeat_u, t.repeat_v, t.image.width, t.image.height, a.clone().min().unwrap_or(0), a.max().unwrap_or(0))
            });
            let va = p.colors.iter().map(|c| c[3]).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
            println!("pack {n} part {i} verts {} zone {:?} tex {:?} box {:?}..{:?} normals zero {flat} down {down} of {} uv {:?}..{:?} wrap {wrap:?} vertex alpha {va:?}", p.positions.len(), p.zone, p.texture, lo.map(|v| v.round()), hi.map(|v| v.round()), p.normals.len(), ulo.map(|v| (v * 100.0).round() / 100.0), uhi.map(|v| (v * 100.0).round() / 100.0));
        }
    }
    if let Some(n) = shadow {
        // A resource's type-33 shadow hulls (SPEC-0004 Optional per-model block).
        let bytes = index.read(&mut disc, n)?;
        let chain = resource::walk_chunks(&bytes, None)?;
        match neopets_data::shadow::find(&bytes, &chain.chunks) {
            Some(units) => {
                println!("resource {n}: {} shadow units", units.len());
                for (k, u) in units.iter().enumerate().take(3) {
                    println!("unit {k}: centre {:?} radius {} bank {} edges {} triangles {} points {}; points {:?}; first triangles {:?}; first edges {:?}", u.centre, u.radius, u.bank, u.edges.len(), u.triangles.len(), u.points.len(), u.points, &u.triangles[..u.triangles.len().min(2)], &u.edges[..u.edges.len().min(2)]);
                }
            }
            None => println!("resource {n}: no shadow block"),
        }
    }
    if let Some(pack) = groups {
        // A pack's type-40 script groups and its top-level type-11 locators (SPEC-0030 row 64).
        let bytes = index.read(&mut disc, pack)?;
        let chain = resource::walk_chunks(&bytes, resource::chunk_limit(pack, resource::classify(&bytes)))?;
        for (i, g) in neopets_data::trigger::script_groups(&bytes, &chain.chunks).iter().enumerate() {
            println!("group {i}: kind {} key {} loc {:?} trig {:?} obj {:?} cam {:?} brk {:?} fx {:?} drop {:?}", g.kind, g.key, g.locators, g.triggers, g.objects, g.cameras, g.breakables, g.effects, g.drops);
        }
        if let Some(c) = chain.chunks.iter().find(|c| c.kind == neopets_data::ground::OBJECT_HEADER) {
            let h = neopets_data::trigger::object_header(&bytes[c.payload.clone()]);
            for (i, l) in h.locators.iter().enumerate() {
                println!("locator {i}: {:?} {:?}", l.0, l.1);
            }
        }
    }
    if survey || coverage {
        let report = survey_all(&mut disc, &index)?;
        if survey {
            report.print();
        }
        if coverage {
            write_coverage(&root, &report)?;
        }
    }
    Ok(())
}

/// SPEC-0034 Layout section 2: where the resource-9 effect table is, and the blend of the shader
/// list's groups (the records are read by the sim's parser; the app's `--effects` checks them).
/// SPEC-0028 section 2: the type-30 light sets of every chunk file, with the spec's counts and
/// resource 685's records 0 and 1; and the type-35 binary grids (SPEC-0006).
fn light_census(disc: &mut Disc, index: &ArchiveIndex) -> Result<(), String> {
    use neopets_data::light;
    let (mut packs, mut records, mut gated, mut counts, mut exact) = (0u32, 0usize, 0usize, [0usize; 3], 0u32);
    let (mut grids, mut blocks, mut square, mut unreadable) = (0u32, 0usize, 0usize, 0u32);
    for n in 0..index.len() as u32 {
        let bytes = index.read(disc, n)?;
        let family = resource::classify(&bytes);
        if !matches!(family, Family::ChunkFile(_)) {
            continue;
        }
        let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
        if let Some(g) = neopets_data::zone::zone_grid(&bytes, &chain.chunks) {
            grids += 1;
            blocks += g.len();
            square += usize::from(g.first().is_some_and(|b| b.width == b.height && b.key == -1));
        } else if chain.chunks.iter().any(|c| c.kind == neopets_data::zone::ZONE_CHUNK) {
            unreadable += 1;
        }
        let Some(c) = chain.chunks.iter().find(|c| c.kind == light::LIGHT_CHUNK) else { continue };
        let sets = light::light_sets(&bytes, &chain.chunks);
        // The chain ends exactly at the payload end when every record is read.
        let p = &bytes[c.payload.clone()];
        let n_words = u32::from_le_bytes(p[0..4].try_into().unwrap()) as usize;
        let mut at = (u32::from_le_bytes(p[4..8].try_into().unwrap()) as usize + 4 * n_words).next_multiple_of(16);
        for s in &sets {
            at = (at + 0x20 + 0x50 * (s.a.len() + s.b.len() + s.c.len())).next_multiple_of(16);
        }
        if sets.len() == n_words && at == p.len() {
            exact += 1;
        }
        packs += 1;
        records += sets.len();
        gated += sets.iter().filter(|s| s.gate != 0).count();
        for s in &sets {
            counts[0] += s.a.len();
            counts[1] += s.b.len();
            counts[2] += s.c.len();
        }
        if n == 685 {
            let zones: Vec<String> = sets.iter().map(|s| format!("{}{}", s.a.iter().chain(&s.b).chain(&s.c).next().map_or(-1, |e| e.zone as i32), if s.gate != 0 { "g" } else { "" })).collect();
            println!("  685: {} records, first-entry zones {}", sets.len(), zones.join(" "));
            if let Some(b) = neopets_data::zone::zone_grid(&bytes, &chain.chunks).and_then(|g| g.into_iter().next()) {
                let rows: Vec<String> = b.cells.chunks(b.width.max(1) as usize).map(|r| r.iter().map(|c| c.to_string()).collect::<String>()).collect();
                println!("  685 block 0 ({} x {}): {}", b.width, b.height, rows.join(" "));
            }
            for (i, s) in sets.iter().take(2).enumerate() {
                println!("    record {i}: gate {} counts ({}, {}, {})", s.gate, s.a.len(), s.b.len(), s.c.len());
                for e in s.a.iter().chain(&s.c) {
                    println!(
                        "      type {} flag {} strength {} position {:?} direction {:?} colour {:?} radius {} zone {}",
                        e.kind, e.flag, e.strength, e.position, e.direction, e.colour, e.radius, e.zone
                    );
                }
            }
        }
    }
    println!(
        "Light sets: {packs} packs ({exact} end exactly), {records} records ({gated} gated), entries A {} B {} C {} (total {})",
        counts[0],
        counts[1],
        counts[2],
        counts.iter().sum::<usize>()
    );
    println!("Binary grids (type 35): {grids} chunks ({unreadable} unreadable), {blocks} blocks, {square} with a square block 0 keyed -1");
    Ok(())
}

fn effect_census(disc: &mut Disc, index: &ArchiveIndex) -> Result<(), String> {
    use neopets_data::effect;
    let bytes = index.read(disc, effect::RESOURCE)?;
    let chain = resource::walk_chunks(&bytes, None)?;
    let range = effect::table_in_chain(&bytes, &chain.chunks).ok_or("Resource 9 has no type-34 chunk")?;
    let chunk = chain.chunks.iter().find(|c| c.kind == effect::CHUNK_TYPE).map_or(0, |c| c.offset);
    println!("Effect table: type-34 chunk at {chunk:#x}, payload {} bytes", range.len());
    let materials = neopets_data::material::lists_in_chain(&bytes, &chain.chunks)?;
    if let Some(list) = materials.iter().find_map(|l| l.list.as_ref()) {
        let additive = list.groups.iter().filter(|g| g.additive()).count();
        println!("  shader list: {} groups, {additive} additive", list.groups.len());
    }
    Ok(())
}

fn describe(disc: &mut Disc, index: &ArchiveIndex, n: u32) -> Result<(), String> {
    let e = index.get(n)?;
    let bytes = index.read(disc, n)?;
    let family = resource::classify(&bytes);
    println!(
        "Resource {n}: sectors {}+{} ({} bytes), {}",
        e.start_sector,
        e.sector_count,
        e.readable_len(),
        family.name()
    );
    if let Family::ChunkFile(_) = family {
        let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
        for c in &chain.chunks {
            println!(
                "  chunk at {:#08x}: type {:>4}  extra {:>3}  size {:#x}",
                c.offset, c.kind, c.extra, c.size
            );
        }
        println!("  end: {:?}", chain.end);
    }
    Ok(())
}

#[derive(Default)]
struct Survey {
    families: BTreeMap<Family, u32>,
    ends: BTreeMap<String, u32>,
    chunk_types: BTreeMap<u16, u32>,
    malformed: Vec<(u32, String)>,
    /// Top-level texture chunks whose every texture decodes, and their total.
    texture_chunks: (u32, u32),
    /// Texture packs (front-end pictures) that decode.
    texture_packs_decoded: u32,
}

impl Survey {
    fn print(&self) {
        println!("Families (classified by bytes, SPEC-0002):");
        for (family, count) in &self.families {
            println!("  {:<16} {count}", family.name());
        }
        println!("Chunk-chain ends:");
        for (end, count) in &self.ends {
            println!("  {end:<16} {count}");
        }
        println!(
            "Top-level texture chunks fully decodable: {} of {}",
            self.texture_chunks.0, self.texture_chunks.1
        );
        println!("Top-level chunk types:");
        for (kind, count) in &self.chunk_types {
            println!("  type {kind:>4}: {count}");
        }
        for (n, why) in &self.malformed {
            println!("  malformed resource {n}: {why}");
        }
    }
}

/// Read every resource once (about 1.9 GB) to classify it and walk its chunk chain.
fn survey_all(disc: &mut Disc, index: &ArchiveIndex) -> Result<Survey, String> {
    let mut s = Survey::default();
    for n in 0..index.len() as u32 {
        let bytes = index.read(disc, n)?;
        let family = resource::classify(&bytes);
        *s.families.entry(family).or_default() += 1;
        if let Family::ChunkFile(_) = family {
            let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
            let mut all_decode = true;
            for c in &chain.chunks {
                *s.chunk_types.entry(c.kind).or_default() += 1;
                if c.kind == texture::CHUNK_TYPE {
                    s.texture_chunks.1 += 1;
                    if texture_chunk_decodes(&bytes[c.payload.clone()]) {
                        s.texture_chunks.0 += 1;
                    } else {
                        all_decode = false;
                    }
                }
            }
            if family == Family::ChunkFile(4) && all_decode {
                s.texture_packs_decoded += 1;
            }
            let end = match &chain.end {
                ChainEnd::Terminator => "terminator",
                ChainEnd::BufferEnd => "buffer-end",
                ChainEnd::Limit => "limit",
                ChainEnd::Malformed(why) => {
                    s.malformed.push((n, why.clone()));
                    "malformed"
                }
            };
            *s.ends.entry(end.into()).or_default() += 1;
        }
    }
    Ok(s)
}

/// Every texture in the chunk decodes with some palette of the right size.
fn texture_chunk_decodes(payload: &[u8]) -> bool {
    let Ok(chunk) = TextureChunk::parse(payload) else {
        return false;
    };
    let mem = chunk.gs_memory();
    chunk.textures().collect::<Vec<_>>().into_iter().all(|t| {
        chunk
            .first_palette_for(t)
            .is_some_and(|p| chunk.decode(&mem, t, p).is_ok())
    })
}

/// docs/PROGRESS.md asset coverage: one line per type, "name decoded total". Texture chunks and
/// texture packs count as decoded once every texture in them decodes (SPEC-0003); other
/// families stay at 0 until their decoders land.
fn write_coverage(root: &std::path::Path, s: &Survey) -> Result<(), String> {
    let mut lines = vec![("texture-chunk".to_string(), s.texture_chunks.0, s.texture_chunks.1)];
    for (family, total) in &s.families {
        if *family == Family::Empty {
            continue;
        }
        let decoded = if *family == Family::ChunkFile(4) { s.texture_packs_decoded } else { 0 };
        lines.push((family.name(), decoded, *total));
    }
    let mut text = String::new();
    println!("Asset coverage (decoded / total):");
    for (name, decoded, total) in lines {
        println!("  {name:<16} {decoded} / {total}");
        text.push_str(&format!("{name} {decoded} {total}\n"));
    }
    let path = root.join("private/asset-coverage.txt");
    std::fs::create_dir_all(root.join("private")).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("Write {}: {e}", path.display()))?;
    println!("Wrote {}", path.display());
    Ok(())
}

/// Decode a resource's textures to PNGs under private/textures/. Textures under a shader list
/// are exported once per material that uses them, with the material's palette
/// (r<n>_l<list>_g<group>.png). Chunks with no shader list (front-end pictures) use every palette
/// of the right size, since nothing on the disc pairs them (r<n>_c<chunk>_t<entry>[_p<pal>].png).
fn export_textures(
    root: &std::path::Path,
    disc: &mut Disc,
    index: &ArchiveIndex,
    n: u32,
) -> Result<(), String> {
    let bytes = index.read(disc, n)?;
    let family = resource::classify(&bytes);
    let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
    let lists = material::lists_in_chain(&bytes, &chain.chunks)?;
    let dir = root.join("private/textures");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let write = |name: String, image: &texture::Image| -> Result<(), String> {
        let file = png::encode_rgba(image.width, image.height, &image.rgba)?;
        std::fs::write(dir.join(&name), file).map_err(|e| e.to_string())
    };
    for (li, l) in lists.iter().enumerate() {
        let memories: Vec<_> = l.chunks.iter().map(TextureChunk::gs_memory).collect();
        let Some(list) = &l.list else {
            for (ci, chunk) in l.chunks.iter().enumerate() {
                for t in chunk.textures().collect::<Vec<_>>() {
                    let palettes = chunk.palettes_for(t);
                    for &pal in &palettes {
                        let image = chunk.decode(&memories[ci], t, pal)?;
                        let suffix = if palettes.len() > 1 { format!("_p{pal}") } else { String::new() };
                        let name = format!("r{n}_c{ci}_t{t}{suffix}.png");
                        println!("  {}x{} texture {t}, palette {pal} -> {name}", image.width, image.height);
                        write(name, &image)?;
                    }
                }
            }
            continue;
        };
        println!(
            "Resource {n} list {li}: {} groups, {} texture chunks",
            list.groups.len(),
            l.chunks.len()
        );
        let mut seen = std::collections::HashSet::new();
        for (g, group) in list.groups.iter().enumerate() {
            let Some(r) = material::resolve(group, &l.chunks) else {
                continue;
            };
            if !seen.insert(r) {
                continue;
            }
            let image = l.chunks[r.chunk].decode(&memories[r.chunk], r.texture, r.palette)?;
            let name = format!("r{n}_l{li}_g{g}.png");
            println!(
                "  group {g}: {}x{} (chunk {}, texture {}, palette {}) -> {name}",
                image.width, image.height, r.chunk, r.texture, r.palette
            );
            write(name, &image)?;
        }
    }
    Ok(())
}

/// Resolve every top-level material on the disc and decode each distinct texture once, to check
/// SPEC-0003's resolution rule and the decoder across every texture chunk.
fn material_census(disc: &mut Disc, index: &ArchiveIndex) -> Result<(), String> {
    let (mut lists, mut by_mode, mut resolved, mut decoded) = (0, [0u32; 3], 0u32, 0u32);
    let mut unresolved = Vec::new();
    let mut loose_textures = 0u32;
    for n in 0..index.len() as u32 {
        let bytes = index.read(disc, n)?;
        let family = resource::classify(&bytes);
        if !matches!(family, Family::ChunkFile(_)) {
            continue;
        }
        let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
        for l in material::lists_in_chain(&bytes, &chain.chunks).map_err(|e| format!("Resource {n}: {e}"))? {
            let memories: Vec<_> = l.chunks.iter().map(TextureChunk::gs_memory).collect();
            let Some(list) = &l.list else {
                for (ci, chunk) in l.chunks.iter().enumerate() {
                    for t in chunk.textures().collect::<Vec<_>>() {
                        if let Some(p) = chunk.first_palette_for(t) {
                            chunk.decode(&memories[ci], t, p).map_err(|e| format!("Resource {n}: {e}"))?;
                            loose_textures += 1;
                        }
                    }
                }
                continue;
            };
            lists += 1;
            let mut seen = std::collections::HashSet::new();
            for (g, group) in list.groups.iter().enumerate() {
                by_mode[(group.mode as usize).min(2)] += 1;
                if group.mode == 0 {
                    continue;
                }
                match material::resolve(group, &l.chunks) {
                    Some(r) => {
                        resolved += 1;
                        if seen.insert(r) {
                            l.chunks[r.chunk]
                                .decode(&memories[r.chunk], r.texture, r.palette)
                                .map_err(|e| format!("Resource {n} group {g}: {e}"))?;
                            decoded += 1;
                        }
                    }
                    None => unresolved.push((n, g, group.tex0.is_some())),
                }
            }
        }
    }
    println!("Top-level shader lists: {lists}");
    println!(
        "Groups by mode: none {}, one context {}, two contexts {}",
        by_mode[0], by_mode[1], by_mode[2]
    );
    println!("Textured groups resolved in their chunk: {resolved}; distinct textures decoded: {decoded}");
    println!("Textures in chunks without a shader list decoded: {loose_textures}");
    println!("Textured groups not resolved: {}", unresolved.len());
    for (n, g, well_formed) in unresolved.iter().take(20) {
        let why = if *well_formed { "no matching entry" } else { "malformed state block" };
        println!("  resource {n} group {g}: {why}");
    }
    Ok(())
}

/// SPEC-0006 Type 10: the ladders and climb panels of every chunk file, with the check that
/// each record's origin lies inside its group's radius.
/// SPEC-0028 section 7 (object +0x1D8): the placed objects' inline type-11 headers, their
/// volumes and locators; NEOPETS_HEADERS_PACK lists one pack's in full.
fn object_header_census(disc: &mut Disc, index: &ArchiveIndex) -> Result<(), String> {
    let only: Option<u32> = std::env::var("NEOPETS_HEADERS_PACK").ok().and_then(|v| v.parse().ok());
    let (mut objects, mut volumes, mut locators) = (0usize, 0usize, 0usize);
    for n in 0..index.len() as u32 {
        if only.is_some_and(|o| o != n) {
            continue;
        }
        let bytes = index.read(disc, n)?;
        let family = resource::classify(&bytes);
        if !matches!(family, Family::ChunkFile(_)) {
            continue;
        }
        let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
        if only.is_some() {
            let e: Vec<_> = (0..4).map_while(|i| neopets_data::ground::entry_record(&bytes, &chain.chunks, i)).map(|e| e.0).collect();
            println!("world entries 0 to 3: {e:?}");
            for v in neopets_data::trigger::volumes(&bytes, &chain.chunks).1.iter().filter(|v| v.index < 8) {
                println!("world volume kind {} index {} flags {:#x} {:?}", v.kind, v.index, v.flags, v.shape);
            }
        }
        for (i, o) in neopets_data::world::objects(&bytes, &chain.chunks).iter().enumerate() {
            let Some(r) = o.as_ref().and_then(|o| o.header.clone()) else { continue };
            let h = neopets_data::trigger::object_header(&bytes[r]);
            objects += 1;
            volumes += h.volumes.len();
            locators += h.locators.len();
            if only.is_some() {
                let o = o.as_ref().unwrap();
                println!("object {i}: rest t {:?}, capacity {}, {} volumes, {} locators, {} keys", &o.rest[12..15], h.capacity, h.volumes.len(), h.locators.len(), o.keys);
                for v in &h.volumes {
                    println!("  volume kind {} index {} flags {:#x} {:?}", v.kind, v.index, v.flags, v.shape);
                }
                for (k, l) in h.locators.iter().enumerate() {
                    println!("  locator {k} at {:?}", l.0);
                }
            }
        }
    }
    println!("object headers: {objects} objects, {volumes} volumes, {locators} locators");
    Ok(())
}

fn panel_census(disc: &mut Disc, index: &ArchiveIndex) -> Result<(), String> {
    let (mut packs, mut ladders, mut panels, mut outside, mut links) = (0u32, 0usize, 0usize, 0usize, 0usize);
    for n in 0..index.len() as u32 {
        let bytes = index.read(disc, n)?;
        let family = resource::classify(&bytes);
        if !matches!(family, Family::ChunkFile(_)) {
            continue;
        }
        let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
        let recs = neopets_data::trigger::panels(&bytes, &chain.chunks);
        if recs.is_empty() {
            continue;
        }
        packs += 1;
        let here = recs.iter().filter(|r| r.kind == -3).count();
        if here > 0 {
            print!("{n}:{here} ");
        }
        ladders += here;
        links += recs.iter().map(|r| r.links.iter().flatten().count()).sum::<usize>();
        panels += recs.iter().filter(|r| r.kind == -2).count();
        let groups = neopets_data::trigger::panel_groups(&bytes, &chain.chunks);
        let mut k = 0;
        for (c, r2, count) in groups {
            for rec in recs.iter().skip(k).take(count) {
                let d2: f32 = (0..3).map(|i| (rec.origin[i] - c[i]).powi(2)).sum();
                if d2 > r2 * 1.0001 + 1e-3 {
                    outside += 1;
                }
            }
            k += count;
        }
        if std::env::var("NEOPETS_PANELS_PACK").ok().and_then(|v| v.parse::<u32>().ok()) == Some(n) {
            for (i, r) in recs.iter().enumerate() {
                println!("  {i}: kind {} origin {:?} n {:?} u {:?} v {:?} lu {} lv {} links {:?}", r.kind, r.origin, r.normal, r.u, r.v, r.lu, r.lv, r.links);
            }
        }
        let walls = recs.iter().filter(|r| r.kind == -2 && r.normal[1].abs() < 0.5).count();
        if walls > 0 && std::env::var_os("NEOPETS_PANELS_WALLS").is_some() {
            print!("[{n}: {walls} walls] ");
        }
    }
    println!("type 10: {ladders} ladders and {panels} climb panels in {packs} packs; {outside} records outside their group radius; {links} neighbour links resolved");
    Ok(())
}

/// SPEC-0048 Source: the movable blocks of every chunk file (the spec counts 90 in 17 packs).
/// SPEC-0028 section 6, n2 entries: the rope-gun aim targets of every chunk file.
fn aim_census(disc: &mut Disc, index: &ArchiveIndex) -> Result<(), String> {
    let (mut packs, mut total) = (0u32, 0usize);
    for n in 0..index.len() as u32 {
        let bytes = index.read(disc, n)?;
        let family = resource::classify(&bytes);
        if !matches!(family, Family::ChunkFile(_)) {
            continue;
        }
        let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
        let t = neopets_data::ground::aim_targets(&bytes, &chain.chunks);
        if t.is_empty() {
            continue;
        }
        packs += 1;
        total += t.len();
        let pts: Vec<String> = t.iter().map(|a| format!("({:.1}, {:.1}, {:.1}) m{} {}", a.point[0], a.point[1], a.point[2], a.model, a.mesh)).collect();
        println!("pack {n}: {} aim targets: {}", t.len(), pts.join("; "));
    }
    println!("aim targets: {total} in {packs} packs");
    Ok(())
}

fn block_census(disc: &mut Disc, index: &ArchiveIndex) -> Result<(), String> {
    let (mut packs, mut total, mut meshes) = (0u32, 0usize, 0usize);
    for n in 0..index.len() as u32 {
        let bytes = index.read(disc, n)?;
        let family = resource::classify(&bytes);
        if !matches!(family, Family::ChunkFile(_)) {
            continue;
        }
        let chain = resource::walk_chunks(&bytes, resource::chunk_limit(n, family))?;
        let b = neopets_data::trigger::movable_blocks(&bytes, &chain.chunks);
        if b.is_empty() {
            continue;
        }
        packs += 1;
        total += b.len();
        meshes += b.iter().filter(|b| b.mesh.is_some()).count();
        let mut flags: Vec<u16> = b.iter().map(|b| b.flags).collect();
        flags.sort_unstable();
        flags.dedup();
        print!("flags {flags:x?} ");
        let first = &b[0];
        if std::env::var("NEOPETS_BLOCKS_PACK").ok().and_then(|v| v.parse::<u32>().ok()) == Some(n) {
            for (k, b) in b.iter().enumerate() {
                println!("  block {k}: size {} height {} corner {:?} extents {:?}", b.size, b.height, b.corner, b.extents);
            }
        }
        println!("pack {n}: {} blocks; block 0 size {} height {} model {} corner {:?} axes {:?} extents {:?} mesh {}", b.len(), first.size, first.height, first.model, first.corner, first.axes, first.extents, first.mesh.is_some());
    }
    println!("movable blocks: {total} in {packs} packs, {meshes} with an inline mesh");
    Ok(())
}

/// 16-bit PCM as a WAV file.
fn wav(p: &neopets_data::audio::Pcm) -> Vec<u8> {
    let (c, r) = (p.channels.max(1), p.rate);
    let data = (p.samples.len() * 2) as u32;
    let mut w = Vec::with_capacity(44 + data as usize);
    w.extend(b"RIFF");
    w.extend((36 + data).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(c.to_le_bytes());
    w.extend(r.to_le_bytes());
    w.extend((r * c as u32 * 2).to_le_bytes());
    w.extend((c * 2).to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(data.to_le_bytes());
    for v in &p.samples {
        w.extend(v.to_le_bytes());
    }
    w
}
