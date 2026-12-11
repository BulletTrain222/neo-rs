//! The user's own names and tags for the disc's things (docs/EDITOR-ROADMAP.md part 71; this build's own file, not the
//! game's). The disc names few of its models, scenery pieces and characters, so a person or an AI names them here to
//! find them again (`--level-catalog KIND --find WORDS`, the editor's Project panel). The file is kept beside the
//! levels as names.txt, as the sound names of part 41 are: its first line `HEADER`, then one line a thing,
//! `KIND NUMBERS... "NAME" [tags TAG, TAG...]`, for example `model 909 3 "stone well" tags well, stone, village`.
//! Lines starting with `#` are the user's notes. A line that can't be read is reported with its number and kept as it
//! is (after the names) when the file is written again, so nothing of the user's is lost.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The names file's first line (its form changes, its number does).
pub const HEADER: &str = "neo-rs names 1";

/// A kind of thing a name can be given to: its word (the catalogue's), how many numbers say which one it is, and what
/// those numbers are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub word: &'static str,
    pub numbers: usize,
    pub what: &'static str,
}

/// Every kind the catalogue lists by number without a good name of its own: a world's models (its placed objects),
/// its scenery pieces (as `--level-scenery` and the kits give them), the characters (many only "Unnamed, type T"),
/// the effects, chests, breakables, dig sites, plants and ground textures, the worlds with no map name, the music and
/// the movies. Items have the game's own names and books their titles; sounds have their own file (sounds.txt).
pub const KINDS: [Kind; 12] = [
    Kind { word: "model", numbers: 2, what: "WORLD OBJECT" },
    Kind { word: "scenery", numbers: 4, what: "WORLD TREE LEAF PIECE" },
    Kind { word: "character", numbers: 2, what: "REGION RECORD" },
    Kind { word: "effect", numbers: 1, what: "EFFECT" },
    Kind { word: "chest", numbers: 2, what: "WORLD GROUP" },
    Kind { word: "breakable", numbers: 2, what: "WORLD N" },
    Kind { word: "dig", numbers: 2, what: "WORLD GROUP" },
    Kind { word: "foliage", numbers: 2, what: "WORLD KEY" },
    Kind { word: "texture", numbers: 2, what: "WORLD GROUP" },
    Kind { word: "world", numbers: 1, what: "WORLD" },
    Kind { word: "music", numbers: 1, what: "KEY" },
    Kind { word: "movie", numbers: 1, what: "N" },
];

/// The kinds' words, as a message lists them.
pub fn kind_words() -> String {
    KINDS.iter().map(|k| k.word).collect::<Vec<_>>().join(", ")
}

/// A kind by its word, in any case, a plural's `s` left off ("Models" is model).
pub fn kind(word: &str) -> Option<&'static Kind> {
    let w = word.trim().to_lowercase();
    KINDS.iter().find(|k| k.word == w || (w.len() > 1 && w.ends_with('s') && k.word == &w[..w.len() - 1]))
}

/// Which thing a name is for: its kind's word and its numbers.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    pub kind: &'static str,
    pub numbers: Vec<u32>,
}

impl Key {
    /// A key of a kind (any case) with as many numbers as the kind takes.
    pub fn new(kind_word: &str, numbers: &[u32]) -> Result<Key, String> {
        let k = kind(kind_word).ok_or_else(|| format!("\"{kind_word}\" isn't a kind of thing names are kept for ({})", kind_words()))?;
        if numbers.len() != k.numbers {
            return Err(format!("{} takes {} number{} ({}), not {}", k.word, k.numbers, if k.numbers == 1 { "" } else { "s" }, k.what, numbers.len()));
        }
        Ok(Key { kind: k.word, numbers: numbers.to_vec() })
    }

    /// The key from the words of a command (`model 909 3 ...`): the key and how many words it took.
    pub fn read(words: &[&str]) -> Result<(Key, usize), String> {
        let first = words.first().ok_or_else(|| format!("a kind ({}) and its numbers", kind_words()))?;
        let k = kind(first).ok_or_else(|| format!("\"{first}\" isn't a kind of thing names are kept for ({})", kind_words()))?;
        let mut numbers = Vec::with_capacity(k.numbers);
        for i in 0..k.numbers {
            let w = words.get(1 + i).ok_or_else(|| format!("{} takes {} number{} ({})", k.word, k.numbers, if k.numbers == 1 { "" } else { "s" }, k.what))?;
            numbers.push(w.parse::<u32>().map_err(|_| format!("{} takes {} number{} ({}): \"{w}\" isn't one", k.word, k.numbers, if k.numbers == 1 { "" } else { "s" }, k.what))?);
        }
        Ok((Key { kind: k.word, numbers }, 1 + k.numbers))
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.kind)?;
        for n in &self.numbers {
            write!(f, " {n}")?;
        }
        Ok(())
    }
}

