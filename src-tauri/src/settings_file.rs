//! Keeps the settings through a crash or a full disk.
//!
//! The store plugin empties its file before it writes it, and starts empty
//! when it can't read one, so a save that was cut short used to end as the
//! default settings. Now every save goes in full to a copy beside the file
//! first. A file that can't be read is replaced by that copy; without one it
//! is moved aside and the person is told.

use crate::notices::{self, Notice, NoticeCode, NoticeSource};
use crate::settings::SETTINGS_STORE_PATH;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
use tauri::{AppHandle, Wry};
use tauri_plugin_store::{Store, StoreBuilder};

type Stored = HashMap<String, serde_json::Value>;

/// A command without a window reads the settings and never writes them: what
/// it finds missing (a model in this shell's `HF_HOME`, say) and what it was
/// asked to use for one run is not the app's.
pub static READ_ONLY: AtomicBool = AtomicBool::new(false);

/// Where settings are saved. Unset while they must not be: in a command
/// without a window, or over a damaged file that couldn't be moved aside.
static SAVES_TO: OnceLock<(AppHandle, PathBuf)> = OnceLock::new();
/// The damaged file, kept aside, that the person hasn't been told about.
static LOST: Mutex<Option<PathBuf>> = Mutex::new(None);
static SAVE_FAILED: AtomicBool = AtomicBool::new(false);

/// What was at the settings file's place when Kalima started.
#[derive(Debug, PartialEq)]
enum Found {
    /// Settings, or nothing yet.
    Fine,
    /// A file that can't be read, and the copy of its last save.
    Copy(Stored),
    /// A file that can't be read and has no copy.
    Damaged,
}

pub fn open(app: &AppHandle) -> Arc<Store<Wry>> {
    let store = || {
        StoreBuilder::new(app, crate::portable::store_path(SETTINGS_STORE_PATH))
            .serialize(copy_first)
            .build()
            .expect("Failed to initialize store")
    };
    static FIRST: Once = Once::new();
    FIRST.call_once(|| {
        let Ok(path) = crate::portable::resolve_app_data(app, SETTINGS_STORE_PATH) else {
            return;
        };
        let read_only = READ_ONLY.load(Ordering::Relaxed);
        let found = look_at(&path);
        let mut may_save = !read_only;
        if matches!(found, Found::Copy(_)) && !read_only {
            // Somebody may have edited it by hand. An empty one says nothing.
            if std::fs::metadata(&path).is_ok_and(|file| file.len() > 0) {
                let _ = std::fs::copy(&path, aside(&path));
            }
        }
        if found == Found::Damaged && !read_only {
            match move_aside(&path) {
                Ok(kept) => {
                    log::error!("The settings file is damaged: kept as {}", kept.display());
                    *LOST.lock().unwrap_or_else(|e| e.into_inner()) = Some(kept);
                }
                Err(e) => {
                    log::error!("The settings file is damaged and can't be moved: {e}");
                    may_save = false;
                    SAVE_FAILED.store(true, Ordering::Relaxed);
                }
            }
        }
        if may_save {
            let _ = SAVES_TO.set((app.clone(), path.clone()));
        }
        let store = store();
        if let Found::Copy(settings) = found {
            log::warn!("The settings file is damaged: using the copy of the last save");
            for (key, value) in settings {
                store.set(key, value);
            }
        }
    });
    store()
}

/// Tells the person what happened to their settings before there was a window
/// to say it in.
pub fn tell(app: &AppHandle) {
    let lost = LOST.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(kept) = lost {
        let notice = Notice::new(NoticeCode::SettingsLost, NoticeSource::Settings);
        notices::raise(app, notice.with_detail(kept.display().to_string()));
    } else if SAVE_FAILED.load(Ordering::Relaxed) {
        raise_not_saved(app);
    }
}

fn raise_not_saved(app: &AppHandle) {
    notices::raise(
        app,
        Notice::new(NoticeCode::SettingsNotSaved, NoticeSource::Settings),
    );
}

