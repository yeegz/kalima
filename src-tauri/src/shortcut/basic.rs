//! Shortcuts without an event tap (macOS 27.3 and later).
//!
//! handy-keys needs access to every app (see `input_access`). Without it, its
//! shortcuts go through the system's own hotkeys, which need no permission but
//! can't do fn, a modifier on its own or a mouse button. The two shortcuts that
//! start a dictation get other keys then. The saved shortcuts never change, so
//! fn works again the moment it may.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::AppHandle;

use super::tauri_impl;
use crate::secure_input::system_hotkey;
use crate::settings::{get_settings, ShortcutBinding};
use crate::transcription_coordinator::HANDS_FREE_BINDING;

static ON: AtomicBool = AtomicBool::new(false);

/// What is registered, by shortcut id: the keys can differ from the saved ones.
static REGISTERED: Mutex<Option<HashMap<String, ShortcutBinding>>> = Mutex::new(None);

/// The shortcuts that get other keys, most important first.
const NEEDS_KEYS: [&str; 2] = ["transcribe", HANDS_FREE_BINDING];
/// ⌥Space, then ⌥⇧Space, then ⌃⌥⇧Space: free on a Mac as it comes.
const OTHER_KEYS: [&str; 3] = [
    "option+space",
    "option+shift+space",
    "ctrl+option+shift+space",
];

pub fn on() -> bool {
    ON.load(Ordering::SeqCst)
}

pub fn set(on: bool) {
    ON.store(on, Ordering::SeqCst);
}

fn registered() -> MutexGuard<'static, Option<HashMap<String, ShortcutBinding>>> {
    REGISTERED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The keys that do the job of shortcuts the system's hotkeys can't, by id;
/// never keys another shortcut already has.
pub fn stand_ins(bindings: &HashMap<String, ShortcutBinding>) -> HashMap<String, String> {
    let set = |b: &&ShortcutBinding| !b.current_binding.trim().is_empty();
    let mut taken: Vec<String> = bindings
        .values()
        .filter(set)
        .filter_map(system_hotkey)
        .map(|b| b.current_binding)
        .collect();
    let mut out = HashMap::new();
    for id in NEEDS_KEYS {
        let Some(binding) = bindings.get(id).filter(set) else {
            continue;
        };
        if system_hotkey(binding).is_some() {
            continue;
        }
        let free = OTHER_KEYS.iter().find_map(|keys| {
            let named = system_hotkey(&with_keys(binding, keys))?.current_binding;
            (!taken.contains(&named)).then_some(named)
        });
        if let Some(keys) = free {
            taken.push(keys.clone());
            out.insert(id.to_string(), keys);
        }
    }
    out
}

fn with_keys(binding: &ShortcutBinding, keys: &str) -> ShortcutBinding {
    ShortcutBinding {
        current_binding: keys.to_string(),
        ..binding.clone()
    }
}

/// `binding` with keys the system's hotkeys can register.
fn usable(
    bindings: &HashMap<String, ShortcutBinding>,
    binding: &ShortcutBinding,
) -> Option<ShortcutBinding> {
    system_hotkey(binding).or_else(|| {
        let keys = stand_ins(bindings).remove(&binding.id)?;
        Some(with_keys(binding, &keys))
    })
}

/// The keys that start a dictation now.
pub fn talk_keys(bindings: &HashMap<String, ShortcutBinding>) -> Option<String> {
    let talk = bindings.get(NEEDS_KEYS[0])?;
    usable(bindings, talk).map(|b| b.current_binding)
}

pub fn register(app: &AppHandle, binding: ShortcutBinding) -> Result<(), String> {
    let keys = usable(&get_settings(app).bindings, &binding)
        .ok_or_else(|| format!("'{}' needs control of every app", binding.current_binding))?;
    tauri_impl::register_shortcut(app, keys.clone())?;
    registered()
        .get_or_insert_with(HashMap::new)
        .insert(binding.id, keys);
    Ok(())
}

pub fn unregister(app: &AppHandle, binding: ShortcutBinding) -> Result<(), String> {
    // Not held while the plugin works: it waits for the main thread.
    let keys = registered().as_mut().and_then(|r| r.remove(&binding.id));
    match keys {
        Some(keys) => tauri_impl::unregister_shortcut(app, keys),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::get_default_settings;

    fn defaults_with(changes: &[(&str, &str)]) -> HashMap<String, ShortcutBinding> {
        let mut bindings = get_default_settings().bindings;
        for (id, keys) in changes {
            bindings
                .get_mut(*id)
                .expect("a default shortcut")
                .current_binding = keys.to_string();
        }
        bindings
    }

    #[test]
    fn fn_gets_keys_the_system_can_register() {
        let bindings = defaults_with(&[]);
        let other = stand_ins(&bindings);
        assert_eq!(other.len(), 2, "{other:?}");
        assert_eq!(talk_keys(&bindings).as_ref(), other.get("transcribe"));
        for keys in other.values() {
            assert_eq!(tauri_impl::validate_shortcut(keys), Ok(()), "{keys}");
        }
        assert_ne!(other["transcribe"], other[HANDS_FREE_BINDING]);
    }

    #[test]
    fn every_other_default_works_as_it_is() {
        let bindings = defaults_with(&[]);
        for (id, binding) in &bindings {
            if NEEDS_KEYS.contains(&id.as_str()) || binding.current_binding.is_empty() {
                continue;
            }
            assert!(system_hotkey(binding).is_some(), "{id}");
        }
    }

    #[test]
    fn keys_of_another_shortcut_are_never_taken() {
        let bindings = defaults_with(&[("paste_last", "option+space")]);
        let other = stand_ins(&bindings);
        let taken = system_hotkey(&bindings["paste_last"])
            .unwrap()
            .current_binding;
        assert!(other.values().all(|keys| *keys != taken), "{other:?}");
        assert_eq!(other.len(), 2);
    }

    #[test]
    fn keys_that_work_stay_and_a_lone_modifier_gets_others() {
        let plain = defaults_with(&[("transcribe", "ctrl+d"), (HANDS_FREE_BINDING, "")]);
        assert!(stand_ins(&plain).is_empty());
        let lone = defaults_with(&[("transcribe", "command_right")]);
        assert!(stand_ins(&lone).contains_key("transcribe"));
    }
}
