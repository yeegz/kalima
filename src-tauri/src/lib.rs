mod actions;
mod app_catalog;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod apple_intelligence;
mod audio_feedback;
pub mod audio_toolkit;
mod autostart;
mod caret;
mod catalog;
mod chinese_script;
mod clauses;
pub mod cli;
mod clipboard;
mod commands;
mod context_words;
mod dictionary;
pub mod engine_supervisor;
mod favicon;
mod frontmost;
mod helpers;
mod home;
mod input;
mod input_access;
mod kalima_settings;
mod kalima_shortcuts;
mod kalima_styles;
mod keyboard_languages;
mod language_detection;
mod language_routing;
mod languages;
mod llm_client;
mod local_llm;
mod managers;
mod memory;
#[cfg(target_os = "macos")]
mod notch_space;
mod notices;
mod overlay;
mod paste_tx;
mod permissions;
mod personal_info;
pub mod portable;
#[cfg(target_os = "linux")]
mod primary_selection;
#[cfg(test)]
mod prompt_eval;
mod prompt_style;
mod prompt_write;
#[cfg(target_os = "linux")]
mod raise_linux;
mod reader;
mod screen_context;
mod secure_input;
mod sessions;
mod settings;
mod settings_file;
mod shortcut;
mod signal_handle;
mod spoken_fixes;
mod system_audio_test;
mod system_languages;
#[cfg(target_os = "macos")]
mod system_tap;
mod take_back;
mod transcription_coordinator;
mod transcription_hook;
mod tray;
mod tray_i18n;
mod utils;
pub mod webkit_renderer;

pub use cli::CliArgs;
#[cfg(debug_assertions)]
use specta_typescript::{BigIntExportBehavior, Typescript};
use tauri_specta::{collect_commands, collect_events, Builder};
#[cfg(target_os = "linux")]
pub use utils::apply_handy_gdk_backend;
pub use utils::env_flag_enabled;
#[cfg(target_os = "linux")]
pub use utils::{disable_gamescope_wsi_layer, gamescope_wsi_disabled_by_handy};

use env_filter::Builder as EnvFilterBuilder;
use managers::audio::AudioRecordingManager;
use managers::history::HistoryManager;
use managers::model::ModelManager;
use managers::transcription::TranscriptionManager;
use managers::transcription_jobs::TranscriptionJobManager;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
pub use transcription_coordinator::TranscriptionCoordinator;

use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Emitter, Listener, Manager};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_log::{Builder as LogBuilder, RotationStrategy, Target, TargetKind};

use crate::settings::get_settings;

// Global atomic to store the file log level filter
// We use u8 to store the log::LevelFilter as a number
pub static FILE_LOG_LEVEL: AtomicU8 = AtomicU8::new(log::LevelFilter::Debug as u8);

/// When `true`, log records are also forwarded to the webview via the
/// `log://log` event for the debug panel's live log viewer. Gated on debug
/// mode — the live log viewer is its only consumer and only exists in debug
/// mode — so normal runs never broadcast log records (which can include file
/// paths or transcribed text) onto the frontend event bus. Synced at startup
/// and whenever debug mode is toggled (see `shortcut::change_debug_mode_setting`).
pub static WEBVIEW_LOG_STREAMING: AtomicBool = AtomicBool::new(false);

fn level_filter_from_u8(value: u8) -> log::LevelFilter {
    match value {
        0 => log::LevelFilter::Off,
        1 => log::LevelFilter::Error,
        2 => log::LevelFilter::Warn,
        3 => log::LevelFilter::Info,
        4 => log::LevelFilter::Debug,
        5 => log::LevelFilter::Trace,
        _ => log::LevelFilter::Trace,
    }
}

fn build_console_filter() -> env_filter::Filter {
    let mut builder = EnvFilterBuilder::new();

    match std::env::var("RUST_LOG") {
        Ok(spec) if !spec.trim().is_empty() => {
            if let Err(err) = builder.try_parse(&spec) {
                log::warn!(
                    "Ignoring invalid RUST_LOG value '{}': {}. Falling back to info-level console logging",
                    spec,
                    err
                );
                builder.filter_level(log::LevelFilter::Info);
            }
        }
        _ => {
            builder.filter_level(log::LevelFilter::Info);
        }
    }

    builder.build()
}

/// Brings the main window to the front from wherever it is: hidden, minimised,
/// behind other apps, or gone.
pub(crate) fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        raise_main_window(app, &window);
        return;
    }

    // One that went away is made again, off this thread: on Windows, building
    // a window inside an event handler never returns. A second click while it
    // is being made must not start another.
    static MAKING: AtomicBool = AtomicBool::new(false);
    if MAKING.swap(true, Ordering::SeqCst) {
        return;
    }
    log::warn!("The main window is gone; making it again");
    let app = app.clone();
    std::thread::spawn(move || {
        match build_main_window(&app) {
            Ok(window) => {
                #[cfg(any(target_os = "windows", target_os = "macos"))]
                shortcut::apply_window_theme(&app, get_settings(&app).theme);
                raise_main_window(&app, &window);
            }
            Err(e) => log::error!("Failed to make the main window: {e}"),
        }
        MAKING.store(false, Ordering::SeqCst);
    });
}

fn raise_main_window(app: &AppHandle, window: &tauri::WebviewWindow) {
    // Before the window: an app that is only in the menu bar can't take the
    // focus reliably, and its window would come up behind the others.
    #[cfg(target_os = "macos")]
    {
        if let Err(e) = app.set_activation_policy(tauri::ActivationPolicy::Regular) {
            log::error!("Failed to set activation policy to Regular: {}", e);
        }
        // Hidden with Cmd+H.
        if let Err(e) = app.show() {
            log::error!("Failed to unhide the app: {}", e);
        }
    }
    #[cfg(target_os = "linux")]
    {
        let main = window.clone();
        let raised = app.run_on_main_thread(move || match main.gtk_window() {
            Ok(window) => raise_linux::raise(gtk::prelude::Cast::upcast_ref(&window)),
            Err(e) => log::error!("Failed to raise the main window: {e}"),
        });
        if let Err(e) = raised {
            log::error!("Failed to raise the main window: {e}");
        }
    }
    #[cfg(windows)]
    let _ = app;
    #[cfg(not(target_os = "linux"))]
    if let Err(e) = window.unminimize() {
        log::error!("Failed to unminimize webview window: {}", e);
    }
    #[cfg(not(target_os = "linux"))]
    if let Err(e) = window.show() {
        log::error!("Failed to show webview window: {}", e);
    }
    #[cfg(not(target_os = "linux"))]
    if let Err(e) = window.set_focus() {
        log::error!("Failed to focus webview window: {}", e);
    }
}

/// "Open Kalima": the main window, on Home. Nothing that is running is
/// touched, and a page with unsaved words in it stays where it is.
pub(crate) fn open_home(app: &AppHandle) {
    show_main_window(app);
    if let Err(e) = app.emit("open-home", ()) {
        log::error!("Failed to go to Home: {e}");
    }
}

/// Choose the macOS activation policy the process *launches* with.
///
/// Must run between `build()` and `run()`: that is the only point where
/// `App::set_activation_policy` sets tao's initial policy, which
/// `applicationDidFinishLaunching` then applies directly. Calling the
/// `AppHandle` variant from `setup` (which Tauri runs on `RunEvent::Ready`,
/// i.e. after launch) is instead a runtime Regular → Accessory demotion of an
/// already-activated foreground app — the transition Apple documents as
/// unreliable, and what left a Dock icon behind for start-hidden and
/// login-item launches on macOS 26+ (#1787). Launching as Accessory avoids the
/// transition entirely; showing the window later promotes to Regular, which is
/// the supported direction.
///
/// Only a hidden start into the menu bar drops the Dock icon; with the tray off
/// Handy lives in the Dock. Headless one-shot runs are left alone.
#[cfg(target_os = "macos")]
fn apply_startup_activation_policy(app: &mut tauri::App, headless_mode: bool) {
    if headless_mode {
        return;
    }

    let cli_args = app.state::<CliArgs>().inner().clone();
    let settings = settings::get_settings(app.handle());

    if tray::starts_hidden(&settings, &cli_args) && tray::tray_enabled(&settings, &cli_args) {
        log::info!("Starting hidden in the menu bar: launching as Accessory (no Dock icon)");
        app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    }
}

