//! What the reader keeps, in `reader.json` in Kalima's data folder: the
//! scripts, how they are shown, and what it learned the person's words from.

use super::organize::{self, DocLine};
use crate::managers::history::HistoryManager;
use log::warn;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use tauri::{AppHandle, Manager};

/// One choice out of a few, the first being the usual one.
macro_rules! choice {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { #[default] $($(#[$vdoc])* $variant),+ }
    };
}

choice! {
    ReaderView {
        /// A few lines, the word to say marked.
        Words,
        /// One sentence at a time.
        Sentence,
        /// One word at a time, optionally with its neighbours.
        Word,
    }
}

impl ReaderView {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Words => Self::Sentence,
            Self::Sentence => Self::Word,
            Self::Word => Self::Words,
        }
    }
}

choice! {
    /// What marks the word to say, besides its brightness.
    ReaderMark { Underline, Box, None }
}

choice! {
    ReaderGlow { Soft, Strong, Off }
}

choice! {
    /// What becomes of the words already said.
    ReaderSaid { Dim, Keep, Hide }
}

choice! {
    ReaderFont { Kalima, System, Serif }
}

choice! {
    ReaderMotion { Lively, Calm, Off }
}

choice! {
    /// What moves the words along.
    ReaderPace { Voice, Steady }
}

/// How the reader looks and what it shows. Lengths are in points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct ReaderLook {
    pub text: u32,
    pub width: u32,
    /// Lines shown at once in the lines view.
    pub lines: u32,
    pub font: ReaderFont,
    pub centered: bool,
    /// The current word, in `#rrggbb`.
    pub colour: String,
    /// Unset colours follow the current word, including in older libraries.
    pub mark_colour: Option<String>,
    pub glow_colour: Option<String>,
    /// Spread of the glow relative to the type size, in percent.
    pub glow_size: u32,
    pub show_neighbours: bool,
    pub mark: ReaderMark,
    /// How thick the underline is.
    pub mark_size: u32,
    pub glow: ReaderGlow,
    pub said: ReaderSaid,
    /// The sentence being said stands out from the ones around it.
    pub focus: bool,
    /// Off the notch, how solid the card is, in percent.
    pub solid: u32,
    pub motion: ReaderMotion,
    pub show_progress: bool,
    pub show_status: bool,
    pub show_buttons: bool,
    /// The names of the script's parts.
    pub show_parts: bool,
    /// The [notes to self].
    pub show_notes: bool,
    /// Optional delivery suggestions. Never added to the spoken script.
    pub show_cues: bool,
    /// About how long there is still to talk.
    pub show_time: bool,
    /// Turned round, to be read off a sheet of glass before a camera.
    pub mirror: bool,
}

impl Default for ReaderLook {
    fn default() -> Self {
        Self {
            text: 22,
            width: 480,
            lines: 3,
            font: ReaderFont::default(),
            centered: false,
            colour: "#ff7a2e".into(),
            mark_colour: None,
            glow_colour: None,
            glow_size: 100,
            show_neighbours: false,
            mark: ReaderMark::default(),
            mark_size: 3,
            glow: ReaderGlow::default(),
            said: ReaderSaid::default(),
            focus: true,
            solid: 100,
            motion: ReaderMotion::default(),
            show_progress: true,
            show_status: true,
            show_buttons: true,
            show_parts: true,
            show_notes: true,
            show_cues: false,
            show_time: false,
            mirror: false,
        }
    }
}

impl ReaderLook {
    /// Whatever was asked for, something that can be read.
    fn sane(mut self) -> Self {
        self.text = self.text.clamp(14, 40);
        self.width = self.width.clamp(360, 720);
        self.lines = self.lines.clamp(1, 6);
        self.mark_size = self.mark_size.clamp(1, 6);
        self.solid = self.solid.clamp(50, 100);
        self.glow_size = self.glow_size.clamp(40, 160);
        let valid = |value: &String| {
            value
                .strip_prefix('#')
                .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|c| c.is_ascii_hexdigit()))
        };
        self.mark_colour = self.mark_colour.filter(valid);
        self.glow_colour = self.glow_colour.filter(valid);
        if !valid(&self.colour) {
            self.colour = Self::default().colour;
        }
        self
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct ReaderOptions {
    pub view: ReaderView,
    pub pace: ReaderPace,
    /// Words a minute at a steady pace.
    pub speed: u32,
    /// 3, 2, 1 before the words begin to move.
    pub countdown: bool,
    pub look: ReaderLook,
    /// Leave the window out of recordings and shared screens.
    pub private: bool,
    /// Listen to the other side of a call for questions.
    pub hear_call: bool,
    /// Learn how they talk from their dictations.
    pub learn: bool,
    /// Where it was put; nothing for the top of the screen.
    pub floating: Option<(f64, f64)>,
}