/// A thing's name and its tags (each in lower case, each once).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    pub tags: Vec<String>,
}

/// A line of the file that couldn't be read: its number (counted from 1) and what is wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub message: String,
}

/// The names file: the things named, and the lines kept as they are (notes, and lines that couldn't be read).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    pub things: BTreeMap<Key, Named>,
    pub kept: Vec<String>,
}

/// The longest name kept, and the most tags.
pub const NAME_MOST: usize = 80;
pub const TAGS_MOST: usize = 24;

/// A name as it is kept: one line, its spaces single, at most `NAME_MOST` characters.
pub fn clean_name(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(NAME_MOST).collect()
}

/// Tags from typed words: split at commas when there are any, else at spaces (`clean_tags`).
pub fn tags(text: &str) -> Vec<String> {
    if text.contains(',') { clean_tags(&text.split(',').collect::<Vec<_>>()) } else { clean_tags(&text.split_whitespace().collect::<Vec<_>>()) }
}

/// Tags from a list (one holding commas split at them): each trimmed, its spaces single, in lower case, each once, at
/// most `TAGS_MOST`.
pub fn clean_tags<S: AsRef<str>>(list: &[S]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in list.iter().flat_map(|t| t.as_ref().split(',')) {
        let t = p.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        if !t.is_empty() && !out.contains(&t) && out.len() < TAGS_MOST {
            out.push(t);
        }
    }
    out
}

/// What a person types for a name (the command line's words, the editor's naming box): the name, and the tags when
/// the word `tags` comes after it (`stone well tags well, stone`). `tags ...` alone gives no name.
pub fn name_and_tags(text: &str) -> (String, Option<Vec<String>>) {
    let words: Vec<&str> = text.split_whitespace().collect();
    match words.iter().position(|w| w.eq_ignore_ascii_case("tags")) {
        Some(at) => (clean_name(&words[..at].join(" ")), Some(tags(&words[at + 1..].join(" ")))),
        None => (clean_name(text), None),
    }
}

/// A name in double quotes, with `\` and `"` escaped.
fn quote(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' | '\r' => s.push(' '),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// The quoted name at the start of `text`, and what follows it.
fn unquote(text: &str) -> Result<(String, &str), String> {
    let Some(body) = text.strip_prefix('"') else {
        return Err("the name goes in double quotes after the numbers".into());
    };
    let mut s = String::new();
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((s, &body[i + 1..])),
            '\\' => match chars.next() {
                Some((_, 'n')) => s.push(' '),
                Some((_, c)) => s.push(c),
                None => break,
            },
            c => s.push(c),
        }
    }
    Err("the name's quote isn't closed".into())
}

/// A thing's line as the file has it.
pub fn line(key: &Key, named: &Named) -> String {
    let mut s = format!("{key} {}", quote(&named.name));
    if !named.tags.is_empty() {
        let _ = write!(s, " tags {}", named.tags.join(", "));
    }
    s
}

/// One line of the file read: the thing and its name.
fn read_line(text: &str) -> Result<(Key, Named), String> {
    let t = text.trim();
    let mut words = t.split_whitespace();
    let first = words.next().unwrap_or("");
    let k = kind(first).filter(|k| k.word == first).ok_or_else(|| format!("\"{first}\" isn't a kind of thing names are kept for ({})", kind_words()))?;
    // The kind and its numbers, then the rest from where the name starts.
    let mut rest = &t[first.len()..];
    let mut numbers = Vec::with_capacity(k.numbers);
    for _ in 0..k.numbers {
        rest = rest.trim_start();
        let w = rest.split_whitespace().next().filter(|w| !w.starts_with('"')).ok_or_else(|| format!("{} takes {} number{} ({}) before its name", k.word, k.numbers, if k.numbers == 1 { "" } else { "s" }, k.what))?;
        numbers.push(w.parse::<u32>().map_err(|_| format!("{} takes {} number{} ({}): \"{w}\" isn't one", k.word, k.numbers, if k.numbers == 1 { "" } else { "s" }, k.what))?);
        rest = &rest[w.len()..];
    }
    let (name, after) = unquote(rest.trim_start())?;
    let name = clean_name(&name);
    if name.is_empty() {
        return Err("the name is empty (a thing with no name has no line)".into());
    }
    let after = after.trim();
    let tags = if after.is_empty() {
        Vec::new()
    } else {
        match after.split_whitespace().next() {
            Some("tags") => tags(&after["tags".len()..]),
            _ => return Err(format!("after the name only `tags TAG, TAG...` may come, not \"{after}\"")),
        }
    };
    Ok((Key { kind: k.word, numbers }, Named { name, tags }))
}