/// The main window, hidden until it is asked for.
fn build_main_window(app: &AppHandle) -> tauri::Result<tauri::WebviewWindow> {
    // Create main window programmatically so we can set data_directory
    // for portable mode (redirects WebView2 cache to portable Data dir)
    let mut win_builder =
        tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("/".into()))
            .title("Kalima")
            .content_protected(reader::hide_from_capture(app))
            .inner_size(utils::MAIN_WINDOW_SIZE.0, utils::MAIN_WINDOW_SIZE.1)
            .min_inner_size(utils::MAIN_WINDOW_SIZE.0, utils::MAIN_WINDOW_SIZE.1)
            .resizable(true)
            .maximizable(true)
            .visible(false);

    if let Some(data_dir) = portable::data_dir() {
        win_builder = win_builder.data_directory(data_dir.join("webview"));
    }

    // Only used on macOS (to size it) and Windows (to disable WebView2
    // browser accelerators).
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "windows")),
        allow(unused_variables)
    )]
    let main_window = win_builder.build()?;

    // macOS draws the title bar inside the inner size; grow the window to fit it.
    // Runs at once when this is the main thread already.
    #[cfg(target_os = "macos")]
    {
        let window = main_window.clone();
        app.run_on_main_thread(move || {
            let bar = utils::measure_title_bar(&window);
            if bar > 0.0 {
                let (width, height) = utils::MAIN_WINDOW_SIZE;
                let size = tauri::LogicalSize::new(width, height + bar);
                let _ = window.set_min_size(Some(size));
                let _ = window.set_size(size);
                let _ = window.center();
            }
        })?;
    }

    // Disable WebView2 browser accelerators (F5, F6, Ctrl+F, F12, ...).
    // A settings window has no use for them, and pressing F6 while
    // recording a shortcut was reported to turn the whole window white
    // (cjpais/Handy#1940), likely by triggering WebView2 focus cycling.
    // DevTools stays enabled; only the F12 accelerator is lost.
    #[cfg(target_os = "windows")]
    {
        let _ = main_window.with_webview(|webview| unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings3;
            use windows::core::Interface;

            let result = webview
                .controller()
                .CoreWebView2()
                .and_then(|core| core.Settings())
                .and_then(|settings| settings.cast::<ICoreWebView2Settings3>())
                .and_then(|settings| settings.SetAreBrowserAcceleratorKeysEnabled(false));

            if let Err(error) = result {
                log::warn!("Failed to disable WebView2 browser accelerators: {error}");
            }
        });
    }

    Ok(main_window)
}

#[allow(unused_variables)]
fn should_force_show_permissions_window(app: &AppHandle) -> bool {
    #[cfg(target_os = "windows")]
    {
        let model_manager = app.state::<Arc<ModelManager>>();
        let has_downloaded_models = model_manager
            .get_available_models()
            .iter()
            .any(|model| model.is_downloaded);

        if !has_downloaded_models {
            return false;
        }

        let status = commands::audio::get_windows_microphone_permission_status();
        if status.supported && status.overall_access == commands::audio::PermissionAccess::Denied {
            log::info!(
                "Windows microphone permissions are denied; forcing main window visible for onboarding"
            );
            return true;
        }
    }

    false
}

fn initialize_core_logic(app_handle: &AppHandle) {
    // Note: Enigo (keyboard/mouse simulation) is NOT initialized here.
    // The frontend is responsible for calling the `initialize_enigo` command
    // after onboarding completes. This avoids triggering permission dialogs
    // on macOS before the user is ready.

    // Initialize the managers. The audio recorder receives the streaming router
    // explicitly, so always-on microphone startup can wire live-preview frames
    // even before Tauri state is populated.
    let model_manager =
        Arc::new(ModelManager::new(app_handle).expect("Failed to initialize model manager"));
    let transcription_manager = Arc::new(
        TranscriptionManager::new(app_handle, model_manager.clone())
            .expect("Failed to initialize transcription manager"),
    );
    let recording_manager = Arc::new(
        AudioRecordingManager::new(app_handle, transcription_manager.stream_router())
            .expect("Failed to initialize recording manager"),
    );
    let history_manager =
        Arc::new(HistoryManager::new(app_handle).expect("Failed to initialize history manager"));
    // Retention only ran when a dictation was saved: apply it on launch too,
    // off the startup path.
    {
        let history = history_manager.clone();
        std::thread::spawn(move || {
            if let Err(e) = history.cleanup_old_entries() {
                log::warn!("Startup history cleanup failed: {e}");
            }
        });
    }

    // Add managers to Tauri's managed state
    app_handle.manage(recording_manager.clone());
    app_handle.manage(model_manager.clone());
    app_handle.manage(transcription_manager.clone());
    app_handle.manage(history_manager.clone());
    app_handle.manage(tray::TrayState::new());
    app_handle.manage(TranscriptionJobManager::new(app_handle));

    // Preload the active speech model in the background at startup so the first
    // dictation doesn't pay the cold model-load + Metal/Vulkan shader warmup hit.
    {
        let settings = settings::get_settings(app_handle);
        if settings.model_unload_timeout != settings::ModelUnloadTimeout::Immediately
            && !settings.selected_model.is_empty()
            && model_manager
                .get_model_info(&settings.selected_model)
                .is_some_and(|m| m.is_downloaded)
        {
            transcription_manager.initiate_model_load(settings.selected_model, false);
        }
    }

    // Note: Shortcuts are NOT initialized here.
    // The frontend is responsible for calling the `initialize_shortcuts` command
    // after permissions are confirmed (on macOS) or after onboarding completes.
    // This matches the pattern used for Enigo initialization.

    // Set up signal handlers for toggling transcription. On Linux, SIGUSR1 is
    // deliberately not handled — it belongs to WebKitGTK's garbage collector
    // (#1660) — see signal_handle.rs.
    #[cfg(unix)]
    signal_handle::setup_signal_handler(app_handle.clone());

    // The macOS activation policy for a start-hidden launch is applied before
    // the event loop runs (see `apply_startup_activation_policy`), not here:
    // by the time `setup` runs the app has already launched as a Regular
    // (Dock) app, and demoting it at runtime is unreliable (#1787).

    // Get the current theme to set the appropriate initial icon
    let initial_theme = tray::get_current_theme(app_handle);

    // Choose the appropriate initial icon based on theme
    let initial_icon_path = tray::get_icon_path(initial_theme, tray::TrayIconState::Idle, false);

    let mut tray_builder = TrayIconBuilder::with_id("handy");
    match tray::load_tray_icon(
        app_handle
            .path()
            .resolve(initial_icon_path, tauri::path::BaseDirectory::Resource),
    ) {
        Ok(icon) => tray_builder = tray_builder.icon(icon).icon_as_template(true),
        Err(e) => {
            log::error!("Couldn't load '{initial_icon_path}', using the app's icon: {e}");
            if let Some(icon) = app_handle.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
        }
    }

    // Windows notification-area convention: left click opens the app, right click
    // shows the menu. Elsewhere (macOS menu bar, Linux) the menu stays on left click.
    #[cfg(target_os = "windows")]
    {
        tray_builder = tray_builder
            .show_menu_on_left_click(false)
            .on_tray_icon_event(|tray, event| {
                use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
                let opens_window = matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    }
                );
                if opens_window {
                    show_main_window(tray.app_handle());
                }
            });
    }
    #[cfg(not(target_os = "windows"))]
    {
        tray_builder = tray_builder.show_menu_on_left_click(true);
    }

    let tray_builder = tray_builder
        .tooltip(tray::tray_tooltip())
        .on_menu_event(|app, event| match event.id.as_ref() {
            tray::OPEN_KALIMA => open_home(app),
            "settings" => {
                show_main_window(app);
                let _ = app.emit("open-settings", ());
            }
            "secure_input_warning" => {
                // Full explanation lives in the settings-window banner
                show_main_window(app);
            }
            "notice" => {
                show_main_window(app);
            }
            "check_updates" => {
                // Works with automatic checks off: the person asked for this one.
                if !settings::update_checks_forced_disabled() {
                    show_main_window(app);
                    let _ = app.emit("check-for-updates", ());
                }
            }
            "paste_last" => {
                kalima_shortcuts::paste_last_from_menu(app);
            }
            "session_stop" | "session_open" => {
                show_main_window(app);
                let _ = app.emit("session-control", event.id.as_ref());
            }
            "session_pause" | "session_resume" => {
                let paused = event.id.as_ref() == "session_pause";
                if let Err(e) = sessions::pause_session(app.clone(), paused) {
                    log::warn!("Could not change recording state: {e}");
                }
            }
            "transcribe_file" => {
                show_main_window(app);
                let _ = app.emit("pick-transcription", ());
            }
            "scripts" => {
                show_main_window(app);
                let _ = app.emit("open-reader", ());
            }
            "cancel" => {
                use crate::utils::cancel_current_operation;

                // Use centralized cancellation that handles all operations
                cancel_current_operation(app);
            }
            "quit" => {
                app.exit(0);
            }
            id if id.starts_with("session_start:") => {
                sessions::ask_to_record(app, id.strip_prefix("session_start:"));
            }
            id if id.starts_with("model_select:") => {
                let model_id = id.strip_prefix("model_select:").unwrap().to_string();
                let current_model = settings::get_settings(app).selected_model;
                if model_id == current_model {
                    return;
                }
                let app_clone = app.clone();
                std::thread::spawn(move || {
                    match commands::models::switch_active_model(&app_clone, &model_id) {
                        Ok(()) => {
                            log::info!("Model switched to {} via tray.", model_id);
                        }
                        Err(e) => {
                            log::error!("Failed to switch model via tray: {}", e);
                        }
                    }
                    tray::update_tray_menu(&app_clone);
                });
            }
            id if id.starts_with("language_select:") => {
                let language = id.strip_prefix("language_select:").unwrap().to_string();
                if let Err(e) =
                    shortcut::change_selected_language_setting(app.clone(), language.clone())
                {
                    log::error!("Failed to switch language via tray: {}", e);
                    return;
                }
                log::info!("Language switched to {} via tray.", language);
                tray::rebuild_tray_menu(app);
            }
            _ => {}
        });
    match tray::tray_library_loads().then(|| tray_builder.build(app_handle)) {
        Some(Ok(tray)) => {
            app_handle.manage(tray);

            // Initialize tray menu with idle state
            tray::update_tray_menu(app_handle);

            if !tray::tray_enabled_for(app_handle) {
                tray::set_tray_visibility(app_handle, false);
            }
        }
        // The window does without: see `tray_enabled_for`.
        Some(Err(e)) => log::error!("Couldn't create the tray icon: {e}"),
        None => log::warn!(
            "No tray icon: neither libayatana-appindicator3 nor libappindicator3 is installed"
        ),
    }

    // Refresh tray menu when model state changes
    let app_handle_for_listener = app_handle.clone();
    app_handle.listen("model-state-changed", move |_| {
        tray::update_tray_menu(&app_handle_for_listener);
    });
    // A download or delete can change what the language submenu offers (the
    // language detector arriving makes Auto usable).
    for event in ["model-download-complete", "model-deleted"] {
        let app_handle_for_listener = app_handle.clone();
        app_handle.listen(event, move |_| {
            tray::update_tray_menu(&app_handle_for_listener);
        });
    }

    // A model download shows in the menu bar icon: its bars fill a quarter
    // at a time, and it returns to the plain mark when the last download
    // ends. With several downloads at once the icon follows the slowest one,
    // like the Models badge, instead of jumping between them.
    {
        let live: Arc<Mutex<HashMap<String, f64>>> = Arc::default();
        let show = |handle: &AppHandle, live: &HashMap<String, f64>| {
            let slowest = live.values().copied().reduce(f64::min);
            tray::set_download_progress(handle, slowest);
        };
        {
            let handle = app_handle.clone();
            let live = live.clone();
            app_handle.listen("model-download-progress", move |event| {
                let Ok(v) = serde_json::from_str::<serde_json::Value>(event.payload()) else {
                    return;
                };
                let id = v.get("model_id").and_then(|m| m.as_str());
                let percentage = v.get("percentage").and_then(|p| p.as_f64());
                if let (Some(id), Some(percentage)) = (id, percentage) {
                    let mut live = live.lock().unwrap();
                    live.insert(id.to_string(), percentage);
                    show(&handle, &live);
                }
            });
        }
        for event in [
            "model-download-complete",
            "model-download-cancelled",
            "model-download-failed",
        ] {
            let handle = app_handle.clone();
            let live = live.clone();
            app_handle.listen(event, move |event| {
                // Complete and cancelled carry the model id; failed carries
                // `{ model_id, error }`.
                let payload = serde_json::from_str::<serde_json::Value>(event.payload()).ok();
                let id = payload.as_ref().and_then(|v| {
                    v.as_str()
                        .or_else(|| v.get("model_id").and_then(|m| m.as_str()))
                        .map(str::to_string)
                });
                let mut live = live.lock().unwrap();
                match id {
                    Some(id) => {
                        live.remove(&id);
                    }
                    None => live.clear(),
                }
                show(&handle, &live);
            });
        }
    }

    // Apply the autostart preference (SMAppService login item on macOS 13+,
    // tauri-plugin-autostart elsewhere)
    autostart::apply_autostart(
        app_handle,
        settings::get_settings(app_handle).autostart_enabled,
    );

    // Create the recording overlay window (hidden by default)
    utils::create_recording_overlay(app_handle);
    #[cfg(target_os = "macos")]
    notch_space::watch_the_lock(app_handle);

    // "Keep the bar on screen": dock the handle once the overlay page has
    // loaded and is listening.
    if settings::get_settings(app_handle).onboarding_completed {
        let handle = app_handle.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            overlay::apply_rest_setting(&handle);
        });
    }
}

