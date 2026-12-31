//! A place above other apps that live in the notch.
//!
//! Such apps (Droppy, for one) keep their window in a space of the window
//! server's own, over every ordinary window whatever its level, and would
//! cover the bar where it grows from the same notch. While the bar is there it
//! gets a space one step higher.
//!
//! macOS has no public call for this. The functions are looked up by name, and
//! where one is missing the bar stays where any window would be. The script
//! reader never goes here: this space also shows over the lock screen.

use objc2_core_foundation::{CFArray, CFNumber, CFRetained};
use std::ffi::{c_char, c_int, c_void};
use std::sync::OnceLock;

/// Notch apps use 400, where notifications show on the lock screen.
const LEVEL: c_int = 401;
/// Out of every kind of space it was in: the current one, others, all of them.
const EVERY_KIND: c_int = 7;

struct Space {
    connection: c_int,
    id: u64,
    move_in: unsafe extern "C" fn(c_int, u64, *const CFArray, c_int) -> c_int,
    take_out: unsafe extern "C" fn(c_int, *const CFArray, *const CFArray) -> c_int,
}

fn list(number: i64) -> CFRetained<CFArray<CFNumber>> {
    CFArray::from_retained_objects(&[CFNumber::new_i64(number)])
}

/// Made once, the first time the bar is in the notch.
fn space() -> Option<&'static Space> {
    static SPACE: OnceLock<Option<Space>> = OnceLock::new();
    SPACE.get_or_init(make).as_ref()
}

fn make() -> Option<Space> {
    extern "C" {
        fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    const RTLD_LAZY: c_int = 1;
    let path = c"/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight";
    // SAFETY: the names are C strings, every symbol is checked before it is
    // used, and the signatures are the ones the framework's callers use.
    unsafe {
        let lib = dlopen(path.as_ptr(), RTLD_LAZY);
        if lib.is_null() {
            return None;
        }
        let find = |name: &std::ffi::CStr| {
            let symbol = dlsym(lib, name.as_ptr());
            if symbol.is_null() {
                log::info!("No space above the notch: {name:?} is missing");
                None
            } else {
                Some(symbol)
            }
        };
        let connect: unsafe extern "C" fn() -> c_int =
            std::mem::transmute(find(c"SLSMainConnectionID")?);
        let create: unsafe extern "C" fn(c_int, c_int, c_int) -> u64 =
            std::mem::transmute(find(c"SLSSpaceCreate")?);
        let set_level: unsafe extern "C" fn(c_int, u64, c_int) -> c_int =
            std::mem::transmute(find(c"SLSSpaceSetAbsoluteLevel")?);
        let show: unsafe extern "C" fn(c_int, *const CFArray) -> c_int =
            std::mem::transmute(find(c"SLSShowSpaces")?);
        let move_in = std::mem::transmute::<
            *mut c_void,
            unsafe extern "C" fn(c_int, u64, *const CFArray, c_int) -> c_int,
        >(find(c"SLSSpaceAddWindowsAndRemoveFromSpaces")?);
        let take_out = std::mem::transmute::<
            *mut c_void,
            unsafe extern "C" fn(c_int, *const CFArray, *const CFArray) -> c_int,
        >(find(c"SLSRemoveWindowsFromSpaces")?);

        let connection = connect();
        let id = create(connection, 1, 0);
        if id == 0 {
            return None;
        }
        set_level(connection, id, LEVEL);
        show(connection, list(id as i64).as_opaque());
        Some(Space {
            connection,
            id,
            move_in,
            take_out,
        })
    }
}

/// Puts the window with this number above other notch apps. Main thread only.
pub fn enter(window: isize) {
    let Some(space) = space().filter(|_| window > 0) else {
        return;
    };
    // SAFETY: a live connection and space, and an array that outlives the call.
    unsafe {
        (space.move_in)(
            space.connection,
            space.id,
            list(window as i64).as_opaque(),
            EVERY_KIND,
        );
    }
}

/// Lets it go again. The caller puts it back among ordinary windows.
pub fn leave(window: isize) {
    let Some(space) = space().filter(|_| window > 0) else {
        return;
    };
    // SAFETY: as in `enter`.
    unsafe {
        (space.take_out)(
            space.connection,
            list(window as i64).as_opaque(),
            list(space.id as i64).as_opaque(),
        );
    }
}