/// The names file read: the things named, and each line that couldn't be read with its number. A thing named twice
/// keeps its last name (and that is a problem too).
pub fn read(text: &str) -> (Names, Vec<Problem>) {
    let mut names = Names::default();
    let mut problems = Vec::new();
    let mut seen: BTreeMap<Key, usize> = BTreeMap::new();
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let t = raw.trim();
        if n == 1 && t != HEADER {
            problems.push(Problem { line: 1, message: format!("the first line should be `{HEADER}`") });
            if t.starts_with("neo-rs ") {
                continue;
            }
        }
        if (n == 1 && t == HEADER) || t.is_empty() {
            continue;
        }
        if t.starts_with('#') {
            names.kept.push(raw.trim_end().to_string());
            continue;
        }
        match read_line(t) {
            Ok((key, named)) => {
                if let Some(before) = seen.insert(key.clone(), n) {
                    problems.push(Problem { line: n, message: format!("{key} is named again (line {before} named it first); the last is kept") });
                }
                names.things.insert(key, named);
            }
            Err(message) => {
                problems.push(Problem { line: n, message });
                names.kept.push(raw.trim_end().to_string());
            }
        }
    }
    (names, problems)
}

/// Whether a name and its tags hold every word: each word in the name or in a tag (any case; a word ending in `s` also
/// without it, so "wells" finds "stone well"). No words: every name.
pub fn matches(named: &Named, words: &[String]) -> bool {
    let name = named.name.to_lowercase();
    words.iter().all(|w| {
        let w = w.trim().to_lowercase();
        let hit = |w: &str| name.contains(w) || named.tags.iter().any(|t| t.contains(w));
        w.is_empty() || hit(&w) || (w.len() > 3 && w.ends_with('s') && hit(&w[..w.len() - 1]))
    })
}

/// Words to search for from what was typed: split at spaces and commas, the empty ones left out.
pub fn search_words<S: AsRef<str>>(typed: &[S]) -> Vec<String> {
    typed.iter().flat_map(|t| t.as_ref().split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>()).collect()
}

impl Names {
    /// The file as it is written: the first line, each thing named (by kind and numbers), then the lines kept.
    pub fn text(&self) -> String {
        let mut s = format!("{HEADER}\n");
        for (key, named) in &self.things {
            s.push_str(&line(key, named));
            s.push('\n');
        }
        for l in &self.kept {
            s.push_str(l);
            s.push('\n');
        }
        s
    }

    pub fn get(&self, key: &Key) -> Option<&Named> {
        self.things.get(key)
    }

    /// A thing named or renamed (`name` Some), its tags changed (`tags` Some; None keeps those it has). A thing not
    /// named yet needs a name; an empty name is refused (`clear` takes a name away).
    pub fn set(&mut self, key: Key, name: Option<&str>, tags: Option<Vec<String>>) -> Result<&Named, String> {
        let name = name.map(clean_name);
        if name.as_deref() == Some("") {
            return Err(format!("an empty name for {key}: give it words, or clear its name"));
        }
        let old = self.things.get(&key).cloned();
        let name = match (name, &old) {
            (Some(n), _) => n,
            (None, Some(o)) => o.name.clone(),
            (None, None) => return Err(format!("{key} has no name yet: give it one with its tags")),
        };
        let tags = tags.map(|t| clean_tags(&t)).or_else(|| old.map(|o| o.tags)).unwrap_or_default();
        self.things.insert(key.clone(), Named { name, tags });
        Ok(&self.things[&key])
    }

    /// A thing's name taken away; what it was.
    pub fn clear(&mut self, key: &Key) -> Option<Named> {
        self.things.remove(key)
    }