#[tauri::command]
#[specta::specta]
fn trigger_update_check(app: AppHandle) -> Result<(), String> {
    let settings = settings::get_settings(&app);
    if !settings::update_checks_effectively_enabled(&settings) {
        return Ok(());
    }
    app.emit("check-for-updates", ())
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Whether `--no-tray` was passed; the settings page then treats the tray as off.
#[tauri::command]
#[specta::specta]
fn is_no_tray_flag_set(app: AppHandle) -> bool {
    // Nor is there one when it couldn't be created.
    app.state::<CliArgs>().no_tray || app.try_state::<TrayIcon>().is_none()
}

#[tauri::command]
#[specta::specta]
fn show_main_window_command(app: AppHandle) -> Result<(), String> {
    show_main_window(&app);
    Ok(())
}

/// Which window the frontend is showing: onboarding (fixed 720 × 620 with the
/// system title bar) or the main window (980 × 680, resizable, title hidden so
/// the traffic lights sit over the sidebar).
#[derive(serde::Deserialize, specta::Type, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum MainWindowMode {
    Onboarding,
    App,
}

/// What this window's screen has room for, less the window's own frame.
#[cfg(not(target_os = "macos"))]
fn screen_room(window: &tauri::WebviewWindow) -> Option<(f64, f64)> {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())?;
    let size = monitor
        .work_area()
        .size
        .to_logical::<f64>(monitor.scale_factor());
    Some((size.width, size.height))
}

#[tauri::command]
#[specta::specta]
fn set_main_window_mode(app: AppHandle, mode: MainWindowMode) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "main window not found".to_string())?;
    let app_mode = mode == MainWindowMode::App;
    let (w, h) = if app_mode {
        utils::APP_WINDOW_SIZE
    } else {
        utils::MAIN_WINDOW_SIZE
    };
    let (min_w, min_h) = if app_mode {
        utils::APP_WINDOW_MIN_SIZE
    } else {
        utils::MAIN_WINDOW_SIZE
    };
    let win = window.clone();
    app.run_on_main_thread(move || {
        #[cfg(target_os = "macos")]
        {
            use tauri::TitleBarStyle;
            let _ = win.set_title_bar_style(if app_mode {
                TitleBarStyle::Overlay
            } else {
                TitleBarStyle::Visible
            });
            if let Ok(ptr) = win.ns_window() {
                // SAFETY: the live NSWindow behind `win`, on the main thread.
                let ns_window = unsafe { &*(ptr as *const objc2_app_kit::NSWindow) };
                ns_window.setTitleVisibility(if app_mode {
                    objc2_app_kit::NSWindowTitleVisibility::Hidden
                } else {
                    objc2_app_kit::NSWindowTitleVisibility::Visible
                });
            }
        }
        // A visible title bar is drawn inside the inner size: grow to fit it.
        #[cfg(target_os = "macos")]
        let bar = if app_mode {
            0.0
        } else {
            utils::measure_title_bar(&win)
        };
        #[cfg(not(target_os = "macos"))]
        let bar = 0.0;
        // Never past the screen: the title bar would be out of reach. Setup
        // can't be resized by hand, so it also grows with Windows' text size,
        // which zooms the page.
        #[cfg(not(target_os = "macos"))]
        let ((w, h), (min_w, min_h)) = {
            #[cfg(target_os = "windows")]
            let text = overlay::windows_text_scale_factor();
            #[cfg(not(target_os = "windows"))]
            let text = 1.0;
            let zoom = if app_mode { 1.0 } else { text };
            let room = screen_room(&win);
            (
                utils::fit_window((w * zoom, h * zoom), room),
                utils::fit_window((min_w * zoom, min_h * zoom), room),
            )
        };
        let _ = win.set_resizable(app_mode);
        let _ = win.set_maximizable(app_mode);
        let _ = win.set_min_size(Some(tauri::LogicalSize::new(min_w, min_h + bar)));
        let current = win
            .inner_size()
            .ok()
            .zip(win.scale_factor().ok())
            .map(|(s, f)| s.to_logical::<f64>(f));
        let needs_resize = match current {
            Some(size) if app_mode => size.width < w || size.height < h,
            _ => true,
        };
        if needs_resize {
            let _ = win.set_size(tauri::LogicalSize::new(w, h + bar));
            let _ = win.center();
        }
    })
    .map_err(|e| e.to_string())
}

