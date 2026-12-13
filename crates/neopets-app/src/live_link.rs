//! The live link (docs/EDITOR-ROADMAP.md part 70; this build's own, for AIs): the MCP server (`neopets-app --mcp`,
//! mcp.rs) talks to the game the user has open, and to its level editor, over a local connection. Through it an AI
//! sees what the user sees and does what the editor's own buttons do while the user watches: what is picked, where
//! the view is, which world is open and whether a play-test runs; a picture of the window; a piece picked and framed;
//! a play-test started (from the hero, the camera, an entry point or a spot) and stopped; and the story flags, values
//! and quest steps read during play. Without the link every MCP tool still works on the files.
//!
//! - **Off until the user turns it on**: the editor's File > AI live link, kept as `live_link on` in the editor's
//!   settings file (private/level-editor.txt) so that it comes on again with the game; or a script's `link on` for
//!   its own run. A run in a hidden window that isn't a script's (the diagnostic shots) and a run with the edits off
//!   never open it.
//! - **This computer only**: it listens on 127.0.0.1 at a port the system picks, never on another address, and takes
//!   connections from 127.0.0.1 alone, at most `MOST` at once.
//! - **A key**: each time it opens it makes a new key from the system's random numbers (`random_key`) and writes it
//!   with the port to `live-link.txt` in the levels folder (private/levels; `LinkFile`). A connection's first line must
//!   be `{"key": "KEY"}` with that key, within `KEY_SECONDS`; anything else is refused and the connection closed. The
//!   file goes when the link is turned off or the game ends (if it is still this game's).
//! - **The protocol**: one JSON object a line each way. The key is answered `{"ok": true, "game": ..., "version":
//!   ...}`. Then each request is `{"id": ID, "do": WHAT, ...}` and its answer `{"id": ID, ...}`, or `{"id": ID,
//!   "error": ..., "fix": ...}`, in turn (a connection's next request is read once the last is answered). WHAT is
//!   `state`, `picture`, `select`, `play`, `stop` or `read` (`Ask`).
//! - **The same code as the scripts**: picking, framing and Play go to the editor as the script commands `pick ID`,
//!   `pick also ID`, `focus`, `play`, `play here`, `play point ID` and `play at X Y Z YAW` (`script_lines`; the
//!   editor's `editor_mouse` runs them), stopping is the play-test panel's Editor button (`reopen`, as the script's
//!   `editor`), the picture is the script's `shot`, and the reads are the play-test panel's watch and log.
//! - **Nil when off**: the link's system runs only while it is on or closing (`running`).

use super::test_panel::TestPanel;
use super::{scripted, Editor, Sel};
use crate::dev_menu::DevMenu;
use crate::orbit::Orbit;
use crate::PlayState;
use bevy::prelude::*;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

/// The link file's name (in the levels folder) and its first line.
pub(crate) const FILE: &str = "live-link.txt";
pub(crate) const HEADER: &str = "neo-rs live link 1";
/// The settings file's line that keeps the link on.
const SETTING: &str = "live_link";
/// The most connections at once, the longest line taken, and the seconds a connection has to give the key.
const MOST: usize = 4;
const LONGEST: usize = 64 * 1024;
const KEY_SECONDS: f32 = 5.0;

/// Whether the link is wanted (the File menu, a script's `link`, the settings file at the start), whether it is
/// open, and its port (for the File menu's words).
static WANTED: AtomicBool = AtomicBool::new(false);
static OPEN: AtomicBool = AtomicBool::new(false);
static PORT: AtomicU32 = AtomicU32::new(0);
static READ: std::sync::Once = std::sync::Once::new();

/// The link file: where the game listens and its key.
pub(crate) fn file() -> PathBuf {
    super::folder().join(FILE)
}

/// What the link file says: the port on 127.0.0.1 and the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkFile {
    pub(crate) port: u16,
    pub(crate) key: String,
}

impl LinkFile {
    pub(crate) fn text(&self) -> String {
        format!("{HEADER}\n# The level editor's live link (File > AI live link): an AI's MCP server reads this to reach the game.\nport {}\nkey {}\n", self.port, self.key)
    }

    pub(crate) fn parse(text: &str) -> Result<LinkFile, String> {
        let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
        if lines.next() != Some(HEADER) {
            return Err(format!("its first line isn't {HEADER}"));
        }
        let (mut port, mut key) = (None, None);
        for l in lines {
            match l.split_once(' ') {
                Some(("port", p)) => port = p.trim().parse::<u16>().ok().filter(|p| *p > 0),
                Some(("key", k)) if k.trim().len() >= 16 && k.trim().bytes().all(|b| b.is_ascii_hexdigit()) => key = Some(k.trim().to_string()),
                _ => {}
            }
        }
        match (port, key) {
            (Some(port), Some(key)) => Ok(LinkFile { port, key }),
            _ => Err("it has no port or no key".into()),
        }
    }

    pub(crate) fn read_from(f: &Path) -> std::io::Result<Result<LinkFile, String>> {
        std::fs::read_to_string(f).map(|t| LinkFile::parse(&t))
    }
}