/// The store's own serializer, run before it empties the file: an error here
/// leaves the file as it was.
fn copy_first(settings: &Stored) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let bytes = serde_json::to_vec_pretty(settings)?;
    let Some((app, path)) = SAVES_TO.get() else {
        return Err("the settings are not saved in this run".into());
    };
    let copied = write_copy(path, &bytes);
    let failed = copied.is_err();
    if let Err(e) = &copied {
        log::error!("Couldn't save the settings: {e}");
    }
    if SAVE_FAILED.swap(failed, Ordering::Relaxed) != failed {
        // The store is locked here, and a notice reads the settings.
        let app = app.clone();
        std::thread::spawn(move || {
            if failed {
                raise_not_saved(&app);
            } else {
                let code = Some(NoticeCode::SettingsNotSaved);
                notices::clear_matching(&app, NoticeSource::Settings, code);
            }
        });
    }
    copied?;
    Ok(bytes)
}

fn look_at(path: &Path) -> Found {
    let whole = |bytes: &[u8]| {
        serde_json::from_slice::<Stored>(bytes)
            .ok()
            .filter(|stored| stored.get("settings").is_some_and(|s| s.is_object()))
    };
    match std::fs::read(path) {
        // Never saved, or deleted to start over.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Found::Fine,
        Ok(bytes) if whole(&bytes).is_some() => return Found::Fine,
        _ => {}
    }
    match std::fs::read(beside(path, "bak")) {
        Ok(copy) => whole(&copy).map_or(Found::Damaged, Found::Copy),
        Err(_) => Found::Damaged,
    }
}

fn aside(path: &Path) -> PathBuf {
    let now = chrono::Utc::now().timestamp();
    path.with_extension(format!("damaged-{now}.json"))
}

fn move_aside(path: &Path) -> std::io::Result<PathBuf> {
    let kept = aside(path);
    std::fs::rename(path, &kept)?;
    Ok(kept)
}

/// Writes the copy, whole or not at all.
fn write_copy(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = beside(path, "part");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        // It has the keys of online providers in it.
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
        .open(&part)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&part);
        })?;
    // Without the newer copy the file itself can still be written.
    if let Err(e) = std::fs::rename(&part, beside(path, "bak")) {
        log::warn!("Couldn't replace the copy of the settings: {e}");
        let _ = std::fs::remove_file(&part);
    }
    Ok(())
}

/// `settings_store.json.bak` for `settings_store.json`.
fn beside(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(ending);
    name.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED: &str = r#"{"settings":{"history_limit":7}}"#;

    fn stored(json: &str) -> Stored {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn a_first_start_and_a_good_file_are_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SETTINGS_STORE_PATH);
        assert_eq!(look_at(&path), Found::Fine, "none yet");
        // Deleting the settings starts over, whatever copy is left.
        write_copy(&path, SAVED.as_bytes()).unwrap();
        assert_eq!(look_at(&path), Found::Fine, "deleted");
        // Written by a version that made no copies.
        std::fs::write(&path, SAVED).unwrap();
        assert_eq!(look_at(&path), Found::Fine);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), SAVED);
    }

    #[test]
    fn a_save_that_was_cut_short_comes_back_from_its_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SETTINGS_STORE_PATH);
        write_copy(&path, SAVED.as_bytes()).unwrap();
        for cut_short in ["", r#"{"settings":{"history_li"#, "\0\0\0\0", "{}"] {
            std::fs::write(&path, cut_short).unwrap();
            assert_eq!(look_at(&path), Found::Copy(stored(SAVED)), "{cut_short:?}");
        }
    }

    #[test]
    fn a_damaged_file_without_a_copy_is_moved_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SETTINGS_STORE_PATH);
        let cut_short = r#"{"settings":{"dictionary":["Kali"#;
        std::fs::write(&path, cut_short).unwrap();
        std::fs::write(beside(&path, "bak"), "also dam").unwrap();
        assert_eq!(look_at(&path), Found::Damaged);
        let kept = move_aside(&path).unwrap();
        assert_eq!(std::fs::read_to_string(kept).unwrap(), cut_short);
        assert_eq!(look_at(&path), Found::Fine);
    }

    #[test]
    fn a_copy_that_cannot_be_written_leaves_the_last_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SETTINGS_STORE_PATH);
        write_copy(&path, SAVED.as_bytes()).unwrap();
        // Something in the way, as a full disk would be.
        std::fs::create_dir(beside(&path, "part")).unwrap();
        assert!(write_copy(&path, b"{}").is_err());
        let copy = std::fs::read_to_string(beside(&path, "bak")).unwrap();
        assert_eq!(copy, SAVED);
    }

    #[test]
    fn nothing_is_saved_in_a_run_that_may_not_save() {
        assert!(copy_first(&stored(SAVED)).is_err());
    }
}
