//! The languages of the keyboards the person has turned on (macOS input
//! sources), for the "On your keyboards" section of the Languages sheet.
//! Elsewhere, the OS's preferred languages stand in.

/// App language codes (`en`, `ar`, `zh`), most important first, one each.
pub fn keyboard_languages() -> Vec<String> {
    #[cfg(target_os = "macos")]
    let tags = macos::input_source_languages();
    #[cfg(not(target_os = "macos"))]
    let tags = crate::system_languages::system_languages().to_vec();
    app_codes(tags.iter().map(String::as_str))
}

/// BCP-47 tags (`en-US`, `zh-Hant`) to app codes, keeping the first of each.
pub fn app_codes<'a>(tags: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for tag in tags {
        let code = crate::catalog::language_identity(tag);
        if !code.is_empty() && !codes.contains(&code) {
            codes.push(code);
        }
    }
    codes
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::{c_char, c_void, CStr};

    type CFTypeRef = *const c_void;
    type CFIndex = isize;

    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        fn TISCreateInputSourceList(properties: CFTypeRef, include_all_installed: u8) -> CFTypeRef;
        fn TISGetInputSourceProperty(source: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
        static kTISPropertyInputSourceLanguages: CFTypeRef;
        static kTISPropertyInputSourceCategory: CFTypeRef;
        static kTISCategoryKeyboardInputSource: CFTypeRef;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFArrayGetCount(array: CFTypeRef) -> CFIndex;
        fn CFArrayGetValueAtIndex(array: CFTypeRef, index: CFIndex) -> CFTypeRef;
        fn CFEqual(a: CFTypeRef, b: CFTypeRef) -> u8;
        fn CFRelease(value: CFTypeRef);
        fn CFStringGetCString(
            string: CFTypeRef,
            buffer: *mut c_char,
            size: CFIndex,
            encoding: u32,
        ) -> u8;
    }

    const UTF8: u32 = 0x0800_0100;

    fn string(value: CFTypeRef) -> Option<String> {
        if value.is_null() {
            return None;
        }
        let mut buffer = [0 as c_char; 64];
        // SAFETY: `value` is a CFString owned by its input source, and the
        // buffer outlives the call.
        let ok = unsafe { CFStringGetCString(value, buffer.as_mut_ptr(), 64, UTF8) };
        if ok == 0 {
            return None;
        }
        // SAFETY: CFStringGetCString wrote a NUL-terminated string.
        let text = unsafe { CStr::from_ptr(buffer.as_ptr()) };
        text.to_str().ok().map(str::to_string)
    }

    /// Each enabled keyboard's primary language, in the menu's order.
    pub fn input_source_languages() -> Vec<String> {
        let mut tags = Vec::new();
        // SAFETY: the list is created here and released below; the sources
        // and their properties are only read while it is alive ("Get" rule).
        unsafe {
            let list = TISCreateInputSourceList(std::ptr::null(), 0);
            if list.is_null() {
                return tags;
            }
            for i in 0..CFArrayGetCount(list) {
                let source = CFArrayGetValueAtIndex(list, i);
                let category = TISGetInputSourceProperty(source, kTISPropertyInputSourceCategory);
                if category.is_null() || CFEqual(category, kTISCategoryKeyboardInputSource) == 0 {
                    continue;
                }
                let languages = TISGetInputSourceProperty(source, kTISPropertyInputSourceLanguages);
                if languages.is_null() || CFArrayGetCount(languages) == 0 {
                    continue;
                }
                if let Some(tag) = string(CFArrayGetValueAtIndex(languages, 0)) {
                    tags.push(tag);
                }
            }
            CFRelease(list);
        }
        tags
    }
}

#[cfg(test)]
mod tests {
    use super::app_codes;

    #[test]
    fn keeps_one_code_per_language_in_order() {
        let tags = ["en-US", "ar", "en-GB", "zh-Hant", "zh-Hans", "iw"];
        assert_eq!(app_codes(tags.into_iter()), vec!["en", "ar", "zh", "he"]);
    }
}