/// A new key: 16 bytes of the system's random numbers (Windows' BCryptGenRandom, else /dev/urandom), in hex. None
/// when the system gives none: the link doesn't open with a key that could be guessed.
fn random_key() -> Result<String, String> {
    let mut b = [0u8; 16];
    #[cfg(windows)]
    {
        use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
        // SAFETY: a buffer of ours, the system's own generator.
        let status = unsafe { BCryptGenRandom(None, &mut b, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
        if status.is_err() {
            return Err(format!("the system gave no random numbers ({:#x})", status.0));
        }
    }
    #[cfg(not(windows))]
    {
        std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).map_err(|e| format!("the system gave no random numbers: {e}"))?;
    }
    if b.iter().all(|&x| x == 0) {
        return Err("the system gave no random numbers".into());
    }
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// Two keys the same, looked at whole whatever they hold (no answer sooner for a better guess).
pub(crate) fn same_key(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// The answer to a connection's first line: `Ok` (the greeting) to `{"key": KEY}` with this link's key, else the
/// refusal, after which the connection is closed.
pub(crate) fn hello(line: &str, key: &str) -> Result<Value, Value> {
    let given = serde_json::from_str::<Value>(line).ok().and_then(|v| v.get("key").and_then(Value::as_str).map(str::to_string));
    match given {
        Some(k) if same_key(&k, key) => Ok(json!({"ok": true, "game": "neopets-app", "version": env!("CARGO_PKG_VERSION")})),
        Some(_) => Err(json!({"error": "refused: the key isn't this game's", "fix": "read the key again from the levels folder's live-link.txt (it is new each time the link is turned on)"})),
        None => Err(json!({"error": "refused: the first line must be {\"key\": \"...\"}", "fix": "send the key from the levels folder's live-link.txt first"})),
    }
}

/// Where a play-test starts (the editor's Play buttons).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Start {
    /// Play: from where the hero stood.
    Hero,
    /// Play here: the ground where the editor's camera looks.
    Camera,
    /// Play from this point: entry point piece ID.
    Point(u32),
    /// A spot and a heading (degrees about +y from +z).
    At([f32; 3], f32),
}

/// A request of the link.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    State,
    Picture,
    /// Pieces picked (the first the main one), and the view framed on what is picked.
    Select { piece: Option<u32>, also: Vec<u32>, frame: bool },
    Play(Start),
    Stop,
    /// The story flags asked about.
    Read { flags: Vec<u16> },
    /// Part 85: the world's proposal read again at once (one was just made), and what the editor shows of it.
    Proposal,
}

/// The words a request's `do` may be.
pub(crate) const ASKS: [&str; 7] = ["state", "picture", "select", "play", "stop", "read", "proposal"];

/// A request's line read: its id (null when it has none) and what it asks, or the answer that says what is wrong.
pub(crate) fn parse_ask(line: &str) -> Result<(Value, Ask), Value> {
    let bad = |id: &Value, e: String, fix: &str| json!({"id": id, "error": e, "fix": fix});
    let v: Value = match serde_json::from_str(line) {
        Ok(v @ Value::Object(_)) => v,
        _ => return Err(bad(&Value::Null, "a request is one JSON object".into(), "send {\"id\": 1, \"do\": \"state\"} on one line")),
    };
    let id = v.get("id").cloned().unwrap_or(Value::Null);
    let u32_of = |name: &str| -> Result<Option<u32>, Value> {
        match v.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(&id, format!("{name} is a whole number, not {n}"), "give a piece's id")),
        }
    };
    let ask = match v.get("do").and_then(Value::as_str) {
        Some("state") => Ask::State,
        Some("picture") => Ask::Picture,
        Some("stop") => Ask::Stop,
        Some("select") => {
            let piece = u32_of("piece")?;
            let also = match v.get("also") {
                None | Some(Value::Null) => Vec::new(),
                Some(Value::Array(a)) => a.iter().map(|n| n.as_u64().and_then(|n| u32::try_from(n).ok())).collect::<Option<Vec<u32>>>().ok_or_else(|| bad(&id, "also is a list of pieces' ids".into(), "give whole numbers"))?,
                Some(_) => return Err(bad(&id, "also is a list of pieces' ids".into(), "give whole numbers")),
            };
            let frame = match v.get("frame") {
                None | Some(Value::Null) => false,
                Some(Value::Bool(b)) => *b,
                Some(_) => return Err(bad(&id, "frame is true or false".into(), "give true to frame the view on it")),
            };
            if piece.is_none() && (!also.is_empty() || !frame) {
                return Err(bad(&id, "select needs piece (an id), or frame alone to frame what is selected".into(), "give piece"));
            }
            Ask::Select { piece, also, frame }
        }
        Some("play") => {
            let point = u32_of("point")?;
            let at = match v.get("at") {
                None | Some(Value::Null) => None,
                Some(Value::Array(a)) if a.len() == 3 && a.iter().all(Value::is_number) => Some([0, 1, 2].map(|k| a[k].as_f64().unwrap_or(0.0) as f32)),
                Some(_) => return Err(bad(&id, "at is [x, y, z]".into(), "give three numbers")),
            };
            let turn = match v.get("turn") {
                None | Some(Value::Null) => 0.0,
                Some(n) => n.as_f64().ok_or_else(|| bad(&id, "turn is a number (degrees)".into(), "give the heading in degrees: 0 faces +z, 90 faces +x"))? as f32,
            };
            let from = v.get("from").and_then(Value::as_str);
            match (from, point, at) {
                (None | Some("hero"), None, None) => Ask::Play(Start::Hero),
                (Some("camera"), None, None) => Ask::Play(Start::Camera),
                (None | Some("point"), Some(p), None) => Ask::Play(Start::Point(p)),
                (None | Some("at"), None, Some(at)) => Ask::Play(Start::At(at, turn)),
                _ => return Err(bad(&id, "play takes one of: from hero (the default), from camera, point ID, or at [x, y, z]".into(), "give only one")),
            }
        }
        Some("read") => {
            let flags = match v.get("flags") {
                None | Some(Value::Null) => Vec::new(),
                Some(Value::Array(a)) => a.iter().map(|n| n.as_u64().and_then(|n| u16::try_from(n).ok())).collect::<Option<Vec<u16>>>().ok_or_else(|| bad(&id, "flags is a list of story flags' numbers (0 to 65535)".into(), "give whole numbers"))?,
                Some(_) => return Err(bad(&id, "flags is a list of story flags' numbers".into(), "give whole numbers")),
            };
            Ask::Read { flags }
        }
        Some("proposal") => Ask::Proposal,
        Some(w) => return Err(bad(&id, format!("there is no request \"{w}\""), &format!("do is one of {}", ASKS.join(", ")))),
        None => return Err(bad(&id, "a request has do".into(), &format!("do is one of {}", ASKS.join(", ")))),
    };
    Ok((id, ask))
}

/// The editor's script commands a request is done by (the same as `--level-script`'s, run by `editor_mouse`).
pub(crate) fn script_lines(ask: &Ask) -> Vec<String> {
    match ask {
        Ask::Select { piece, also, frame } => {
            let mut out: Vec<String> = piece.iter().map(|p| format!("pick {p}")).collect();
            out.extend(also.iter().map(|a| format!("pick also {a}")));
            if *frame {
                out.push("focus".into());
            }
            out
        }
        Ask::Play(Start::Hero) => vec!["play".into()],
        Ask::Play(Start::Camera) => vec!["play here".into()],
        Ask::Play(Start::Point(p)) => vec![format!("play point {p}")],
        Ask::Play(Start::At(at, yaw)) => vec![format!("play at {} {} {} {yaw}", at[0], at[1], at[2])],
        _ => Vec::new(),
    }
}

