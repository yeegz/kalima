//! Mac apps for Styles: the app a take starts in, the apps that are open, an
//! app picked in Finder, and app icons as PNG.

use crate::kalima_styles::{category_for_app, StyleCategory};
use serde::Serialize;
use specta::Type;

/// An app the user can give its own style.
#[derive(Serialize, Debug, Clone, PartialEq, Eq, Type)]
pub struct AppChoice {
    pub bundle_id: String,
    pub name: String,
    /// The kind of app it is, which decides its style until it gets its own.
    pub category: StyleCategory,
}

impl AppChoice {
    pub fn new(bundle_id: String, name: String) -> Self {
        let category = category_for_app(&bundle_id, &name);
        Self {
            bundle_id,
            name,
            category,
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::AppChoice;
    use crate::kalima_styles::TakeApp;
    use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};
    use objc2_foundation::{NSBundle, NSFileManager, NSString};
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// Icons by bundle id; each costs a few ms to draw.
    static ICONS: Mutex<Option<HashMap<String, Option<Vec<u8>>>>> = Mutex::new(None);

    pub fn frontmost_app() -> Option<TakeApp> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let name = app
            .localizedName()
            .map(|n| n.to_string())
            .unwrap_or_default();
        let bundle_id = app.bundleIdentifier().map(|id| id.to_string())?;
        Some(TakeApp { bundle_id, name })
    }

    pub fn running_apps() -> Vec<AppChoice> {
        let own = NSBundle::mainBundle()
            .bundleIdentifier()
            .map(|id| id.to_string());
        let mut apps: Vec<AppChoice> = NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter(|app| app.activationPolicy() == NSApplicationActivationPolicy::Regular)
            .filter_map(|app| {
                let bundle_id = app.bundleIdentifier()?.to_string();
                let name = app.localizedName()?.to_string();
                Some(AppChoice::new(bundle_id, name))
            })
            .filter(|app| Some(&app.bundle_id) != own.as_ref())
            .collect();
        apps.sort_by_key(|a| a.name.to_lowercase());
        apps.dedup_by(|a, b| a.bundle_id == b.bundle_id);
        apps
    }

    pub fn app_at_path(path: &str) -> Option<AppChoice> {
        let path = NSString::from_str(path);
        let bundle_id = NSBundle::bundleWithPath(&path)?
            .bundleIdentifier()?
            .to_string();
        let name = NSFileManager::defaultManager()
            .displayNameAtPath(&path)
            .to_string();
        let name = name.strip_suffix(".app").unwrap_or(&name).to_string();
        Some(AppChoice::new(bundle_id, name))
    }

    pub fn app_icon_png(bundle_id: &str) -> Option<Vec<u8>> {
        let mut cache = ICONS.lock().ok()?;
        let icons = cache.get_or_insert_with(HashMap::new);
        icons
            .entry(bundle_id.to_string())
            .or_insert_with(|| {
                let workspace = NSWorkspace::sharedWorkspace();
                let url = workspace
                    .URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle_id))?;
                let path = url.path()?;
                crate::frontmost::png(&workspace.iconForFile(&path))
            })
            .clone()
    }
}

#[cfg(target_os = "macos")]
pub use imp::{app_at_path, app_icon_png, frontmost_app, running_apps};

#[cfg(not(target_os = "macos"))]
pub fn frontmost_app() -> Option<crate::kalima_styles::TakeApp> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn running_apps() -> Vec<AppChoice> {
    Vec::new()
}

#[cfg(not(target_os = "macos"))]
pub fn app_at_path(_path: &str) -> Option<AppChoice> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn app_icon_png(_bundle_id: &str) -> Option<Vec<u8>> {
    None
}