    /// The things of a kind (every kind: None) whose name and tags hold every word, by kind and numbers.
    pub fn find(&self, kind_word: Option<&str>, words: &[String]) -> Vec<(&Key, &Named)> {
        let kind_word = kind_word.and_then(kind).map(|k| k.word);
        self.things.iter().filter(|(k, n)| kind_word.is_none_or(|w| k.kind == w) && matches(n, words)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(kind: &str, n: &[u32]) -> Key {
        Key::new(kind, n).unwrap()
    }

    #[test]
    fn the_names_file_is_read_and_written_back_the_same() {
        let text = "neo-rs names 1\n\
                    model 909 3 \"stone well\" tags well, stone, village\n\
                    scenery 1023 0 3274560 2 \"market stall roof\"\n\
                    character 536 0 \"A \\\"quiet\\\" miner\" tags miner\n\
                    # my notes\n\
                    effect 137 \"camp fire\" tags fire, smoke\n";
        let (names, problems) = read(text);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(names.things.len(), 4);
        assert_eq!(names.get(&key("model", &[909, 3])), Some(&Named { name: "stone well".into(), tags: vec!["well".into(), "stone".into(), "village".into()] }));
        assert_eq!(names.get(&key("character", &[536, 0])).map(|n| n.name.as_str()), Some("A \"quiet\" miner"));
        assert_eq!(names.get(&key("scenery", &[1023, 0, 3274560, 2])).map(|n| n.tags.len()), Some(0));
        assert_eq!(names.kept, vec!["# my notes".to_string()]);
        // Written: the things by kind and numbers, the notes after them; read again, the same.
        let written = names.text();
        assert_eq!(
            written,
            "neo-rs names 1\ncharacter 536 0 \"A \\\"quiet\\\" miner\" tags miner\neffect 137 \"camp fire\" tags fire, smoke\nmodel 909 3 \"stone well\" tags well, stone, village\nscenery 1023 0 3274560 2 \"market stall roof\"\n# my notes\n"
        );
        let (again, problems) = read(&written);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(again, names);
        assert_eq!(read(&again.text()).0.text(), written);
        // No file: nothing named, nothing wrong.
        assert_eq!(read(""), (Names::default(), vec![]));
    }

    #[test]
    fn bad_lines_are_reported_with_their_numbers_and_kept() {
        let text = "neo-rs names 1\n\
                    model 909 \"a well\"\n\
                    gizmo 1 \"what\"\n\
                    model 909 3 stone well\n\
                    effect 12 \"spark\" smoke\n\
                    character 536 0 \"\"\n\
                    model 909 3 \"well\"\n\
                    music 6 \"market tune\n\
                    model 909 3 \"stone well\" tags well\n";
        let (names, problems) = read(text);
        let lines: Vec<usize> = problems.iter().map(|p| p.line).collect();
        assert_eq!(lines, vec![2, 3, 4, 5, 6, 8, 9], "{problems:?}");
        assert!(problems[0].message.contains("model takes 2 numbers (WORLD OBJECT) before its name"), "{}", problems[0].message);
        assert!(problems[1].message.contains("\"gizmo\" isn't a kind"), "{}", problems[1].message);
        assert!(problems[2].message.contains("double quotes"), "{}", problems[2].message);
        assert!(problems[3].message.contains("only `tags"), "{}", problems[3].message);
        assert!(problems[4].message.contains("empty"), "{}", problems[4].message);
        assert!(problems[5].message.contains("isn't closed"), "{}", problems[5].message);
        assert!(problems[6].message.contains("named again (line 7 named it first)"), "{}", problems[6].message);
        // The last name kept; the lines that couldn't be read kept as they were, after the names.
        assert_eq!(names.things.len(), 1);
        assert_eq!(names.get(&key("model", &[909, 3])).map(|n| n.name.as_str()), Some("stone well"));
        assert_eq!(names.kept.len(), 6);
        let written = names.text();
        assert!(written.starts_with("neo-rs names 1\nmodel 909 3 \"stone well\" tags well\nmodel 909 \"a well\"\ngizmo 1 \"what\"\n"), "{written}");
        // A file without its first line says so, and its things are still read.
        let (names, problems) = read("model 909 3 \"stone well\"\n");
        assert_eq!(problems, vec![Problem { line: 1, message: "the first line should be `neo-rs names 1`".into() }]);
        assert_eq!(names.things.len(), 1);
        let (names, problems) = read("neo-rs names 2\nmodel 909 3 \"stone well\"\n");
        assert_eq!((problems.len(), names.things.len(), names.kept.len()), (1, 1, 0));
    }

    #[test]
    fn names_are_found_by_their_words_and_tags() {
        let mut names = Names::default();
        names.set(key("model", &[909, 3]), Some("Stone  well"), Some(tags("well, stone, village"))).unwrap();
        names.set(key("model", &[909, 4]), Some("wooden cart"), Some(tags("cart wood farm"))).unwrap();
        names.set(key("scenery", &[909, 0, 1038736, 3]), Some("farm fence"), Some(tags("fence, wood"))).unwrap();
        names.set(key("character", &[536, 0]), Some("Bori miner"), None).unwrap();
        let found = |kind: Option<&str>, w: &[&str]| -> Vec<String> { names.find(kind, &search_words(w)).iter().map(|(k, _)| k.to_string()).collect() };
        // By the name's words (any case, plurals), by a tag, by both, and by a kind.
        assert_eq!(found(None, &["stone well"]), vec!["model 909 3"]);
        assert_eq!(found(None, &["WELLS"]), vec!["model 909 3"]);
        assert_eq!(found(None, &["village"]), vec!["model 909 3"]);
        assert_eq!(found(None, &["wood"]), vec!["model 909 4", "scenery 909 0 1038736 3"]);
        assert_eq!(found(Some("scenery"), &["wood"]), vec!["scenery 909 0 1038736 3"]);
        assert_eq!(found(Some("models"), &["wood", "farm"]), vec!["model 909 4"]);
        assert_eq!(found(None, &["wood,", "fence"]), vec!["scenery 909 0 1038736 3"]);
        assert_eq!(found(None, &["miner"]), vec!["character 536 0"]);
        assert!(found(None, &["dragon"]).is_empty());
        assert_eq!(found(None, &[]).len(), 4);
        // The name kept with single spaces; tags in lower case, each once.
        assert_eq!(names.get(&key("model", &[909, 3])).unwrap().name, "Stone well");
        assert_eq!(names.get(&key("model", &[909, 4])).unwrap().tags, vec!["cart", "wood", "farm"]);
    }

    #[test]
    fn a_name_is_set_changed_and_cleared() {
        let mut names = Names::default();
        let well = key("model", &[909, 3]);
        // No name yet: tags alone are refused, and so is an empty name.
        assert!(names.set(well.clone(), None, Some(vec!["well".into()])).unwrap_err().contains("has no name yet"));
        assert!(names.set(well.clone(), Some("  "), None).unwrap_err().contains("empty name"));
        names.set(well.clone(), Some("well"), Some(vec!["Well".into(), "stone".into(), "well".into()])).unwrap();
        assert_eq!(names.get(&well), Some(&Named { name: "well".into(), tags: vec!["well".into(), "stone".into()] }));
        // A new name keeps the tags; new tags keep the name.
        names.set(well.clone(), Some("stone well"), None).unwrap();
        assert_eq!(names.get(&well).unwrap().tags, vec!["well", "stone"]);
        names.set(well.clone(), None, Some(vec!["village".into()])).unwrap();
        assert_eq!(names.get(&well), Some(&Named { name: "stone well".into(), tags: vec!["village".into()] }));
        assert_eq!(line(&well, names.get(&well).unwrap()), "model 909 3 \"stone well\" tags village");
        assert!(names.clear(&well).is_some());
        assert!(names.clear(&well).is_none());
        assert_eq!(names.text(), "neo-rs names 1\n");
    }

    #[test]
    fn keys_and_typed_names_are_read() {
        assert_eq!(Key::read(&["model", "909", "3", "stone"]), Ok((key("model", &[909, 3]), 3)));
        assert_eq!(Key::read(&["Scenery", "909", "0", "1038736", "3"]).map(|k| k.0.to_string()), Ok("scenery 909 0 1038736 3".into()));
        assert!(Key::read(&["model", "909"]).unwrap_err().contains("takes 2 numbers"));
        assert!(Key::read(&["model", "909", "x"]).unwrap_err().contains("\"x\" isn't one"));
        assert!(Key::read(&["item", "4"]).unwrap_err().contains("isn't a kind"));
        assert!(Key::new("effect", &[1, 2]).unwrap_err().contains("effect takes 1 number (EFFECT), not 2"));
        assert_eq!(name_and_tags("stone well tags well, stone"), ("stone well".into(), Some(vec!["well".into(), "stone".into()])));
        assert_eq!(name_and_tags("  old   mill "), ("old mill".into(), None));
        assert_eq!(name_and_tags("tags a b"), (String::new(), Some(vec!["a".into(), "b".into()])));
        assert_eq!(tags("market stall, well ,, Well"), vec!["market stall", "well"]);
        assert_eq!(clean_tags(&["Market  stall", "well, rope", "WELL"]), vec!["market stall", "well", "rope"]);
    }

    #[test]
    fn the_ai_guide_has_the_names() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`names.txt`", "`neo-rs names 1`", "`--level-name ", "`--find ", "`--level-catalog find", "`--unnamed`", "`--clear`", "`names find", "`names set ", "`names clear "] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
        for k in KINDS {
            assert!(guide.contains(&format!("`{} {}", k.word, k.what)), "the guide has no `{} {}`", k.word, k.what);
        }
    }
}