/// Where the setting is kept: the editor's settings file; in a script's run the one beside its test levels
/// (NEOPETS_LEVELS_DIR), or none (the user's settings are left alone, as the grid's and the favourites' are).
fn setting_file() -> Option<PathBuf> {
    match (scripted(), crate::envs::var_os("NEOPETS_LEVELS_DIR")) {
        (false, _) => Some(PathBuf::from(crate::level_add::SETTINGS_FILE)),
        (true, Some(d)) => Some(PathBuf::from(d).join("level-editor.txt")),
        (true, None) => None,
    }
}

/// The settings file's `live_link on|off` line (the last one counts; none is off).
pub(crate) fn setting_read(text: &str) -> bool {
    text.lines().filter_map(|l| l.trim().strip_prefix(SETTING)).filter(|r| r.starts_with(' ')).last().is_some_and(|r| r.trim() == "on")
}

/// The settings file's text with its `live_link` line set, its other lines kept.
pub(crate) fn setting_text(old: &str, on: bool) -> String {
    let mut s = String::new();
    for line in old.lines().filter(|l| l.split_whitespace().next() != Some(SETTING)) {
        s.push_str(line);
        s.push('\n');
    }
    if s.is_empty() {
        s.push_str("# The level editor's own settings (this build's, not the game's).\n");
    }
    s.push_str(&format!("{SETTING} {}\n", if on { "on" } else { "off" }));
    s
}

/// Whether this run may open the link: not a hidden window's run that isn't a script's (the diagnostic shots, which
/// would take the user's link file), and not with the edits off.
fn allowed() -> bool {
    super::edits_on() && (scripted() || !crate::hidden_window())
}

/// The link's system's run condition: the setting read once, then on while the link is wanted or still open. With
/// the link off this is all it costs a frame.
pub fn running() -> bool {
    READ.call_once(|| {
        if allowed() && setting_file().and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|t| setting_read(&t)) {
            WANTED.store(true, Ordering::Relaxed);
        }
    });
    WANTED.load(Ordering::Relaxed) || OPEN.load(Ordering::Relaxed)
}

/// The File menu's AI live link: turned on or off, and kept so for the next run.
pub(crate) fn switch(ed: &mut Editor) {
    let on = !WANTED.load(Ordering::Relaxed);
    if on && !allowed() {
        ed.say("The AI live link can't be turned on in this run (the edits are off)");
        return;
    }
    WANTED.store(on, Ordering::Relaxed);
    if let Some(f) = setting_file() {
        let old = std::fs::read_to_string(&f).unwrap_or_default();
        if let Some(d) = f.parent().filter(|d| !d.as_os_str().is_empty()) {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&f, setting_text(&old, on));
    }
    ed.say(if on {
        format!("AI live link on: an AI's MCP server (neopets-app --mcp) can now see this window, pick, frame and play-test here; its key is in {} (File > AI live link turns it off)", file().display())
    } else {
        "AI live link off: AI tools work on the files only".to_string()
    });
}

/// The File menu entry's words.
pub(crate) fn menu_label() -> String {
    match (WANTED.load(Ordering::Relaxed), OPEN.load(Ordering::Relaxed)) {
        (true, true) => format!("AI live link: on (port {})", PORT.load(Ordering::Relaxed)),
        (true, false) => "AI live link: opening".to_string(),
        (false, _) => "AI live link: off".to_string(),
    }
}

/// A script's `link [on|off]`: the link turned on or off for this run (not kept), or how it stands.
pub(crate) fn script(words: &[&str]) -> String {
    match words {
        ["on"] if !allowed() => "live link: not in this run (the edits are off)".to_string(),
        ["on" | "off"] => {
            WANTED.store(words[0] == "on", Ordering::Relaxed);
            format!("live link {}", words[0])
        }
        [] => match (WANTED.load(Ordering::Relaxed), OPEN.load(Ordering::Relaxed)) {
            (_, true) => format!("live link on: port {} on 127.0.0.1, key in {}", PORT.load(Ordering::Relaxed), file().display()),
            (true, false) => "live link opening".to_string(),
            (false, false) => "live link off".to_string(),
        },
        _ => "link [on|off]".to_string(),
    }
}

/// One connection: what came in and isn't read yet, what is to go out, whether it gave the key, when it came,
/// whether a request of it waits for its answer, and whether it is to close (once what is to go out has gone).
struct Conn {
    id: u64,
    stream: TcpStream,
    inbox: Vec<u8>,
    out: Vec<u8>,
    trusted: bool,
    since: f32,
    busy: bool,
    closing: bool,
    ended: bool,
    dead: bool,
}

impl Conn {
    fn send(&mut self, v: &Value) {
        self.out.extend_from_slice(v.to_string().as_bytes());
        self.out.push(b'\n');
    }

    fn refuse(&mut self, v: Value) {
        self.send(&v);
        self.closing = true;
        self.inbox.clear();
    }