/// Versions before 0.4.0 logged every setting, with the person's details and
/// snippets in them, and (through enigo) every word they typed. A log that
/// still has either starts over.
fn forget_old_log(path: &std::path::Path) {
    let Ok(log) = std::fs::read(path) else {
        return;
    };
    let has = |old: &[u8]| log.windows(old.len()).any(|part| part == old);
    if has(b"Loaded settings: AppSettings {") || has(b"[enigo::") {
        // Emptied, not removed: the logger has it open.
        let file = std::fs::OpenOptions::new().write(true).open(path);
        if let Err(e) = file.and_then(|file| file.set_len(0)) {
            log::warn!("Couldn't empty the old log: {e}");
        }
    }
}

#[cfg(test)]
mod old_log_tests {
    use super::forget_old_log;

    #[test]
    fn only_a_log_with_every_setting_in_it_starts_over() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kalima.log");
        forget_old_log(&path);
        assert!(!path.exists());
        for (log, left) in [
            ("[DEBUG] Loaded settings: version 9, model 'a'\n", 46),
            ("x\n[DEBUG] Loaded settings: AppSettings { me: 1 }\n", 0),
            // The settings went when the log was full; the words are later.
            ("[enigo::platform][DEBUG] fast_text(text: hi)\n", 0),
        ] {
            std::fs::write(&path, log).unwrap();
            forget_old_log(&path);
            assert_eq!(std::fs::metadata(&path).unwrap().len(), left, "{log}");
        }
    }
}

/// Convert an unexpected panic on the headless worker into a normal CLI
/// failure. Without this guard the Tauri event loop remains alive after the
/// worker exits, leaving `--transcribe-file` hung indefinitely.
fn run_headless_guarded<F>(operation: F) -> i32
where
    F: FnOnce() -> i32,
{
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation)) {
        Ok(code) => code,
        Err(payload) => {
            let message = if let Some(message) = payload.downcast_ref::<&str>() {
                (*message).to_string()
            } else if let Some(message) = payload.downcast_ref::<String>() {
                message.clone()
            } else {
                "unknown panic".to_string()
            };
            eprintln!("error: headless transcription panicked: {message}");
            1
        }
    }
}

#[cfg(test)]
mod headless_guard_tests {
    use super::run_headless_guarded;

    #[test]
    fn preserves_normal_exit_codes() {
        assert_eq!(run_headless_guarded(|| 2), 2);
    }

    #[test]
    fn converts_worker_panics_to_runtime_failures() {
        assert_eq!(run_headless_guarded(|| panic!("simulated failure")), 1);
    }
}