impl Default for ReaderOptions {
    fn default() -> Self {
        Self {
            view: ReaderView::default(),
            pace: ReaderPace::default(),
            speed: 140,
            countdown: false,
            look: ReaderLook::default(),
            private: true,
            hear_call: false,
            learn: true,
            floating: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
pub struct SavedScript {
    pub id: String,
    pub title: String,
    pub text: String,
    /// Used for answers, not read out: a CV, facts about a product.
    #[serde(default)]
    pub notes: bool,
    /// When it was last changed or read, in milliseconds.
    pub used_at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct ReaderLibrary {
    /// Last used first.
    pub scripts: Vec<SavedScript>,
    pub options: ReaderOptions,
    /// Texts they gave as their own writing.
    taught: Vec<String>,
    /// Suggested sentences they went on to say.
    said: Vec<String>,
}

/// A document read in. A PDF's lines are read by the window (`pdf`), which
/// hands them to `reader_organize`.
#[derive(Clone, Debug, Default, Serialize, Type)]
pub struct ImportedFile {
    pub title: String,
    pub text: Option<String>,
    /// The file, base64.
    pub pdf: Option<String>,
}

static LIBRARY: Mutex<Option<ReaderLibrary>> = Mutex::new(None);
const LARGEST: u64 = 60 * 1024 * 1024;
/// The longest script, in bytes: about fifteen hours of reading aloud.
const LONGEST: usize = 1_200_000;
const SAID_KEPT: usize = 80;

fn file(app: &AppHandle) -> Option<PathBuf> {
    crate::portable::app_data_dir(app)
        .ok()
        .map(|dir| dir.join("reader.json"))
}

fn read(path: &Path) -> Result<ReaderLibrary, String> {
    if !path.exists() {
        return Ok(ReaderLibrary::default());
    }
    let text = std::fs::read(path).map_err(|e| e.to_string())?;
    match serde_json::from_slice::<ReaderLibrary>(&text) {
        Ok(mut library) => {
            library.options.look = library.options.look.sane();
            Ok(library)
        }
        Err(e) => {
            // Kept aside: writing over it would lose their scripts.
            let time = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let kept = path.with_extension(format!("unreadable-{time}.json"));
            warn!(
                "reader.json could not be read (line {}, column {})",
                e.line(),
                e.column()
            );
            std::fs::rename(path, kept).map_err(|e| e.to_string())?;
            Ok(ReaderLibrary::default())
        }
    }
}

fn write(path: &Path, library: &ReaderLibrary) -> Result<(), String> {
    use std::io::Write;
    let text = serde_json::to_vec_pretty(library).map_err(|e| e.to_string())?;
    let part = path.with_extension("part");
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    file.write_all(&text).map_err(|e| e.to_string())?;
    // On the disk before it takes the old one's place.
    file.sync_all().map_err(|e| e.to_string())?;
    std::fs::rename(&part, path).map_err(|e| e.to_string())
}

/// Runs `f` on the library. An error means it was not read, or not saved.
fn try_with<T>(
    app: &AppHandle,
    save: bool,
    f: impl FnOnce(&mut ReaderLibrary) -> T,
) -> Result<T, String> {
    let mut guard = LIBRARY.lock().unwrap_or_else(PoisonError::into_inner);
    let path = file(app).ok_or("no data folder")?;
    if guard.is_none() {
        *guard = Some(read(&path)?);
    }
    let library = guard.get_or_insert_with(ReaderLibrary::default);
    // Don't let a failed save leak into the next successful settings write.
    let out = f(library);
    if save {
        if let Err(error) = write(&path, library) {
            *guard = None;
            return Err(error);
        }
    }
    Ok(out)
}

/// As `try_with`, where there is nobody to tell.
fn with<T: Default>(app: &AppHandle, save: bool, f: impl FnOnce(&mut ReaderLibrary) -> T) -> T {
    try_with(app, save, f).unwrap_or_else(|e| {
        warn!("reader.json: {e}");
        T::default()
    })
}

pub(super) fn options(app: &AppHandle) -> ReaderOptions {
    with(app, false, |l| l.options.clone())
}

/// Changes how it reads and looks, at once. A slider sends many of these, so
/// the file is written a moment later, off this thread.
pub(super) fn change_options(app: &AppHandle, f: impl FnOnce(&mut ReaderOptions)) {
    with(app, false, |l| {
        f(&mut l.options);
        l.options.look = std::mem::take(&mut l.options.look).sane();
        l.options.speed = l.options.speed.clamp(60, 260);
    });
    if SAVE_WAITING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SAVE_AFTER);
        save_waiting(&app);
    });
}

/// Writes what a change of the options left to be written.
pub(super) fn save_waiting(app: &AppHandle) {
    // Cleared before it is read, so that a change from here on is saved too.
    if SAVE_WAITING.swap(false, Ordering::SeqCst) {
        save_now(app);
    }
}

pub(super) fn save_now(app: &AppHandle) {
    with(app, true, |_| ());
}

static SAVE_WAITING: AtomicBool = AtomicBool::new(false);
const SAVE_AFTER: std::time::Duration = std::time::Duration::from_millis(400);

/// The script to read out last used.
pub(super) fn latest(app: &AppHandle) -> Option<String> {
    with(app, false, |l| {
        l.scripts
            .iter()
            .find(|s| !s.notes && !s.text.trim().is_empty())
            .map(|s| s.id.clone())
    })
}

fn first(library: &mut ReaderLibrary, at: usize) -> SavedScript {
    let mut script = library.scripts.remove(at);
    script.used_at = chrono::Utc::now().timestamp_millis();
    library.scripts.insert(0, script.clone());
    script
}

/// A script that is about to be read.
pub(super) fn opened(app: &AppHandle, id: &str) -> Option<SavedScript> {
    let script = with(app, false, |l| {
        let at = l.scripts.iter().position(|s| s.id == id)?;
        Some(first(l, at))
    });
    // When it was last read isn't worth keeping someone from reading it.
    save_now(app);
    script
}

/// Only explicitly supplied facts, never scripts or voice samples.
pub(super) fn notes(app: &AppHandle) -> String {
    with(app, false, |l| {
        l.scripts
            .iter()
            .filter(|s| s.notes)
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n")
    })
}

/// Everything there is to learn their words from, oldest first.
pub(super) fn samples(app: &AppHandle) -> Vec<String> {
    let (learn, taught, said) = with(app, false, |l| {
        (l.options.learn, l.taught.clone(), l.said.clone())
    });
    let mut out = Vec::new();
    if learn {
        if let Some(history) = app.try_state::<Arc<HistoryManager>>() {
            let page = tauri::async_runtime::block_on(history.get_history_entries(None, Some(100)));
            if let Ok(page) = page {
                out.extend(
                    page.entries
                        .iter()
                        .rev()
                        // A file's words may be anyone's; an edit is an order.
                        .filter(|e| e.source_name.is_none() && !e.is_voice_edit())
                        .map(|e| e.said_text().to_string()),
                );
            }
        }
    }
    out.extend(taught);
    out.extend(said);
    out
}

pub(super) fn learn_said(app: &AppHandle, sentences: Vec<String>) {
    with(app, true, |l| {
        if l.options.learn {
            l.said.extend(sentences);
            let over = l.said.len().saturating_sub(SAID_KEPT);
            l.said.drain(..over);
        }
    });
}

pub(super) fn teach(app: &AppHandle, text: String) -> Result<(), String> {
    if text.trim().is_empty() {
        return Ok(());
    }
    let text = fits(text)?;
    try_with(app, true, |l| l.taught.push(text))
}

pub(super) fn forget(app: &AppHandle) {
    with(app, true, |l| {
        l.taught.clear();
        l.said.clear();
    });
}

#[tauri::command]
#[specta::specta]
pub fn reader_library(app: AppHandle) -> ReaderLibrary {
    with(&app, false, |l| l.clone())
}

/// Saves a script; without an `id` it is a new one.
#[tauri::command]
#[specta::specta]
pub fn reader_save(
    app: AppHandle,
    id: Option<String>,
    title: String,
    text: String,
    notes: bool,
) -> Result<SavedScript, String> {
    let text = fits(text)?;
    try_with(&app, true, |l| {
        let at = id.and_then(|id| l.scripts.iter().position(|s| s.id == id));
        let at = at.unwrap_or_else(|| {
            let id = chrono::Local::now().format("%Y%m%d-%H%M%S-%3f").to_string();
            l.scripts.insert(
                0,
                SavedScript {
                    id,
                    title: String::new(),
                    text: String::new(),
                    notes,
                    used_at: 0,
                },
            );
            0
        });
        let script = &mut l.scripts[at];
        script.title = title;
        script.text = text;
        script.notes = notes;
        first(l, at)
    })
}

#[tauri::command]
#[specta::specta]
pub fn reader_delete(app: AppHandle, id: String) -> Result<(), String> {
    try_with(&app, true, |l| l.scripts.retain(|s| s.id != id))
}

/// Reads a text, Word, PowerPoint or PDF file, organized into a script. The
/// error is one of `too_big`, `unsupported`, `protected` and `unreadable`.
#[tauri::command(async)]
#[specta::specta]
pub fn reader_import(path: String) -> Result<ImportedFile, String> {
    use base64::Engine;
    let path = PathBuf::from(path);
    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().replace('_', " "))
        .unwrap_or_default();
    let kind = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let text = match kind.as_str() {
        "pdf" => {
            return Ok(ImportedFile {
                title,
                pdf: Some(base64::engine::general_purpose::STANDARD.encode(bytes_of(&path)?)),
                text: None,
            })
        }
        "docx" | "pptx" => {
            let bytes = bytes_of(&path)?;
            // Office wraps password-protected OOXML in a compound document.
            if bytes.starts_with(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1])
                && bytes
                    .windows(28)
                    .any(|w| w == b"E\0n\0c\0r\0y\0p\0t\0i\0o\0n\0I\0n\0f\0o\0")
            {
                return Err("protected".into());
            }
            let read = match kind.as_str() {
                "pptx" => organize::from_pptx(&bytes),
                _ => organize::from_docx(&bytes),
            };
            read.map_err(|e| match e.as_str() {
                TOO_BIG => e,
                _ => unreadable(e),
            })?
        }
        "txt" | "md" | "markdown" | "text" => reader_tidy(decode(&bytes_of(&path)?))?,
        #[cfg(target_os = "macos")]
        "doc" | "rtf" | "odt" => reader_tidy(textutil(&kind, bytes_of(&path)?)?)?,
        _ => return Err("unsupported".into()),
    };
    Ok(ImportedFile {
        title,
        text: Some(fits(text)?),
        pdf: None,
    })
}