    /// What has come in, taken (the other end done: `ended`; gone wrong: `dead`).
    fn read(&mut self) {
        let mut buf = [0u8; 8192];
        while !self.ended && !self.dead {
            match self.stream.read(&mut buf) {
                Ok(0) => self.ended = true,
                Ok(n) => {
                    self.inbox.extend_from_slice(&buf[..n]);
                    if self.inbox.len() > LONGEST * 2 {
                        break;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => self.dead = true,
            }
        }
    }

    /// The next whole line, or a refusal when a line runs past `LONGEST`.
    fn line(&mut self) -> Option<String> {
        match self.inbox.iter().position(|&b| b == b'\n') {
            Some(n) if n <= LONGEST => {
                let line: Vec<u8> = self.inbox.drain(..=n).collect();
                Some(String::from_utf8_lossy(&line).trim().to_string())
            }
            Some(_) => {
                self.refuse(json!({"error": "a line longer than the link takes", "fix": "send one request a line, each under 64 KB"}));
                None
            }
            None if self.inbox.len() > LONGEST => {
                self.refuse(json!({"error": "a line longer than the link takes", "fix": "send one request a line, each under 64 KB"}));
                None
            }
            None => None,
        }
    }

    /// As much of what is to go out as the connection takes now.
    fn flush(&mut self) {
        while !self.out.is_empty() && !self.dead {
            match self.stream.write(&self.out) {
                Ok(0) => self.dead = true,
                Ok(n) => {
                    self.out.drain(..n);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => self.dead = true,
            }
        }
    }
}

/// The listening side: on 127.0.0.1 only, its port, the key, and its connections.
pub(crate) struct Link {
    listener: TcpListener,
    pub(crate) port: u16,
    key: String,
    conns: Vec<Conn>,
    next: u64,
}

impl Link {
    /// Listening on 127.0.0.1 at a free port.
    pub(crate) fn open(key: String) -> std::io::Result<Link> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        Ok(Link { listener, port, key, conns: Vec::new(), next: 1 })
    }

    /// One look (no waiting): new connections taken (from 127.0.0.1 only; past `MOST` refused), what came in read,
    /// each new connection's key checked, and the next request of each connection that isn't waiting for an answer
    /// handed out as (connection, line). What is to go out is sent as far as it goes.
    pub(crate) fn poll(&mut self, now: f32) -> Vec<(u64, String)> {
        loop {
            match self.listener.accept() {
                Ok((stream, addr)) => {
                    if !addr.ip().is_loopback() || stream.set_nonblocking(true).is_err() {
                        continue;
                    }
                    let _ = stream.set_nodelay(true);
                    let mut c = Conn { id: self.next, stream, inbox: Vec::new(), out: Vec::new(), trusted: false, since: now, busy: false, closing: false, ended: false, dead: false };
                    self.next += 1;
                    if self.conns.iter().filter(|c| !c.closing).count() >= MOST {
                        c.refuse(json!({"error": "the game's live link has as many connections as it takes", "fix": "close another connection to it, then try again"}));
                    }
                    self.conns.push(c);
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let mut asks = Vec::new();
        for c in &mut self.conns {
            if !c.closing {
                c.read();
            }
            while !c.busy && !c.closing {
                let Some(line) = c.line() else { break };
                if line.is_empty() {
                    continue;
                }
                if !c.trusted {
                    match hello(&line, &self.key) {
                        Ok(v) => {
                            c.trusted = true;
                            c.send(&v);
                        }
                        Err(v) => c.refuse(v),
                    }
                    continue;
                }
                c.busy = true;
                asks.push((c.id, line));
            }
            if !c.trusted && !c.closing && now - c.since > KEY_SECONDS {
                c.refuse(json!({"error": "refused: no key in time", "fix": "send {\"key\": \"...\"} from the levels folder's live-link.txt as the first line"}));
            }
            c.flush();
        }
        // Gone: broken, or closing with all sent, or ended by the other side with nothing left to answer.
        self.conns.retain(|c| !c.dead && !(c.closing && c.out.is_empty()) && !(c.ended && !c.busy && c.out.is_empty() && !c.inbox.contains(&b'\n')));
        asks
    }

    /// The answer to connection `conn`'s request (its next request is read after it).
    pub(crate) fn answer(&mut self, conn: u64, v: &Value) {
        if let Some(c) = self.conns.iter_mut().find(|c| c.id == conn) {
            c.send(v);
            c.busy = false;
            c.flush();
        }
    }
}

/// The game's side between frames: the link while it is open, the requests waiting on the editor or a picture, the
/// pictures taken, and the link file written (taken away when the link closes, if it is still this game's).
#[derive(Default)]
pub struct Live {
    link: Option<Link>,
    waits: Vec<Waiting>,
    shots: u32,
    written: Option<LinkFile>,
}

impl Live {
    fn close(&mut self) {
        self.link = None;
        for w in self.waits.drain(..) {
            if let Wait::Picture(p) = w.wait {
                let _ = std::fs::remove_file(p);
            }
        }
        if let Some(lf) = self.written.take() {
            if matches!(LinkFile::read_from(&file()), Ok(Ok(now)) if now == lf) {
                let _ = std::fs::remove_file(file());
            }
        }
        OPEN.store(false, Ordering::Relaxed);
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.close();
    }
}

/// A request waiting: its connection and id, what it waits for, until when, and the frames it has waited.
struct Waiting {
    conn: u64,
    id: Value,
    wait: Wait,
    until: f32,
    frames: u32,
}

enum Wait {
    /// The editor to take a pick (and frame it): this one main, or (None) only a frame.
    Picked(Option<Sel>),
    /// The play-test to run.
    Playing,
    /// The editor to be open again.
    Editing,
    /// The picture in this file.
    Picture(PathBuf),
}

/// A place's numbers as JSON, to thousandths (as the level files keep them).
fn xyz(v: impl Into<[f32; 3]>) -> Value {
    let v: [f32; 3] = v.into();
    json!(v.map(|x| ((f64::from(x)) * 1000.0).round() / 1000.0))
}

/// Whether a play-test from the editor runs (the play-test panel's own test).
fn playtest(ed: &Editor) -> bool {
    !ed.open && ed.played.is_some()
}

/// What is picked in the editor, the main one first: each piece's id, kind, name and place; a path's point; a
/// world's own placed object or scenery piece.
fn picked_json(ed: &Editor, play: &crate::play::Play) -> Vec<Value> {
    ed.picked()
        .into_iter()
        .map(|s| {
            let mut o = match s {
                Sel::Piece(id) => json!({"piece": id, "kind": ed.edits.pieces.get(&id).map(neopets_sim::level_edit::piece_word)}),
                Sel::PathPoint(id, k) => json!({"piece": id, "point": k, "kind": "path"}),
                Sel::Object(n) => json!({"object": n, "kind": "object"}),
                Sel::Scenery(k) => json!({"scenery": [k.tree, k.leaf, k.piece], "kind": "scenery"}),
            };
            if let Sel::Piece(id) | Sel::PathPoint(id, _) = s {
                if let Some(n) = ed.edits.names.get(&id) {
                    o["name"] = json!(n);
                }
            }
            if let Some(p) = ed.place_of(play, s) {
                o["at"] = xyz(p.at);
                o["turn"] = xyz(p.turn);
                o["size"] = xyz(p.size);
            }
            o
        })
        .collect()
}

/// `state`: the world open, the editor and the play-test, what is picked, the view and the hero.
fn state_json(ed: &Editor, play: &crate::play::Play, dev: &DevMenu, camera: Option<&GlobalTransform>) -> Value {
    let world = play.edit_pack();
    let (eye, looking) = match (dev.free, camera) {
        (Some(f), _) => (f.eye(), f.forward()),
        (None, Some(c)) => (c.translation(), c.forward().as_vec3()),
        (None, None) => (Vec3::ZERO, Vec3::Z),
    };
    let mut view = json!({"eye": xyz(eye), "looking": xyz(looking)});
    if ed.open {
        view["at"] = xyz(eye + looking * ed.view_dist);
    }
    let selected = if ed.open { picked_json(ed, play) } else { Vec::new() };
    let mut o = json!({
        "world": world,
        "user_world": crate::play::quests::is_user_world(world),
        "editor": ed.open,
        "playtest": playtest(ed),
        "selected": selected,
        "camera": view,
        "hero": xyz(play.player.loco.position()),
    });
    if play.world.pack != world {
        o["land"] = json!(play.world.pack);
    }
    if ed.open && ed.pack == world {
        if let Some(l) = &ed.edits.level {
            o["name"] = json!(l.name);
        }
        o["pieces"] = json!(ed.edits.pieces.len());
        o["unsaved"] = json!(ed.unsaved);
    }
    o
}

/// `read`: the story flags on (and each asked about), those turned on and off since the play-test began, the values,
/// the quests and their steps, the hero, and the play-test panel's watch and the end of its log.
fn read_json(ed: &Editor, play: &crate::play::Play, panel: &TestPanel, flags: &[u16]) -> Value {
    let rows = play.journal_quests();
    let quests: Vec<Value> = play
        .progress
        .quests
        .iter()
        .map(|q| {
            let objective = rows.iter().find(|r| r.name == q.name).map(|r| r.objective.replace('\n', " / "));
            json!({"name": q.name, "step": q.step, "done": q.done, "objective": objective})
        })
        .collect();
    let values: serde_json::Map<String, Value> = play.progress.values.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
    let mut o = json!({
        "world": play.edit_pack(),
        "editor": ed.open,
        "playtest": playtest(ed),
        "flags_on": play.state.flags.iter().collect::<Vec<_>>(),
        "values": values,
        "quests": quests,
        "hero": {"at": xyz(play.player.loco.position()), "hp": play.player.hero_hp, "max": play.player.hero_max, "np": play.state.neopoints},
        "watch": panel.watch(play),
        "log": panel.log(play, 20).iter().map(|l| l.trim_start().to_string()).collect::<Vec<_>>(),
    });
    if !flags.is_empty() {
        let asked: serde_json::Map<String, Value> = flags.iter().map(|f| (f.to_string(), json!(play.state.flags.contains(f)))).collect();
        o["flags"] = Value::Object(asked);
    }
    if let Some((on, off)) = panel.flags_since(play) {
        o["flags_changed"] = json!({"on": on, "off": off});
    }
    o
}

/// An answer with its request's id.
fn with_id(mut v: Value, id: &Value) -> Value {
    if let Value::Object(m) = &mut v {
        m.insert("id".into(), id.clone());
    }
    v
}

fn failure(id: &Value, error: impl Into<String>, fix: impl Into<String>) -> Value {
    json!({"id": id, "error": error.into(), "fix": fix.into()})
}

/// The link's system (`running`): opened and closed as it is wanted, its requests taken and answered, and the
/// requests that wait on the editor or a picture answered when they are done (or when they have waited too long).
#[allow(clippy::too_many_arguments)]
pub fn live_link(
    mut commands: Commands,
    time: Res<Time<bevy::time::Real>>,
    mut live: Local<Live>,
    mut ed: ResMut<Editor>,
    play: Option<Res<PlayState>>,
    dev: Res<DevMenu>,
    panel: Res<TestPanel>,
    cameras: Query<&GlobalTransform, With<Orbit>>,
) {
    use bevy::render::view::screenshot::{save_to_disk, Screenshot};
    let now = time.elapsed_secs();
    let wanted = WANTED.load(Ordering::Relaxed);
    if !wanted {
        if live.link.is_some() {
            live.close();
            info!("live link closed");
        }
        OPEN.store(false, Ordering::Relaxed);
        return;
    }
    if live.link.is_none() {
        let opened = random_key().and_then(|key| {
            let link = Link::open(key.clone()).map_err(|e| format!("it couldn't listen on 127.0.0.1: {e}"))?;
            let lf = LinkFile { port: link.port, key };
            let f = file();
            if let Some(d) = f.parent().filter(|d| !d.as_os_str().is_empty()) {
                let _ = std::fs::create_dir_all(d);
            }
            std::fs::write(&f, lf.text()).map_err(|e| format!("{}: {e}", f.display()))?;
            Ok((link, lf))
        });
        match opened {
            Ok((link, lf)) => {
                info!("live link on: 127.0.0.1 port {} (key in {})", link.port, file().display());
                PORT.store(u32::from(link.port), Ordering::Relaxed);
                live.link = Some(link);
                live.written = Some(lf);
                OPEN.store(true, Ordering::Relaxed);
            }
            Err(e) => {
                WANTED.store(false, Ordering::Relaxed);
                warn!("The AI live link couldn't open: {e}");
                ed.say(format!("The AI live link couldn't open: {e}"));
                return;
            }
        }
    }
    let Live { link, waits, shots, .. } = &mut *live;
    let Some(link) = link.as_mut() else { return };
    let camera = cameras.iter().next();
    for (conn, line) in link.poll(now) {
        let (id, ask) = match parse_ask(&line) {
            Ok(x) => x,
            Err(e) => {
                link.answer(conn, &e);
                continue;
            }
        };
        let Some(play) = play.as_deref().map(|p| &p.play) else {
            link.answer(conn, &failure(&id, "the game isn't in play (it is at its menus)", "ask the user to start or load a game"));
            continue;
        };
        let wait = |wait: Wait, seconds: f32| Waiting { conn, id: id.clone(), wait, until: now + seconds, frames: 0 };
        let needs_editor = || {
            if playtest(&ed) {
                Some(failure(&id, "a play-test is running", "live_stop goes back to the editor first"))
            } else if !ed.open {
                Some(failure(&id, "the level editor isn't open (the user is playing)", "ask the user to open the editor (Insert, with Dev mode on)"))
            } else {
                None
            }
        };
        match ask {
            Ask::State => link.answer(conn, &with_id(state_json(&ed, play, &dev, camera), &id)),
            Ask::Read { flags } => link.answer(conn, &with_id(read_json(&ed, play, &panel, &flags), &id)),
            // Part 85: the proposal file read again now, and what the editor shows of it (`proposal_view`).
            Ask::Proposal => {
                if ed.open {
                    super::proposal_view::refresh(&mut ed, true);
                }
                link.answer(conn, &with_id(super::proposal_view::shown_json(&ed), &id));
            }
            // The script's `shot`.
            Ask::Picture => {
                *shots += 1;
                let f = std::env::temp_dir().join(format!("neopets-live-{}-{}.png", std::process::id(), shots));
                let _ = std::fs::remove_file(&f);
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(f.clone()));
                waits.push(wait(Wait::Picture(f), 10.0));
            }
            Ask::Select { piece, ref also, .. } => {
                if let Some(e) = needs_editor() {
                    link.answer(conn, &e);
                    continue;
                }
                if let Some(p) = piece.iter().chain(also).find(|p| !ed.edits.pieces.contains_key(p)) {
                    link.answer(conn, &failure(&id, format!("world {} has no piece {p}", ed.pack), "live_state or world_read give the pieces' ids"));
                    continue;
                }
                if piece.is_none() && ed.selected.is_none() {
                    link.answer(conn, &failure(&id, "nothing is selected to frame", "give piece"));
                    continue;
                }
                ed.test_do.extend(script_lines(&ask));
                waits.push(wait(Wait::Picked(piece.map(Sel::Piece)), 5.0));
            }
            Ask::Play(start) => {
                if let Some(e) = needs_editor() {
                    link.answer(conn, &e);
                    continue;
                }
                if let Start::Point(p) = start {
                    if !matches!(ed.edits.pieces.get(&p), Some(neopets_sim::level_edit::Piece::Point(_))) {
                        link.answer(conn, &failure(&id, format!("{p} isn't an entry point of world {}", ed.pack), "give a point piece's id (world_read), or from camera, or at [x, y, z]"));
                        continue;
                    }
                }
                ed.test_do.extend(script_lines(&ask));
                waits.push(wait(Wait::Playing, 15.0));
            }
            // The play-test panel's Editor button (the script's `editor`).
            Ask::Stop => {
                if ed.open {
                    let mut v = state_json(&ed, play, &dev, camera);
                    v["note"] = json!("the editor was open: no play-test was running");
                    link.answer(conn, &with_id(v, &id));
                } else if playtest(&ed) {
                    ed.reopen = true;
                    waits.push(wait(Wait::Editing, 15.0));
                } else {
                    link.answer(conn, &failure(&id, "no play-test is running and the editor isn't open (the user is playing)", "ask the user to open the editor (Insert, with Dev mode on)"));
                }
            }
        }
    }
    // The requests that wait, answered once done.
    let play = play.as_deref().map(|p| &p.play);
    waits.retain_mut(|w| {
        w.frames += 1;
        let done = match (&w.wait, play) {
            (_, None) => Some(failure(&w.id, "the game left play", "ask the user to start or load a game")),
            (Wait::Picked(want), Some(p)) => (w.frames >= 3).then(|| {
                if want.is_none() || ed.selected == *want {
                    with_id(state_json(&ed, p, &dev, camera), &w.id)
                } else {
                    failure(&w.id, "the editor didn't take the pick", "call live_state to see what is selected, then try again")
                }
            }),
            (Wait::Playing, Some(p)) => (playtest(&ed) && w.frames >= 3).then(|| with_id(state_json(&ed, p, &dev, camera), &w.id)),
            (Wait::Editing, Some(p)) => (ed.open && w.frames >= 2).then(|| with_id(state_json(&ed, p, &dev, camera), &w.id)),
            (Wait::Picture(f), Some(p)) => std::fs::read(f).ok().filter(|b| b.ends_with(b"IEND\xae\x42\x60\x82")).and_then(|bytes| {
                let (wd, ht) = crate::level_tools::png_size(&bytes)?;
                let _ = std::fs::remove_file(f);
                Some(json!({"id": w.id, "world": p.edit_pack(), "editor": ed.open, "playtest": playtest(&ed), "width": wd, "height": ht, "png": neopets_sim::prefab::base64(&bytes)}))
            }),
        };
        match done {
            Some(v) => {
                link.answer(w.conn, &v);
                false
            }
            None if now > w.until => {
                let what = match &w.wait {
                    Wait::Picked(_) => "the pick",
                    Wait::Playing => "the play-test to start",
                    Wait::Editing => "the editor to open",
                    Wait::Picture(f) => {
                        let _ = std::fs::remove_file(f);
                        "the picture"
                    }
                };
                link.answer(w.conn, &failure(&w.id, format!("the game waited too long for {what}"), "a menu or a movie may be in front of it: ask the user, or call live_state"));
                false
            }
            None => true,
        }
    });
}

/// The MCP server's side: one request sent to the game through its link file's port and key, and its answer (the
/// game's own error answers included, without the id); or, when the game can't be reached, why and what to do.
pub(crate) fn call(ask: &Value, wait: Duration) -> Result<Value, Value> {
    let lf = match LinkFile::read_from(&file()) {
        Ok(Ok(lf)) => lf,
        Ok(Err(e)) => return Err(json!({"error": format!("the game's live link file {} can't be read: {e}", crate::level_tools::shown(&file())), "fix": "ask the user to turn File > AI live link off and on again in the level editor"})),
        Err(_) => return Err(json!({"error": "the game isn't open with its live link on", "fix": "ask the user to open the game, open the level editor (Insert, with Dev mode on) and turn on File > AI live link; without it every other tool still works on the world files"})),
    };
    call_to(lf.port, &lf.key, ask, wait)
}

/// `call` to a port and key.
pub(crate) fn call_to(port: u16, key: &str, ask: &Value, wait: Duration) -> Result<Value, Value> {
    use std::io::BufRead;
    let gone = |e: &dyn std::fmt::Display| json!({"error": format!("the game didn't answer on its live link ({e}): it isn't running, and its link file is from an earlier run"), "fix": "ask the user to open the game; the link comes on with it while File > AI live link is on"});
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).map_err(|e| gone(&e))?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let mut reader = std::io::BufReader::new(stream.try_clone().map_err(|e| gone(&e))?);
    let mut writer = stream;
    let mut line = String::new();
    let take = |reader: &mut std::io::BufReader<TcpStream>, secs: Duration, line: &mut String| -> Result<Value, Value> {
        line.clear();
        let _ = reader.get_ref().set_read_timeout(Some(secs));
        match reader.read_line(line) {
            Ok(0) => Err(json!({"error": "the game closed the live link without an answer", "fix": "call again; if it goes on, ask the user to turn File > AI live link off and on"})),
            Ok(_) => serde_json::from_str(line.trim()).map_err(|e| json!({"error": format!("the game's answer isn't JSON: {e}"), "fix": "call again"})),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                Err(json!({"error": format!("the game didn't answer within {} seconds", secs.as_secs()), "fix": "a menu, a movie or a long load may hold it up: call live_state again in a moment"}))
            }
            Err(e) => Err(gone(&e)),
        }
    };
    writeln!(writer, "{}", json!({"key": key})).map_err(|e| gone(&e))?;
    let hi = take(&mut reader, Duration::from_secs(10), &mut line)?;
    if hi.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(json!({"error": hi.get("error").cloned().unwrap_or_else(|| json!("the game refused the connection")), "fix": "the link was turned off and on again (a new key) while this call was made: call again"}));
    }
    let mut req = ask.clone();
    req["id"] = json!(1);
    writeln!(writer, "{req}").map_err(|e| gone(&e))?;
    let mut answer = take(&mut reader, wait, &mut line)?;
    if let Value::Object(m) = &mut answer {
        m.remove("id");
    }
    Ok(answer)
}

/// `--level-live REQUEST [--out FILE.png]`: one request to the game the user has open, as the MCP server's live tools
/// send it, its answer a JSON line on standard output (exit 0), or `{"error", "fix"}` (exit 1; 2 for the command's
/// own mistakes). REQUEST is a request of the protocol (`{"do": "select", "piece": 1, "frame": true}`) or one of its
/// words alone (`state`, `picture`, `stop`, `read`, `play`); with `--out` a picture's PNG goes to FILE, its line
/// saying `file` instead of `png`.
pub(crate) fn command(rest: &[String]) -> i32 {
    let usage = "--level-live state|picture|stop|read|play, or a request such as '{\"do\": \"select\", \"piece\": 1, \"frame\": true}' (docs/LEVEL-AI.md, The live link); --out FILE.png for a picture";
    let say = |v: Value| println!("{v}");
    let mut out = None;
    let mut words = Vec::new();
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => {}
            "--out" => match it.next() {
                Some(f) => out = Some(PathBuf::from(f)),
                None => {
                    say(json!({"error": "--out needs a file", "fix": usage}));
                    return 2;
                }
            },
            w => words.push(w),
        }
    }
    let ask = match words.as_slice() {
        [w] if w.trim_start().starts_with('{') => match serde_json::from_str::<Value>(w) {
            Ok(v) if v.get("do").is_some() => v,
            _ => {
                say(json!({"error": format!("{w} isn't a request (a JSON object with \"do\")"), "fix": usage}));
                return 2;
            }
        },
        [w] if ASKS.contains(w) => json!({"do": w}),
        _ => {
            say(json!({"error": format!("--level-live needs one request, not \"{}\"", words.join(" ")), "fix": usage}));
            return 2;
        }
    };
    // Checked as the game checks it, so that a mistake is said before the game is asked.
    let mut line = ask.clone();
    line["id"] = json!(0);
    if let Err(mut e) = parse_ask(&line.to_string()) {
        if let Value::Object(m) = &mut e {
            m.remove("id");
        }
        say(e);
        return 2;
    }
    match call(&ask, Duration::from_secs(30)) {
        Ok(mut v) if v.get("error").is_none() => {
            if let (Some(path), Some(png)) = (&out, v.get("png").and_then(Value::as_str)) {
                let bytes = neopets_sim::prefab::unbase64(png).unwrap_or_default();
                if let Err(e) = std::fs::write(path, &bytes) {
                    say(json!({"error": format!("{}: {e}", crate::level_tools::shown(path)), "fix": "give --out a file in a folder that exists"}));
                    return 1;
                }
                v.as_object_mut().map(|m| m.remove("png"));
                v["file"] = json!(crate::level_tools::shown(path));
            }
            say(v);
            0
        }
        Ok(v) | Err(v) => {
            say(v);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_file_reads_back_and_refuses_what_is_not_one() {
        let lf = LinkFile { port: 50123, key: "00112233445566778899aabbccddeeff".into() };
        assert_eq!(LinkFile::parse(&lf.text()), Ok(lf.clone()));
        assert!(lf.text().starts_with("neo-rs live link 1\n"));
        assert!(LinkFile::parse("port 1\nkey 00112233445566778899aabbccddeeff\n").is_err());
        assert!(LinkFile::parse("neo-rs live link 1\nport 0\nkey 00112233445566778899aabbccddeeff\n").is_err());
        assert!(LinkFile::parse("neo-rs live link 1\nport 5\nkey short\n").is_err());
        assert!(LinkFile::parse("neo-rs live link 1\nport 5\nkey not-hex-not-hex-not-hex\n").is_err());
    }

    #[test]
    fn keys_are_random_and_checked_whole() {
        let (a, b) = (random_key().unwrap(), random_key().unwrap());
        assert_eq!(a.len(), 32);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
        assert!(same_key(&a, &a.clone()));
        assert!(!same_key(&a, &b));
        assert!(!same_key(&a, &a[..31]));
        assert!(!same_key("", &a));
        // The first line: the key, or a refusal that never gives the key back.
        let ok = hello(&json!({"key": a}).to_string(), &a).unwrap();
        assert_eq!(ok["ok"], true);
        for line in [json!({"key": b}).to_string(), json!({"key": 5}).to_string(), "{\"id\":1,\"do\":\"state\"}".into(), "key please".into(), String::new()] {
            let e = hello(&line, &a).unwrap_err();
            assert!(e["error"].as_str().unwrap().starts_with("refused"), "{e}");
            assert!(!e.to_string().contains(&a), "{e}");
        }
    }

    #[test]
    fn requests_read_into_what_they_ask() {
        let ask = |l: &str| parse_ask(l).map(|(_, a)| a);
        assert_eq!(parse_ask("{\"id\": 7, \"do\": \"state\"}"), Ok((json!(7), Ask::State)));
        assert_eq!(ask("{\"do\": \"picture\"}"), Ok(Ask::Picture));
        assert_eq!(ask("{\"do\": \"stop\"}"), Ok(Ask::Stop));
        assert_eq!(ask("{\"do\": \"select\", \"piece\": 4}"), Ok(Ask::Select { piece: Some(4), also: vec![], frame: false }));
        assert_eq!(ask("{\"do\": \"select\", \"piece\": 4, \"also\": [5, 6], \"frame\": true}"), Ok(Ask::Select { piece: Some(4), also: vec![5, 6], frame: true }));
        assert_eq!(ask("{\"do\": \"select\", \"frame\": true}"), Ok(Ask::Select { piece: None, also: vec![], frame: true }));
        assert_eq!(ask("{\"do\": \"play\"}"), Ok(Ask::Play(Start::Hero)));
        assert_eq!(ask("{\"do\": \"play\", \"from\": \"camera\"}"), Ok(Ask::Play(Start::Camera)));
        assert_eq!(ask("{\"do\": \"play\", \"point\": 2}"), Ok(Ask::Play(Start::Point(2))));
        assert_eq!(ask("{\"do\": \"play\", \"at\": [1, 0.5, -3], \"turn\": 90}"), Ok(Ask::Play(Start::At([1.0, 0.5, -3.0], 90.0))));
        assert_eq!(ask("{\"do\": \"read\", \"flags\": [300, 65535]}"), Ok(Ask::Read { flags: vec![300, 65535] }));
        assert_eq!(ask("{\"do\": \"read\"}"), Ok(Ask::Read { flags: vec![] }));
        // Part 85: a proposal just made, shown at once.
        assert_eq!(ask("{\"do\": \"proposal\"}"), Ok(Ask::Proposal));
        // What is wrong comes back with the id, the error and the fix.
        for (line, id) in [
            ("not json", Value::Null),
            ("[1, 2]", Value::Null),
            ("{\"id\": 3}", json!(3)),
            ("{\"id\": 3, \"do\": \"dance\"}", json!(3)),
            ("{\"id\": \"a\", \"do\": \"select\"}", json!("a")),
            ("{\"id\": 3, \"do\": \"select\", \"piece\": \"four\"}", json!(3)),
            ("{\"id\": 3, \"do\": \"select\", \"piece\": -1}", json!(3)),
            ("{\"id\": 3, \"do\": \"select\", \"also\": [5]}", json!(3)),
            ("{\"id\": 3, \"do\": \"select\", \"piece\": 1, \"frame\": \"yes\"}", json!(3)),
            ("{\"id\": 3, \"do\": \"play\", \"from\": \"camera\", \"point\": 2}", json!(3)),
            ("{\"id\": 3, \"do\": \"play\", \"at\": [1, 2]}", json!(3)),
            ("{\"id\": 3, \"do\": \"play\", \"from\": \"moon\"}", json!(3)),
            ("{\"id\": 3, \"do\": \"read\", \"flags\": [70000]}", json!(3)),
            ("{\"id\": 3, \"do\": \"read\", \"flags\": 300}", json!(3)),
        ] {
            let e = parse_ask(line).unwrap_err();
            assert_eq!(e["id"], id, "{line}");
            assert!(e["error"].is_string() && e["fix"].is_string(), "{line}: {e}");
        }
    }

    #[test]
    fn requests_go_to_the_editor_as_its_script_commands() {
        assert_eq!(script_lines(&Ask::Select { piece: Some(4), also: vec![5], frame: true }), ["pick 4", "pick also 5", "focus"]);
        assert_eq!(script_lines(&Ask::Select { piece: None, also: vec![], frame: true }), ["focus"]);
        assert_eq!(script_lines(&Ask::Play(Start::Hero)), ["play"]);
        assert_eq!(script_lines(&Ask::Play(Start::Camera)), ["play here"]);
        assert_eq!(script_lines(&Ask::Play(Start::Point(2))), ["play point 2"]);
        assert_eq!(script_lines(&Ask::Play(Start::At([1.0, 0.5, -3.0], 90.0))), ["play at 1 0.5 -3 90"]);
        assert!(script_lines(&Ask::State).is_empty());
    }

    #[test]
    fn the_setting_is_one_line_among_the_editors_others() {
        let old = "# mine\nfavourite model 3 4\ngrid_step 0.5\n";
        assert!(!setting_read(old));
        let on = setting_text(old, true);
        assert_eq!(on, "# mine\nfavourite model 3 4\ngrid_step 0.5\nlive_link on\n");
        assert!(setting_read(&on));
        let off = setting_text(&on, false);
        assert_eq!(off, "# mine\nfavourite model 3 4\ngrid_step 0.5\nlive_link off\n");
        assert!(!setting_read(&off));
        assert!(setting_read(&setting_text("", true)));
        assert!(!setting_read("live_linked on\n"));
    }

    /// The link and the server's call over a real connection on 127.0.0.1: the right key gets its answer, a wrong key
    /// and a request without the key are refused and closed, and a port with no game says so.
    #[test]
    fn the_command_line_says_its_own_mistakes_before_asking_the_game() {
        let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(command(&[]), 2);
        assert_eq!(command(&words(&["state", "stop"])), 2);
        assert_eq!(command(&words(&["dance"])), 2);
        assert_eq!(command(&words(&["{\"piece\": 1}"])), 2);
        assert_eq!(command(&words(&["{\"do\": \"select\"}"])), 2);
        assert_eq!(command(&words(&["{\"do\": \"read\", \"flags\": [70000]}"])), 2);
        assert_eq!(command(&words(&["picture", "--out"])), 2);
    }

    #[test]
    fn a_call_with_the_key_is_answered_and_one_without_is_refused() {
        let key = random_key().unwrap();
        let mut link = Link::open(key.clone()).unwrap();
        let port = link.port;
        let (k2, k3) = (key.clone(), random_key().unwrap());
        let calls = std::thread::spawn(move || {
            let good = call_to(port, &k2, &json!({"do": "state"}), Duration::from_secs(10));
            let wrong = call_to(port, &k3, &json!({"do": "state"}), Duration::from_secs(10));
            // No key at all: the request itself as the first line, refused, then the connection closed.
            let mut raw = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            raw.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            writeln!(raw, "{{\"id\": 1, \"do\": \"state\"}}").unwrap();
            let mut said = String::new();
            let _ = raw.read_to_string(&mut said);
            (good, wrong, said)
        });
        let start = std::time::Instant::now();
        while !calls.is_finished() && start.elapsed() < Duration::from_secs(20) {
            for (conn, line) in link.poll(start.elapsed().as_secs_f32()) {
                let (id, ask) = parse_ask(&line).unwrap();
                assert_eq!(ask, Ask::State);
                link.answer(conn, &with_id(json!({"world": 91000}), &id));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let (good, wrong, said) = calls.join().unwrap();
        assert_eq!(good, Ok(json!({"world": 91000})));
        let wrong = wrong.unwrap_err();
        assert!(wrong["error"].as_str().unwrap().contains("refused"), "{wrong}");
        let said: Value = serde_json::from_str(said.trim()).unwrap();
        assert!(said["error"].as_str().unwrap().starts_with("refused"), "{said}");
        assert!(link.conns.is_empty() || link.poll(30.0).is_empty());
        // The game gone: its port answers nothing.
        drop(link);
        let gone = call_to(port, &key, &json!({"do": "state"}), Duration::from_secs(5)).unwrap_err();
        assert!(gone["error"].as_str().unwrap().contains("isn't running"), "{gone}");
    }
}
