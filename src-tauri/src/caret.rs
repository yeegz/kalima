//! Where the text caret is in the focused app, for the bar's "Near the text"
//! position. macOS only, through the Accessibility API Kalima already has
//! permission for (it pastes with it). Apps that don't expose their caret
//! (some Electron and game windows) return `None`, and the bar falls back to
//! the bottom of the screen.

/// The caret's rectangle in global screen points, top-left origin: x, y,
/// width, height.
#[cfg(target_os = "macos")]
pub fn caret_rect() -> Option<(f64, f64, f64, f64)> {
    use std::ffi::{c_void, CString};
    use std::ptr;

    type CFTypeRef = *const c_void;
    type AXUIElementRef = *const c_void;
    type AXValueRef = *const c_void;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct CFRange {
        location: isize,
        length: isize,
    }
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct CGRect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    }

    const AX_VALUE_CGRECT: u32 = 3;
    const AX_VALUE_CFRANGE: u32 = 4;
    const UTF8: u32 = 0x0800_0100;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateSystemWide() -> AXUIElementRef;
        fn AXUIElementCopyAttributeValue(
            element: AXUIElementRef,
            attribute: CFTypeRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn AXUIElementCopyParameterizedAttributeValue(
            element: AXUIElementRef,
            attribute: CFTypeRef,
            parameter: CFTypeRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn AXUIElementSetMessagingTimeout(element: AXUIElementRef, seconds: f32) -> i32;
        fn AXValueGetValue(value: AXValueRef, kind: u32, out: *mut c_void) -> bool;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(
            alloc: CFTypeRef,
            c_str: *const std::os::raw::c_char,
            encoding: u32,
        ) -> CFTypeRef;
        fn CFRelease(cf: CFTypeRef);
    }

    /// Owns one CF reference.
    struct Cf(CFTypeRef);
    impl Drop for Cf {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) }
            }
        }
    }
    let cfstr = |s: &str| -> Cf {
        let c = CString::new(s).unwrap_or_default();
        Cf(unsafe { CFStringCreateWithCString(ptr::null(), c.as_ptr(), UTF8) })
    };
    let copy = |element: CFTypeRef, attribute: &str| -> Option<Cf> {
        let name = cfstr(attribute);
        let mut out: CFTypeRef = ptr::null();
        let err = unsafe { AXUIElementCopyAttributeValue(element, name.0, &mut out) };
        (err == 0 && !out.is_null()).then(|| Cf(out))
    };

    let system = Cf(unsafe { AXUIElementCreateSystemWide() });
    if system.0.is_null() {
        return None;
    }
    // A hung app must not stall the overlay.
    unsafe { AXUIElementSetMessagingTimeout(system.0, 0.15) };
    let focused = copy(system.0, "AXFocusedUIElement")?;
    let range_value = copy(focused.0, "AXSelectedTextRange")?;
    let mut range = CFRange::default();
    if !unsafe {
        AXValueGetValue(
            range_value.0,
            AX_VALUE_CFRANGE,
            &mut range as *mut _ as *mut c_void,
        )
    } {
        return None;
    }
    // A collapsed caret has no bounds in some apps; measure one character.
    let probe = CFRange {
        location: range.location,
        length: range.length.max(1),
    };
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXValueCreate(kind: u32, value: *const c_void) -> AXValueRef;
    }
    let param = Cf(unsafe { AXValueCreate(AX_VALUE_CFRANGE, &probe as *const _ as *const c_void) });
    let name = cfstr("AXBoundsForRange");
    let mut out: CFTypeRef = ptr::null();
    let err =
        unsafe { AXUIElementCopyParameterizedAttributeValue(focused.0, name.0, param.0, &mut out) };
    if err != 0 || out.is_null() {
        return None;
    }
    let bounds = Cf(out);
    let mut rect = CGRect::default();
    if !unsafe {
        AXValueGetValue(
            bounds.0,
            AX_VALUE_CGRECT,
            &mut rect as *mut _ as *mut c_void,
        )
    } {
        return None;
    }
    // Some apps answer with an empty rect at the origin when they don't know.
    if rect.h <= 0.0 || (rect.x == 0.0 && rect.y == 0.0) {
        return None;
    }
    Some((rect.x, rect.y, rect.w, rect.h))
}

#[cfg(not(target_os = "macos"))]
pub fn caret_rect() -> Option<(f64, f64, f64, f64)> {
    None
}

/// Where the bar goes for a caret: centred under it, `gap` below, kept on
/// the screen `(x, y, w, h)`; above the caret when there's no room below.
pub fn place_near(
    caret: (f64, f64, f64, f64),
    screen: (f64, f64, f64, f64),
    width: f64,
    height: f64,
    gap: f64,
) -> (f64, f64) {
    let (cx, cy, cw, ch) = caret;
    let (sx, sy, sw, sh) = screen;
    let x = (cx + cw / 2.0 - width / 2.0).clamp(sx, (sx + sw - width).max(sx));
    let below = cy + ch + gap;
    let y = if below + height <= sy + sh {
        below
    } else {
        (cy - gap - height).max(sy)
    };
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::place_near;

    const SCREEN: (f64, f64, f64, f64) = (0.0, 0.0, 1440.0, 900.0);

    #[test]
    fn sits_centred_below_the_caret() {
        assert_eq!(
            place_near((700.0, 300.0, 2.0, 18.0), SCREEN, 200.0, 60.0, 8.0),
            (601.0, 326.0)
        );
    }

    #[test]
    fn goes_above_near_the_bottom_and_stays_on_screen() {
        let (x, y) = place_near((1430.0, 870.0, 2.0, 18.0), SCREEN, 200.0, 60.0, 8.0);
        assert_eq!(x, 1240.0);
        assert_eq!(y, 802.0);
    }
}