const TOO_BIG: &str = "too_big";

/// Which file it was stays out of the log.
fn unreadable(e: impl std::fmt::Display) -> String {
    warn!("Script import: {e}");
    "unreadable".into()
}

fn fits(text: String) -> Result<String, String> {
    if text.len() > LONGEST {
        return Err(TOO_BIG.into());
    }
    Ok(text)
}

fn bytes_of(path: &Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    // Asked before opening, which waits forever on a pipe.
    if !std::fs::metadata(path).map_err(unreadable)?.is_file() {
        return Err(unreadable("not a file"));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(unreadable)?
        .take(LARGEST + 1)
        .read_to_end(&mut bytes)
        .map_err(unreadable)?;
    if bytes.len() as u64 > LARGEST {
        return Err(TOO_BIG.into());
    }
    Ok(bytes)
}

/// Older kinds of document, read by the tool macOS has for them. Told which
/// kind it is: left to guess, it would read a web page and may load its parts.
#[cfg(target_os = "macos")]
fn textutil(kind: &str, bytes: Vec<u8>) -> Result<String, String> {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};
    use std::time::Duration;

    const PATIENCE: Duration = Duration::from_secs(20);
    let mut child = Command::new("/usr/bin/textutil")
        .args(["-convert", "txt", "-noload", "-format", kind])
        .args(["-stdin", "-stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(unreadable)?;
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(unreadable("no pipes"));
    };
    std::thread::spawn(move || input.write_all(&bytes));
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut text = Vec::new();
        let read = output.take(LONGEST as u64 + 1).read_to_end(&mut text);
        let _ = tx.send(read.map(|_| text));
    });
    let text = rx.recv_timeout(PATIENCE);
    // Done or not: it has said all it is going to be asked for.
    let whole = matches!(&text, Ok(Ok(t)) if t.len() <= LONGEST);
    if !whole {
        let _ = child.kill();
    }
    let status = child.wait().map_err(unreadable)?;
    let text = text.map_err(unreadable)?.map_err(unreadable)?;
    if !whole {
        return Err(TOO_BIG.into());
    }
    if !status.success() {
        return Err(unreadable("textutil failed"));
    }
    Ok(String::from_utf8_lossy(&text).into_owned())
}