/// Headless one-shot transcription for the `--transcribe-file` / `--list-devices`
/// path. Drives the same `TranscriptionManager::transcribe` the app uses; no
/// mic, no VAD, no download. Returns a process exit code (0 ok, 1 runtime
/// failure, 2 bad input/usage).
fn run_headless_transcription(app: &AppHandle, args: &CliArgs) -> i32 {
    use std::time::Instant;

    // --list-devices: print registered compute devices (with indices) and exit.
    // Useful on multi-GPU machines to discover the index for --device-index.
    if args.list_devices {
        let tm = app.state::<Arc<TranscriptionManager>>();
        let devices = match crate::managers::transcription::describe_compute_devices(&tm) {
            Ok(devices) => devices,
            Err(e) => {
                eprintln!("error: {}", e);
                return 1;
            }
        };
        if devices.is_empty() {
            println!("No transcribe-cpp compute devices registered.");
        } else {
            println!("transcribe-cpp compute devices:");
            for d in &devices {
                println!("  {}", d);
            }
        }
        if args.transcribe_file.is_none() {
            return 0;
        }
    }

    // --status: print Kalima version, selected model, spoken languages, and
    // tidy-up state, then exit. Honors --json for scripting & Raycast.
    if args.status {
        let s = settings::get_settings(app);
        let payload = serde_json::json!({
            "version": app.package_info().version.to_string(),
            "selected_model": s.selected_model,
            "spoken_languages": s.spoken_languages,
            "selected_language": s.selected_language,
            "post_process_enabled": s.post_process_enabled,
            "post_process_provider_id": s.post_process_provider_id,
            "autostart_enabled": s.autostart_enabled,
            "update_checks_enabled": s.update_checks_enabled,
        });
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".into())
            );
        } else {
            println!("Kalima {}", app.package_info().version);
            println!("  Model:     {}", s.selected_model);
            println!("  Languages: {:?}", s.spoken_languages);
            println!(
                "  Tidy up:   {} ({})",
                if s.post_process_enabled { "on" } else { "off" },
                s.post_process_provider_id
            );
        }
        if args.history.is_none() && !args.list_models && args.transcribe_file.is_none() {
            return 0;
        }
    }

    // --history N: print the N most recent history entries (read-only) and exit.
    // Honors --json for scripting & Raycast.
    if let Some(limit) = args.history {
        let limit = limit.clamp(1, 100);
        match managers::history::HistoryManager::new(app).and_then(|hm| {
            tauri::async_runtime::block_on(hm.get_history_entries(None, Some(limit)))
        }) {
            Ok(page) => {
                let entries = page.entries;
                if args.json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&entries).unwrap_or_else(|_| "[]".into())
                    );
                } else if entries.is_empty() {
                    println!("No history entries.");
                } else {
                    for e in entries {
                        let text = e
                            .post_processed_text
                            .as_deref()
                            .filter(|t| !t.trim().is_empty() && !e.use_said)
                            .unwrap_or(&e.transcription_text);
                        println!("[{}] {}", e.title, text);
                    }
                }
            }
            Err(e) => {
                eprintln!("error: failed to read history: {}", e);
                return 1;
            }
        }
        if !args.list_models
            && !args.dictionary
            && args.transform_selection.is_none()
            && args.transcribe_file.is_none()
        {
            return 0;
        }
    }

    // --dictionary: export personal dictionary words, custom vocabulary hints, and snippets.
    if args.dictionary {
        let s = settings::get_settings(app);
        let payload = serde_json::json!({
            "dictionary_words": s.dictionary_words,
            "custom_words": s.custom_words,
            "word_correction_threshold": s.word_correction_threshold,
            "dictionary_snippets": s.dictionary_snippets,
        });
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".into())
            );
        } else {
            println!("Dictionary words ({}):", s.dictionary_words.len());
            for w in &s.dictionary_words {
                if w.heard == w.written {
                    println!("  - {}", w.written);
                } else {
                    println!("  - {} => {}", w.heard, w.written);
                }
            }
            println!("Snippets ({}):", s.dictionary_snippets.len());
            for sn in &s.dictionary_snippets {
                println!("  - {} => {}", sn.said, sn.written);
            }
        }
        if !args.list_models
            && !args.transform_stdin
            && args.transform_selection.is_none()
            && args.transcribe_file.is_none()
        {
            return 0;
        }
    }

    // --discover-local-llm: safely probe localhost AI engines (Ollama, LM Studio,
    // llama.cpp) and print hardware-adaptive model recommendations.
    if args.discover_local_llm {
        let report = tauri::async_runtime::block_on(local_llm::discover());
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".into())
            );
        } else {
            println!(
                "System RAM: {}",
                report
                    .total_ram_gb
                    .map(|g| format!("{g} GB"))
                    .unwrap_or_else(|| "unknown".into())
            );
            for p in &report.providers {
                println!(
                    "  {} ({}) — {} ({} model(s))",
                    p.label,
                    p.base_url,
                    if p.reachable { "reachable" } else { "offline" },
                    p.models.len()
                );
            }
            println!("Recommendations:");
            for r in &report.recommendations {
                println!("  - {} ({}): {}", r.model_tag, r.engine, r.reason);
            }
        }
        if !args.list_models
            && !args.transform_stdin
            && args.transform_selection.is_none()
            && args.transcribe_file.is_none()
        {
            return 0;
        }
    }

    // --transform-stdin or --transform-selection [--selection-stdin | --selection <TEXT>]:
    // explicitly transform selected text without affecting ordinary dictation.
    if args.transform_stdin || args.transform_selection.is_some() {
        use std::io::Read;
        const MAX_STDIN_BYTES: usize = 65_536;

        let (instruction, selection) = if args.transform_stdin {
            let mut buf = Vec::new();
            if let Err(e) = std::io::stdin()
                .take((MAX_STDIN_BYTES + 1) as u64)
                .read_to_end(&mut buf)
            {
                eprintln!("error: failed to read stdin: {}", e);
                return 2;
            }
            if buf.len() > MAX_STDIN_BYTES {
                eprintln!(
                    "error: stdin payload exceeds {} bytes limit",
                    MAX_STDIN_BYTES
                );
                return 2;
            }
            #[derive(serde::Deserialize)]
            struct TransformStdinPayload {
                instruction: String,
                selection: String,
            }
            match serde_json::from_slice::<TransformStdinPayload>(&buf) {
                Ok(p) => (p.instruction, p.selection),
                Err(e) => {
                    eprintln!(
                        "error: --transform-stdin expects JSON {{\"instruction\":\"...\",\"selection\":\"...\"}}: {}",
                        e
                    );
                    return 2;
                }
            }
        } else {
            let instruction = args.transform_selection.clone().unwrap_or_default();
            let selection = if args.selection_stdin {
                let mut buf = Vec::new();
                if let Err(e) = std::io::stdin()
                    .take((MAX_STDIN_BYTES + 1) as u64)
                    .read_to_end(&mut buf)
                {
                    eprintln!("error: failed to read selection from stdin: {}", e);
                    return 2;
                }
                if buf.len() > MAX_STDIN_BYTES {
                    eprintln!(
                        "error: selection stdin exceeds {} bytes limit",
                        MAX_STDIN_BYTES
                    );
                    return 2;
                }
                match String::from_utf8(buf) {
                    Ok(s) => s,
                    Err(_) => {
                        eprintln!("error: selection stdin is not valid UTF-8");
                        return 2;
                    }
                }
            } else if let Some(ref s) = args.selection {
                s.clone()
            } else {
                eprintln!(
                    "error: --transform-selection requires --selection-stdin or --selection <TEXT>"
                );
                return 2;
            };
            (instruction, selection)
        };

        let s = settings::get_settings(app);
        match tauri::async_runtime::block_on(actions::transform_selected_text(
            &s,
            &instruction,
            &selection,
        )) {
            Ok(transformed) => {
                if args.json {
                    println!(
                        "{}",
                        serde_json::json!({
                            "instruction": instruction,
                            "selection": selection,
                            "transformed": transformed,
                        })
                    );
                } else {
                    println!("{}", transformed);
                }
            }
            Err(e) => {
                eprintln!("error: {}", e);
                return 1;
            }
        }
        if !args.list_models && args.transcribe_file.is_none() {
            return 0;
        }
    }

    // --list-models: print the model registry (catalog + on-disk + custom) with
    // their ids — the same ids `--model` accepts — then exit. `--json` emits the
    // full ModelInfo array for scripting.
    if args.list_models {
        let model_manager = app.state::<Arc<ModelManager>>();
        let models = model_manager.get_available_models();
        if args.json {
            match serde_json::to_string_pretty(&models) {
                Ok(s) => println!("{}", s),
                Err(e) => {
                    eprintln!("error: failed to serialize models: {}", e);
                    return 1;
                }
            }
        } else if models.is_empty() {
            println!("No models available.");
        } else {
            println!("Available models (✓ = installed):");
            let width = models.iter().map(|m| m.id.len()).max().unwrap_or(0);
            for m in &models {
                let mark = if m.is_downloaded { "✓" } else { " " };
                let rec = if m.is_recommended {
                    "  [recommended]"
                } else {
                    ""
                };
                println!(
                    "  {}  {:<width$}  {}{}",
                    mark,
                    m.id,
                    m.name,
                    rec,
                    width = width
                );
            }
        }
        if args.transcribe_file.is_none() {
            return 0;
        }
    }

    if !args.languages.is_empty() {
        let _ = settings::LANGUAGES_FOR_THIS_RUN.set(args.languages.clone());
    }
    if let Some(list) = &args.transcribe_list {
        return run_headless_list(app, args, list);
    }

    if let Some(audio) = &args.session_from {
        return run_headless_session(app, args, audio);
    }

    let Some(wav) = args.transcribe_file.clone() else {
        return 0;
    };

    // read_wav_samples reads 16-bit int samples and does no validation; the app
    // only ever saves 16 kHz mono 16-bit PCM, so reject anything else rather than
    // transcribe garbage / mis-time / mis-decode.
    match hound::WavReader::open(&wav) {
        Ok(reader) => {
            let spec = reader.spec();
            if spec.sample_rate != 16_000
                || spec.channels != 1
                || spec.bits_per_sample != 16
                || spec.sample_format != hound::SampleFormat::Int
            {
                eprintln!(
                    "error: expected 16 kHz mono 16-bit PCM WAV, got {} Hz / {} ch / {}-bit {:?}",
                    spec.sample_rate, spec.channels, spec.bits_per_sample, spec.sample_format
                );
                return 2;
            }
        }
        Err(e) => {
            eprintln!("error: cannot open {}: {}", wav.display(), e);
            return 2;
        }
    }

    let samples = match crate::audio_toolkit::read_wav_samples(&wav) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed to read {}: {}", wav.display(), e);
            return 2;
        }
    };
    let audio_secs = samples.len() as f64 / 16_000.0;

    let tm = app.state::<Arc<TranscriptionManager>>();

    let model_id = args
        .model
        .clone()
        .unwrap_or_else(|| get_settings(app).selected_model);
    if model_id.is_empty() {
        eprintln!("error: no model selected (pass --model or pick one in the app)");
        return 2;
    }

    // --device-index hard-selects a compute device by its --list-devices registry
    // index (transcribe-cpp / whisper-family models only; not persisted). Omit it
    // to use the persisted accelerator setting.
    let device_index = args.device_index;
    let requested_device = match device_index {
        Some(idx) => format!("index {}", idx),
        None => "settings".to_string(),
    };

    // Cold load (timed).
    let load_start = Instant::now();
    if let Err(e) = tm.load_model_with_device(&model_id, device_index) {
        eprintln!("error: load_model('{}') failed: {}", model_id, e);
        return 1;
    }
    let load_ms = load_start.elapsed().as_millis() as u64;
    let bound_backend = tm.current_backend();

    if args.warm_up {
        tm.warm_up_loaded();
    }
    let runs = args.repeat.unwrap_or(1).max(1);
    let mut times_ms: Vec<u64> = Vec::new();
    let mut text = String::new();
    for i in 0..runs {
        // If the model's unload-timeout is "Immediately", transcribe() unloads
        // the engine after each run; reload (untimed) so repeats keep working
        // and the inference timing below stays clean.
        if !tm.is_model_loaded() {
            if let Err(e) = tm.load_model_with_device(&model_id, device_index) {
                eprintln!("error: reload before run {} failed: {}", i + 1, e);
                return 1;
            }
        }
        if i > 0 {
            if let Some(gap) = args.gap_ms {
                std::thread::sleep(std::time::Duration::from_millis(gap));
            }
        }
        let t = Instant::now();
        let result = if args.as_recording {
            tm.transcribe_recording(samples.clone()).map(|t| t.text)
        } else {
            tm.transcribe(samples.clone())
        };
        match result {
            Ok(out) => text = out,
            Err(e) => {
                eprintln!("error: transcribe failed: {}", e);
                return 1;
            }
        }
        times_ms.push(t.elapsed().as_millis() as u64);
    }
    let best_ms = times_ms.iter().copied().min().unwrap_or(0);
    let rtf = if best_ms > 0 {
        audio_secs / (best_ms as f64 / 1000.0)
    } else {
        0.0
    };

    if args.json {
        println!(
            "{}",
            serde_json::json!({
                "model": model_id,
                "requested_device": requested_device,
                "bound_backend": bound_backend,
                "audio_secs": audio_secs,
                "load_ms": load_ms,
                "transcribe_ms": times_ms,
                "best_ms": best_ms,
                "rtf": rtf,
                "text": text,
            })
        );
    } else {
        println!(
            "model={} device={} backend={} audio={:.2}s load={}ms best={}ms rtf={:.2}x",
            model_id,
            requested_device,
            bound_backend.as_deref().unwrap_or("?"),
            audio_secs,
            load_ms,
            best_ms,
            rtf,
        );
        println!("text: {}", text);
    }
    0
}

/// `--session-from`: the Sessions pipeline on a file, start to finish.
fn run_headless_session(app: &AppHandle, args: &CliArgs, audio: &std::path::Path) -> i32 {
    let kind = match args.session_kind.as_str() {
        "meeting" => sessions::SessionKind::Meeting,
        "note" => sessions::SessionKind::Note,
        _ => sessions::SessionKind::Lecture,
    };
    let started = std::time::Instant::now();
    let id =
        match sessions::import_session(app.clone(), kind, audio.display().to_string(), true, false)
        {
            Ok(session) => session.id,
            Err(e) => {
                eprintln!("error: {e}");
                return 1;
            }
        };
    let mut heard = None;
    let code = loop {
        std::thread::sleep(std::time::Duration::from_millis(200));
        match sessions::get_session(app.clone(), id.clone()) {
            Ok(s) if s.status == sessions::SessionStatus::Done => {
                let heard = heard.unwrap_or_default();
                eprintln!(
                    "{} s of audio: words in {:.1?}, notes in {:.1?}",
                    s.duration_ms / 1000,
                    heard,
                    started.elapsed() - heard
                );
                println!("{}", sessions::notes::markdown(&s));
                break 0;
            }
            Ok(s) if s.status == sessions::SessionStatus::Summarising => {
                heard.get_or_insert_with(|| started.elapsed());
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("error: {e}");
                break 1;
            }
        }
    };
    let _ = sessions::delete_session(app.clone(), id);
    code
}

