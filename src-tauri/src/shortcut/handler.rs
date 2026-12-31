//! Shared shortcut event handling logic
//!
//! This module contains the common logic for handling shortcut events,
//! used by both the Tauri and handy-keys implementations.

use log::warn;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

use crate::actions::ACTION_MAP;
use crate::managers::audio::AudioRecordingManager;
use crate::settings::get_settings;
use crate::transcription_coordinator::is_transcribe_binding;
use crate::TranscriptionCoordinator;

/// Handle a shortcut event from either implementation.
///
/// This function contains the shared logic for:
/// - Looking up the action in ACTION_MAP
/// - Handling the cancel binding (only fires when recording or working on a slow take)
/// - Routing transcribe bindings to the coordinator, which applies the
///   configured activation mode (toggle / push-to-talk / hold-or-toggle)
///
/// # Arguments
/// * `app` - The Tauri app handle
/// * `binding_id` - The ID of the binding (e.g., "transcribe", "cancel")
/// * `hotkey_string` - The string representation of the hotkey
/// * `is_pressed` - Whether this is a key press (true) or release (false)
pub fn handle_shortcut_event(
    app: &AppHandle,
    binding_id: &str,
    hotkey_string: &str,
    is_pressed: bool,
) {
    let settings = get_settings(app);

    // Transcribe bindings are handled by the coordinator.
    if is_transcribe_binding(binding_id) {
        if let Some(coordinator) = app.try_state::<TranscriptionCoordinator>() {
            // Hands-free always toggles: one press starts, the next stops.
            let mode = if binding_id == crate::transcription_coordinator::HANDS_FREE_BINDING {
                crate::settings::ShortcutActivation::Toggle
            } else {
                settings.shortcut_activation
            };
            coordinator.send_input(
                binding_id,
                hotkey_string,
                is_pressed,
                mode,
                std::time::Duration::from_millis(settings.hold_threshold_ms),
            );
        } else {
            warn!("TranscriptionCoordinator is not initialized");
        }
        return;
    }

    // The pill's writing-style keys, registered only while recording.
    if let Some(rest) = binding_id.strip_prefix(super::STYLE_BINDING_PREFIX) {
        if is_pressed {
            match rest.split('_').next().unwrap_or("") {
                super::STYLE_NEXT => super::step_style(app, 1),
                super::STYLE_PREV => super::step_style(app, -1),
                super::STYLE_MENU => super::toggle_style_menu(app),
                n => {
                    if let Ok(index) = n.parse() {
                        super::apply_style_key(app, index);
                    }
                }
            }
        }
        return;
    }

    if let Some(rest) = binding_id.strip_prefix(crate::reader::KEY_PREFIX) {
        if is_pressed {
            crate::reader::on_key(app, rest);
        }
        return;
    }

    let Some(action) = ACTION_MAP.get(binding_id) else {
        warn!(
            "No action defined in ACTION_MAP for shortcut ID '{}'. Shortcut: '{}', Pressed: {}",
            binding_id, hotkey_string, is_pressed
        );
        return;
    };

    // Cancel binding: only fires on a press while recording, or while a slow
    // take is being worked on (the only time then that it is registered).
    if binding_id == "cancel" {
        let audio_manager = app.state::<Arc<AudioRecordingManager>>();
        if is_pressed && (audio_manager.is_recording() || crate::actions::job_running()) {
            action.start(app, binding_id, hotkey_string);
        }
        return;
    }

    // Remaining bindings (e.g. "test") use simple start/stop on press/release.
    if is_pressed {
        action.start(app, binding_id, hotkey_string);
    } else {
        action.stop(app, binding_id, hotkey_string);
    }
}