/// What Windows-1252 has at 0x80 to 0x9F. The rest of it is Latin-1.
const WESTERN: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

/// UTF-8, or what Notepad writes: UTF-16 with its mark, or Windows-1252.
fn decode(bytes: &[u8]) -> String {
    let wide = |pair: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| pair([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, ..] => wide(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => wide(u16::from_be_bytes),
        _ => {
            let text = String::from_utf8_lossy(bytes);
            let broken = text.matches('\u{FFFD}').count();
            let fine = text.chars().filter(|c| !c.is_ascii()).count() - broken;
            // One bad byte in good UTF-8 doesn't make it something else.
            if broken <= fine {
                return text.into_owned();
            }
            bytes
                .iter()
                .map(|&b| match b {
                    0x80..=0x9F => WESTERN[usize::from(b - 0x80)],
                    _ => char::from(b),
                })
                .collect()
        }
    }
}

/// A document's lines, page by page, as a script.
#[tauri::command(async)]
#[specta::specta]
pub fn reader_organize(pages: Vec<Vec<DocLine>>) -> Result<String, String> {
    let bytes: usize = pages.iter().flatten().map(|l| l.text.len()).sum();
    if bytes > LONGEST {
        return Err(TOO_BIG.into());
    }
    fits(organize::organize(pages))
}

/// Text that was pasted or typed, as a script.
#[tauri::command(async)]
#[specta::specta]
pub fn reader_tidy(text: String) -> Result<String, String> {
    fits(organize::from_text(&fits(text)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notepad_files_are_read() {
        assert_eq!(decode(&[0xFF, 0xFE, b'H', 0, b'i', 0]), "Hi");
        assert_eq!(decode("مرحبا".as_bytes()), "مرحبا");
        assert_eq!(decode(b"\x95 \xA35 \x96 caf\xE9"), "• £5 – café");
        // Cut off in the middle of a letter.
        let cut = "مرحبا".as_bytes();
        assert!(decode(&cut[..cut.len() - 1]).starts_with("مرحب"));
    }

    #[test]
    fn a_script_is_hidden_from_recordings_until_someone_changes_it() {
        assert!(ReaderOptions::default().private);
        let old: ReaderLibrary =
            serde_json::from_str(r#"{"options":{"view":"sentence"}}"#).unwrap();
        assert!(old.options.private);
        assert!(!old.options.look.show_cues);
        assert_eq!(old.options.view, ReaderView::Sentence);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_rich_text_file_is_imported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("talk.rtf");
        std::fs::write(&path, r"{\rtf1\ansi Hello there everyone.}").unwrap();
        let file = reader_import(path.display().to_string()).unwrap();
        assert_eq!(file.text.as_deref(), Some("Hello there everyone."));
    }

    #[test]
    fn an_unreadable_library_is_kept_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("reader.json");
        std::fs::write(&path, "{ half a fi").unwrap();
        assert!(read(&path).unwrap().scripts.is_empty());
        let kept = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        assert_eq!(std::fs::read_to_string(kept.path()).unwrap(), "{ half a fi");
        write(&path, &ReaderLibrary::default()).unwrap();
        assert!(read(&path).is_ok());
    }

    #[test]
    fn word_effects_follow_older_colours_and_round_trip_independently() {
        let mut look: ReaderLook = serde_json::from_str(r##"{"colour":"#123abc"}"##).unwrap();
        assert_eq!(look.glow_size, 100);
        assert!(look.glow_colour.is_none() && look.mark_colour.is_none());
        look.glow_colour = Some("#4433AA".into());
        look.mark_colour = Some("#ffd010".into());
        look.glow_size = 65;
        look.show_neighbours = true;
        let saved = serde_json::to_string(&look).unwrap();
        assert_eq!(
            serde_json::from_str::<ReaderLook>(&saved).unwrap().sane(),
            look
        );
    }

    #[test]
    fn a_look_nobody_could_read_is_put_right() {
        let look = ReaderLook {
            text: 0,
            width: 9000,
            solid: 0,
            colour: "red; }".into(),
            mark_colour: Some("#ffffff;".into()),
            glow_colour: Some("invalid".into()),
            glow_size: 999,
            ..Default::default()
        }
        .sane();
        assert_eq!((look.text, look.width, look.solid), (14, 720, 50));
        assert_eq!(look.colour, ReaderLook::default().colour);
        assert!(look.mark_colour.is_none() && look.glow_colour.is_none());
        assert_eq!(look.glow_size, 160);
        assert_eq!(ReaderLook::default().sane(), ReaderLook::default());
    }

    #[test]
    fn a_text_file_is_imported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("my_talk.txt");
        std::fs::write(&path, "Hello there everyone.").unwrap();
        let file = reader_import(path.display().to_string()).unwrap();
        assert_eq!(file.title, "my talk");
        assert_eq!(file.text.as_deref(), Some("Hello there everyone."));
        let link = dir.path().join("endless.txt");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/dev/zero", &link).unwrap();
            assert!(reader_import(link.display().to_string()).is_err());
        }
        std::fs::write(&path, "word ".repeat(LONGEST / 4)).unwrap();
        assert_eq!(
            reader_import(path.display().to_string()).unwrap_err(),
            TOO_BIG
        );
        let odd = dir.path().join("x.zip");
        std::fs::write(&odd, "x").unwrap();
        assert_eq!(
            reader_import(odd.display().to_string()).unwrap_err(),
            "unsupported"
        );
    }

    #[test]
    fn a_presentation_is_imported_and_one_with_macros_is_not() {
        let dir = tempfile::tempdir().unwrap();
        let import = |name: &str, bytes: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            reader_import(path.display().to_string())
        };
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, xml) in [
            (
                "ppt/presentation.xml",
                r#"<p:presentation><p:sldId r:id="a"/></p:presentation>"#,
            ),
            (
                "ppt/_rels/presentation.xml.rels",
                r#"<Relationships><Relationship Id="a" Type="x/slide" Target="slide1.xml"/></Relationships>"#,
            ),
            (
                "ppt/slide1.xml",
                "<p:sld><p:sp><a:p><a:r><a:t>Hello.</a:t></a:r></a:p></p:sp></p:sld>",
            ),
        ] {
            zip.start_file::<_, ()>(name, Default::default()).unwrap();
            std::io::Write::write_all(&mut zip, xml.as_bytes()).unwrap();
        }
        let deck = zip.finish().unwrap().into_inner();
        let file = import("My_talk.PPTX", &deck).unwrap();
        assert_eq!(file.title, "My talk");
        assert_eq!(file.text.as_deref(), Some("# 1\n\nHello."));
        for macros in ["talk.pptm", "talk.ppt", "talk.ppsm"] {
            assert_eq!(import(macros, &deck).unwrap_err(), "unsupported");
        }
        assert_eq!(import("half.pptx", &deck[..90]).unwrap_err(), "unreadable");
        let mut old = vec![0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
        assert_eq!(import("old.pptx", &old).unwrap_err(), "unreadable");
        old.extend(
            "EncryptedPackage EncryptionInfo"
                .bytes()
                .flat_map(|b| [b, 0]),
        );
        assert_eq!(import("locked.pptx", &old).unwrap_err(), "protected");
    }
}