/// `--transcribe-list`: every clip on one model load, one JSON object per
/// line; with `--as-recording`, as a dictation (language routing included).
fn run_headless_list(app: &AppHandle, args: &CliArgs, list: &std::path::Path) -> i32 {
    let paths = match std::fs::read_to_string(list) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("error: cannot open {}: {}", list.display(), e);
            return 2;
        }
    };
    let tm = app.state::<Arc<TranscriptionManager>>();
    let model_id = args
        .model
        .clone()
        .unwrap_or_else(|| get_settings(app).selected_model);
    if let Err(e) = tm.load_model_with_device(&model_id, args.device_index) {
        eprintln!("error: load_model('{}') failed: {}", model_id, e);
        return 1;
    }
    for path in paths.lines().map(str::trim).filter(|p| !p.is_empty()) {
        let samples = match crate::audio_toolkit::read_wav_samples(path) {
            Ok(samples) => samples,
            Err(e) => {
                eprintln!("error: failed to read {path}: {e}");
                return 2;
            }
        };
        let audio_secs = samples.len() as f64 / 16_000.0;
        if args.live {
            tm.start_stream();
            let router = tm.stream_router();
            let began = std::time::Instant::now();
            for (i, frame) in samples.chunks(480).enumerate() {
                let due = std::time::Duration::from_millis(30 * (i as u64 + 1));
                std::thread::sleep(due.saturating_sub(began.elapsed()));
                router.feed(frame);
            }
        }
        let started = std::time::Instant::now();
        // Plain `transcribe` keeps the chosen model and its own detection.
        let result = if args.as_recording {
            tm.transcribe_recording(samples)
        } else {
            tm.transcribe_with_language(samples)
        };
        let line = match result {
            Ok(t) => serde_json::json!({
                "file": path,
                "audio_secs": audio_secs,
                "ms": started.elapsed().as_millis() as u64,
                "language": t.language.as_ref().and_then(|l| l.language.clone()),
                "text": t.text,
            }),
            Err(e) => serde_json::json!({ "file": path, "error": e.to_string() }),
        };
        println!("{line}");
    }
    0
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run(cli_args: CliArgs) {
    // Avoid ggml-metal residency-set teardown assertions when a native engine
    // outlives the Tauri shutdown sequence (#1902). This must happen before
    // transcribe-cpp initializes its Metal device. Advanced users can restore
    // upstream residency behavior with HANDY_METAL_RESIDENCY=1.
    #[cfg(target_os = "macos")]
    if std::env::var("HANDY_METAL_RESIDENCY").as_deref() == Ok("1") {
        // ggml treats GGML_METAL_NO_RESIDENCY as presence-based, so remove an
        // inherited value as well when explicitly opting back in.
        std::env::remove_var("GGML_METAL_NO_RESIDENCY");
    } else {
        std::env::set_var("GGML_METAL_NO_RESIDENCY", "1");
    }

    // Pin glibc's dynamic mmap threshold before the first large allocation,
    // so per-dictation transient buffers are returned to the OS on free
    // instead of accumulating in malloc arenas (#1792). No-op off Linux/glibc.
    memory::init_allocator();

    // Detect portable mode before anything else
    portable::init();

    // Parse console logging directives from RUST_LOG, falling back to info-level logging
    // when the variable is unset
    let console_filter = build_console_filter();

    let specta_builder = Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            shortcut::change_binding,
            shortcut::reset_binding,
            shortcut::change_shortcut_activation_setting,
            shortcut::change_hold_threshold_ms_setting,
            shortcut::change_audio_feedback_setting,
            shortcut::change_audio_feedback_volume_setting,
            shortcut::change_sound_theme_setting,
            shortcut::change_theme_setting,
            shortcut::change_start_hidden_setting,
            shortcut::change_autostart_setting,
            shortcut::change_translate_to_english_setting,
            shortcut::change_selected_language_setting,
            shortcut::change_spoken_languages_setting,
            shortcut::change_overlay_position_setting,
            overlay::overlay_place,
            shortcut::change_overlay_style_setting,
            shortcut::change_debug_mode_setting,
            shortcut::change_word_correction_threshold_setting,
            shortcut::change_extra_recording_buffer_setting,
            shortcut::change_language_detection_setting,
            shortcut::change_language_detection_window_setting,
            shortcut::change_paste_delay_ms_setting,
            shortcut::change_paste_delay_after_ms_setting,
            shortcut::change_reliable_paste_setting,
            shortcut::change_paste_method_setting,
            shortcut::get_available_typing_tools,
            shortcut::change_typing_tool_setting,
            shortcut::change_external_script_path_setting,
            shortcut::change_clipboard_handling_setting,
            shortcut::change_auto_submit_setting,
            shortcut::change_auto_submit_key_setting,
            shortcut::change_post_process_enabled_setting,
            shortcut::change_experimental_enabled_setting,
            shortcut::change_post_process_base_url_setting,
            shortcut::change_post_process_api_format_setting,
            shortcut::change_post_process_api_key_setting,
            shortcut::change_post_process_model_setting,
            shortcut::set_post_process_provider,
            shortcut::fetch_post_process_models,
            actions::try_style,
            shortcut::add_post_process_prompt,
            shortcut::update_post_process_prompt,
            shortcut::delete_post_process_prompt,
            shortcut::set_post_process_selected_prompt,
            shortcut::set_writing_style,
            shortcut::update_custom_words,
            shortcut::suspend_all_bindings,
            shortcut::resume_all_bindings,
            shortcut::change_mute_while_recording_setting,
            shortcut::change_append_trailing_space_setting,
            shortcut::change_lazy_stream_close_setting,
            shortcut::change_vad_enabled_setting,
            shortcut::change_long_form_chunking_setting,
            shortcut::change_vad_backend_setting,
            shortcut::change_filler_word_removal_enabled_setting,
            shortcut::change_chinese_script_setting,
            shortcut::change_app_language_setting,
            // --- Kalima settings page ---
            kalima_settings::change_kalima_setting,
            overlay::toggle_dictation_from_bar,
            shortcut::change_update_checks_setting,
            shortcut::change_fetch_website_icons_setting,
            shortcut::change_show_whats_new_on_update_setting,
            shortcut::change_whats_new_last_seen_version_setting,
            shortcut::change_keyboard_implementation_setting,
            shortcut::get_keyboard_implementation,
            shortcut::change_show_tray_icon_setting,
            shortcut::change_transcribe_accelerator_setting,
            shortcut::change_transcribe_gpu_device,
            shortcut::get_available_accelerators,
            shortcut::handy_keys::start_handy_keys_recording,
            shortcut::handy_keys::stop_handy_keys_recording,
            secure_input::get_secure_input_status,
            input_access::get_input_access,
            secure_input::run_keyboard_diagnostic,
            trigger_update_check,
            show_main_window_command,
            set_main_window_mode,
            is_no_tray_flag_set,
            commands::cancel_operation,
            commands::is_portable,
            commands::is_update_checks_locked,
            commands::update_must_wait,
            commands::get_app_dir_path,
            commands::get_app_settings,
            commands::get_default_settings,
            commands::get_log_dir_path,
            commands::set_log_level,
            commands::open_recordings_folder,
            commands::open_log_dir,
            commands::open_app_data_dir,
            commands::check_apple_intelligence_available,
            commands::initialize_enigo,
            commands::initialize_shortcuts,
            commands::complete_onboarding,
            commands::models::get_available_models,
            commands::models::get_model_info,
            commands::models::download_model,
            commands::models::download_language_detector,
            commands::models::is_language_detector_downloaded,
            commands::models::download_speaker_model,
            commands::models::is_speaker_model_downloaded,
            commands::models::delete_model,
            commands::models::get_retired_models,
            commands::models::delete_retired_model,
            commands::models::cancel_download,
            commands::models::set_active_model,
            commands::models::get_current_model,
            commands::models::get_transcription_model_status,
            commands::models::is_model_loading,
            commands::models::rescan_local_models,
            system_audio_test::run_system_audio_test,
            sessions::start_session,
            sessions::stop_session,
            sessions::pause_session,
            sessions::mark_session,
            sessions::tick_session_action,
            sessions::live_session,
            sessions::list_sessions,
            sessions::get_session,
            sessions::delete_session,
            sessions::rename_session,
            sessions::file_session,
            sessions::set_session_kind,
            sessions::summarise_session,
            sessions::import_session,
            sessions::name_session_voice,
            sessions::correct_session_line,
            sessions::session_markdown,
            sessions::session_sound,
            sessions::delete_session_sound,
            sessions::notes::search_sessions,
            sessions::notes::ask_sessions,
            reader::reader_state,
            reader::reader_script,
            reader::reader_open,
            reader::reader_close,
            reader::reader_closed,
            reader::reader_shown,
            reader::reader_do,
            reader::reader_go_to,
            reader::reader_fit,
            reader::reader_set_options,
            reader::reader_library,
            reader::reader_save,
            reader::reader_delete,
            reader::reader_import,
            reader::reader_organize,
            reader::reader_tidy,
            reader::reader_voice,
            reader::reader_writer,
            reader::reader_teach,
            reader::reader_forget_voice,
            reader::reader_remote_addresses,
            reader::reader_remote_start,
            reader::reader_remote_stop,
            reader::reader_remote_state,
            commands::audio::update_microphone_mode,
            commands::audio::get_microphone_mode,
            commands::audio::get_windows_microphone_permission_status,
            commands::audio::open_microphone_privacy_settings,
            commands::audio::open_accessibility_privacy_settings,
            permissions::microphone_access,
            permissions::ask_microphone_access,
            permissions::computer_sound_access,
            permissions::ask_computer_sound_access,
            permissions::open_computer_sound_settings,
            commands::audio::get_available_microphones,
            commands::audio::set_selected_microphone,
            commands::audio::get_selected_microphone,
            commands::audio::get_available_output_devices,
            commands::audio::set_selected_output_device,
            commands::audio::get_selected_output_device,
            commands::audio::play_test_sound,
            commands::audio::check_custom_sounds,
            commands::audio::set_clamshell_microphone,
            commands::audio::get_clamshell_microphone,
            commands::audio::is_recording,
            commands::audio::get_microphone_channels,
            commands::audio::set_selected_channel,
            commands::audio::change_airpods_mode_setting,
            commands::transcription::set_model_unload_timeout,
            commands::transcription::get_model_load_status,
            commands::transcription::get_language_status,
            commands::transcription::unload_model_manually,
            commands::transcription::practice_hold,
            overlay::watch_mic_levels,
            overlay::resize_recording_overlay,
            commands::history::get_history_entries,
            commands::history::toggle_history_entry_saved,
            commands::history::get_audio_file_path,
            commands::history::delete_history_entry,
            commands::history::retry_history_entry_transcription,
            commands::history::cancel_history_entry_transcription,
            commands::history::transcribe_file,
            commands::history::update_history_limit,
            commands::history::update_recording_retention_period,
            helpers::clamshell::is_laptop,
            notices::get_active_notices,
            notices::dismiss_notice,
            notices::dismiss_overlay_notice,
            commands::languages::set_language_model,
            commands::languages::set_model_for_all_languages,
            commands::languages::set_language_variety,
            commands::languages::change_learn_from_fixes_setting,
            commands::languages::learn_dictation_correction,
            commands::languages::get_keyboard_languages,
            // --- Styles and Dictionary (Kalima) ---
            commands::kalima_styles::set_category_styles,
            commands::kalima_styles::set_app_styles,
            commands::kalima_styles::list_running_apps,
            commands::kalima_styles::app_from_path,
            commands::kalima_styles::get_app_kind,
            commands::kalima_styles::get_app_icon_png,
            commands::kalima_styles::set_dictionary_words,
            personal_info::set_personal_items,
            personal_info::set_personal_info_enabled,
            personal_info::personal_default_cues,
            commands::kalima_styles::set_dictionary_snippets,
            commands::kalima_styles::import_dictionary_file,
            commands::kalima_styles::default_filler_words,
            commands::kalima_styles::change_custom_filler_words_setting,
            home::commands::get_week_stats,
            home::commands::count_history_entries,
            home::commands::delete_all_history,
            home::commands::set_history_use_said,
            home::commands::change_count_words_for_home_setting,
            local_llm::discover_local_llm_providers,
            local_llm::get_update_install_mode,
        ])
        .events(collect_events![
            managers::history::HistoryUpdatePayload,
            managers::transcription_jobs::TranscriptionJob,
            managers::transcription::StreamTextEvent,
            managers::transcription::StreamPhaseEvent,
            transcription_coordinator::RecordingStateEvent,
            actions::TranscriptionCompleteEvent,
            actions::EnhancementStateEvent,
            notices::NoticesChanged,
        ]);

    #[cfg(debug_assertions)] // <- Only export on non-release builds
    specta_builder
        .export(
            Typescript::default().bigint(BigIntExportBehavior::Number),
            "../src/bindings.ts",
        )
        .expect("Failed to export typescript bindings");

    let invoke_handler = specta_builder.invoke_handler();

    // The headless path must run as its own instance (see the single-instance
    // note below), not forward to an already-running app.
    let headless_mode = cli_args.transcribe_file.is_some()
        || cli_args.transcribe_list.is_some()
        || cli_args.session_from.is_some()
        || cli_args.list_devices
        || cli_args.list_models
        || cli_args.status
        || cli_args.history.is_some()
        || cli_args.dictionary
        || cli_args.discover_local_llm
        || cli_args.transform_selection.is_some()
        || cli_args.transform_stdin;
    settings_file::READ_ONLY.store(headless_mode, Ordering::Relaxed);

    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default()
        .device_event_filter(tauri::DeviceEventFilter::Always)
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            LogBuilder::new()
                .level(log::LevelFilter::Trace) // Set to most verbose level globally
                // It logs every word it types. Its errors come back to us.
                .level_for("enigo", log::LevelFilter::Off)
                .max_file_size(500_000)
                .rotation_strategy(RotationStrategy::KeepOne)
                .clear_targets()
                .targets([
                    // Console output respects RUST_LOG environment variable. In
                    // headless mode (--transcribe-file/--list-devices/--list-models)
                    // stdout carries only the result (JSON or plain), so send console
                    // logs to stderr instead to keep stdout clean for CI parsing.
                    Target::new(if headless_mode {
                        TargetKind::Stderr
                    } else {
                        TargetKind::Stdout
                    })
                    .filter({
                        let console_filter = console_filter.clone();
                        move |metadata| console_filter.enabled(metadata)
                    }),
                    // File logs respect the user's settings (stored in FILE_LOG_LEVEL atomic)
                    Target::new(if let Some(data_dir) = portable::data_dir() {
                        TargetKind::Folder {
                            path: data_dir.join("logs"),
                            file_name: Some("kalima".into()),
                        }
                    } else {
                        TargetKind::LogDir {
                            file_name: Some("kalima".into()),
                        }
                    })
                    // Headless runs (the CLI, Raycast) log to stderr only: they
                    // would otherwise rotate the app's own log away.
                    .filter(move |metadata| {
                        let file_level = FILE_LOG_LEVEL.load(Ordering::Relaxed);
                        !headless_mode && metadata.level() <= level_filter_from_u8(file_level)
                    }),
                    // Stream logs to the webview (via the `log://log` event) so the
                    // debug panel's live log viewer can show them in real time. Only
                    // active while debug mode is on (its sole consumer), and shares the
                    // file log level so the "Log Level" setting controls verbosity.
                    Target::new(TargetKind::Webview).filter(|metadata| {
                        WEBVIEW_LOG_STREAMING.load(Ordering::Relaxed)
                            && metadata.level()
                                <= level_filter_from_u8(FILE_LOG_LEVEL.load(Ordering::Relaxed))
                    }),
                ])
                .build(),
        );

    #[cfg(target_os = "macos")]
    {
        builder = builder.plugin(tauri_nspanel::init());
    }

    // Single-instance forwards CLI args to an already-running Handy and exits.
    // That would make the headless path
    // (--transcribe-file/--list-devices/--list-models) a silent no-op whenever the
    // app is already open, so skip it in headless mode and run a standalone
    // instance instead.
    if !headless_mode {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if args.iter().any(|a| a == "--toggle-transcription") {
                signal_handle::send_transcription_input(app, "transcribe", "CLI");
            } else if args.iter().any(|a| a == "--toggle-post-process") {
                signal_handle::send_transcription_input(app, "transcribe_with_post_process", "CLI");
            } else if args.iter().any(|a| a == "--cancel") {
                crate::utils::cancel_current_operation(app);
            } else {
                // A second process was launched without remote-control flags
                // (e.g. the binary run from a shell). On macOS, relaunching the
                // bundle from Spotlight/Finder/Dock does not start a process —
                // it arrives as RunEvent::Reopen below — but treat this the
                // same way: raise the window and recreate a possibly vanished
                // tray icon (#1948).
                #[cfg(target_os = "macos")]
                tray::recreate_tray_icon(app);
                show_main_window(app);
            }
        }));
    }

    #[allow(unused_mut)]
    let mut app = builder
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_os::init())
        .plugin(system_languages::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_macos_permissions::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .manage(cli_args.clone())
        .manage(notices::NoticeStore::default())
        .setup(move |app| {
            // No other Kalima took this flag over, so there is nothing to stop.
            if cli_args.cancel && !headless_mode {
                std::process::exit(0);
            }
            if !headless_mode {
                if let Ok(dir) = portable::app_log_dir(app.handle()) {
                    forget_old_log(&dir.join("kalima.log"));
                }
            }
            #[cfg(target_os = "windows")]
            log::info!(
                "Vulkan layer policy: VK_LOADER_LAYERS_DISABLE={:?}, HANDY_KEEP_VULKAN_IMPLICIT_LAYERS={}",
                std::env::var_os("VK_LOADER_LAYERS_DISABLE"),
                utils::env_flag_enabled("HANDY_KEEP_VULKAN_IMPLICIT_LAYERS"),
            );
            #[cfg(target_os = "linux")]
            log::info!(
                "GTK backend: GDK_BACKEND={:?}, HANDY_GDK_BACKEND={:?} (applied: {})",
                std::env::var_os("GDK_BACKEND"),
                std::env::var_os("HANDY_GDK_BACKEND"),
                std::env::var("HANDY_GDK_BACKEND").is_ok_and(|v| !v.trim().is_empty()),
            );
            #[cfg(target_os = "linux")]
            log::info!(
                "Gamescope WSI layer policy: DISABLE_GAMESCOPE_WSI={:?} (set by Handy: {})",
                std::env::var_os("DISABLE_GAMESCOPE_WSI"),
                utils::gamescope_wsi_disabled_by_handy(),
            );
            system_languages::log_system_languages();

            specta_builder.mount_events(app);

            // Headless one-shot path (`--transcribe-file` / `--list-devices` /
            // `--list-models`): initialize only what transcription needs — the
            // store/paths plugins, the model + transcription managers, and the
            // transcribe-cpp backend + accelerator settings — then run on a worker
            // thread and exit. Deliberately skips the window, tray, overlay, audio
            // recorder (so it never opens the mic, even with always_on_microphone),
            // signal handlers, and autostart that initialize_core_logic sets up.
            if headless_mode {
                let app_handle = app.handle().clone();
                let model_manager = Arc::new(
                    ModelManager::new(&app_handle).expect("Failed to initialize model manager"),
                );
                let transcription_manager = Arc::new(
                    TranscriptionManager::new(&app_handle, model_manager.clone())
                        .expect("Failed to initialize transcription manager"),
                );
                managers::transcription::report_compute_devices(&transcription_manager);
                app_handle.manage(model_manager);
                app_handle.manage(transcription_manager);

                let handle = app_handle.clone();
                let args = cli_args.clone();
                std::thread::spawn(move || {
                    let code = run_headless_guarded(|| run_headless_transcription(&handle, &args));
                    // Drop the loaded engine before exit so its transcription
                    // worker is told to shut down cleanly.
                    if let Some(tm) = handle.try_state::<Arc<TranscriptionManager>>() {
                        let _ = tm.unload_model();
                    }
                    // process::exit (not app.exit, which exits 0 regardless) so the
                    // exit code propagates to the shell for CI gating. Flush first
                    // since process::exit runs no destructors / buffer flushes.
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                    let _ = std::io::stderr().flush();
                    std::process::exit(code);
                });
                return Ok(());
            }

            // Sessions a crash or a quit cut short.
            let handle = app.handle().clone();
            std::thread::spawn(move || sessions::recover(&handle));

            build_main_window(app.handle())?;

            let mut settings = get_settings(app.handle());

            // Apply the persisted appearance theme to the native title bar before
            // the window is shown, so it matches the in-app palette without a flash
            // of the wrong theme. See `apply_window_theme` for what this does per
            // platform.
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            shortcut::apply_window_theme(app.handle(), settings.theme);

            // CLI --debug flag overrides debug_mode and log level (runtime-only, not persisted)
            if cli_args.debug {
                settings.debug_mode = true;
                settings.log_level = settings::LogLevel::Trace;
            }

            let tauri_log_level: tauri_plugin_log::LogLevel = settings.log_level.into();
            let file_log_level: log::Level = tauri_log_level.into();
            // Store the file log level in the atomic for the filter to use
            FILE_LOG_LEVEL.store(file_log_level.to_level_filter() as u8, Ordering::Relaxed);
            // Only forward logs to the webview while debug mode is on (the live log
            // viewer is the sole consumer and only exists in debug mode). This also
            // honors the runtime `--debug` override applied to `settings` above.
            // Build the runtime first: its Trace logs would re-enter spawn() mid-init and deadlock.
            let _ = tauri::async_runtime::handle();
            WEBVIEW_LOG_STREAMING.store(settings.debug_mode, Ordering::Relaxed);
            let app_handle = app.handle().clone();
            app.manage(TranscriptionCoordinator::new(app_handle.clone()));

            initialize_core_logic(&app_handle);

            // Secure Input monitor (macOS): detects stuck secure input that
            // silently blocks keyed shortcuts, warns the user, and activates
            // the Carbon fallback. See secure_input.rs and issue #1578.
            secure_input::init(&app_handle);

            // Populate the overlay-enabled cache from initial settings so the
            // audio path (overlay::emit_levels, called ~24 Hz during recording)
            // can do a single atomic load instead of reading the Tauri store.
            // Kept in sync by shortcut::change_overlay_style_setting.
            overlay::update_overlay_enabled_cache(
                settings.overlay_style != settings::OverlayStyle::None,
            );

            // Pre-warm GPU/accelerator enumeration on a background thread. The first
            // device listing opens the GPU, which on macOS loads ggml's Metal library
            // and compiles it when the system shader cache does not have it yet, so it
            // stays off the startup path. get_available_accelerators then enumerates
            // ORT execution providers and transcribe-cpp compute devices; without this
            // the cost is paid synchronously when the user first opens Advanced
            // settings, freezing the UI. The device list is kept by the
            // transcription engine and refreshed by every worker it starts that may
            // use the GPU (CPU-only workers can't see it).
            let devices_app_handle = app_handle.clone();
            std::thread::spawn(move || {
                let tm = devices_app_handle.state::<Arc<TranscriptionManager>>();
                crate::managers::transcription::report_compute_devices(&tm);
                let _ = crate::managers::transcription::get_available_accelerators(&tm);
            });

            // Permission onboarding always opens the window.
            let should_force_show = should_force_show_permissions_window(&app_handle);
            // So does a tray that couldn't be created: there'd be no way in.
            let no_tray = app_handle.try_state::<TrayIcon>().is_none();
            if should_force_show || no_tray || !tray::starts_hidden(&settings, &cli_args) {
                show_main_window(&app_handle);
            }

            settings_file::tell(&app_handle);

            // Handy wasn't running, so no single-instance callback handles this flag; do it here (#2554).
            // Must stay at the end of setup(): recording starts immediately and needs the managers, tray and overlay.
            if cli_args.toggle_transcription {
                signal_handle::send_transcription_input(&app_handle, "transcribe", "CLI");
            } else if cli_args.toggle_post_process {
                signal_handle::send_transcription_input(
                    &app_handle,
                    "transcribe_with_post_process",
                    "CLI",
                );
            }

            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                let tray_enabled = tray::tray_enabled_for(window.app_handle());

                // Windows/Linux without a tray: nowhere to live, so closing quits.
                #[cfg(not(target_os = "macos"))]
                if !tray_enabled && window.label() == "main" {
                    window.app_handle().exit(0);
                    return;
                }

                api.prevent_close();
                let _res = window.hide();

                // macOS: menu bar only (tray on) or stay in the Dock (tray off).
                #[cfg(target_os = "macos")]
                if tray_enabled {
                    let res = window
                        .app_handle()
                        .set_activation_policy(tauri::ActivationPolicy::Accessory);
                    if let Err(e) = res {
                        log::error!("Failed to set activation policy: {}", e);
                    }
                }
            }
            tauri::WindowEvent::ThemeChanged(theme) => {
                log::info!("Theme changed to: {:?}", theme);
                // Re-apply the current tray state with the new theme's icon set
                utils::refresh_tray_icon(window.app_handle());
            }
            tauri::WindowEvent::Moved(_) => reader::moved(window.app_handle(), window.label()),
            _ => {}
        })
        .invoke_handler(invoke_handler)
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    // Must sit between build() and run(): see the doc comment.
    #[cfg(target_os = "macos")]
    apply_startup_activation_policy(&mut app, headless_mode);

    // `app` is only used by the macOS arm.
    #[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
    app.run(|app, event| match &event {
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen { .. } => {
            // Fired when the already-running bundle is launched again from
            // Spotlight/Finder or the Dock icon is clicked. If the settings
            // window is hidden, the user is likely looking for a tray icon
            // that vanished (#1948): recreate it. When the window is
            // already visible this is just a focus request and the tray is
            // left alone.
            let window_visible = app
                .get_webview_window("main")
                .and_then(|w| w.is_visible().ok())
                .unwrap_or(false);
            if !window_visible {
                tray::recreate_tray_icon(app);
            }
            show_main_window(app);
        }
        // A meeting still recording: its last seconds go to disk, and the next
        // start finishes it.
        tauri::RunEvent::ExitRequested { .. } => sessions::before_exit(),
        // Quitting from the Dock, with Cmd+Q or by logging out only gets here.
        // The recording first: its last seconds exist nowhere else.
        tauri::RunEvent::Exit => {
            sessions::before_exit();
            reader::before_exit(app);
        }
        // No transcription teardown on exit: transcribe.cpp runs only in the
        // worker process, which exits by itself as soon as this process's end
        // of its stdin closes, even if it is hung. Waiting on an unload here
        // could block quitting behind a hung model load.
        _ => {}
    });
}
