//! The user's clipboard as it was before a paste, to put back afterwards with
//! its files, formatting and markers, not only its plain text.
//!
//! Read through the Pasteboard Manager, which says for each kind of data
//! whether it is there already or only promised. A promise makes the app that
//! copied work it out on the spot, which can take seconds (a spreadsheet drawn
//! as a picture), so only the plain text and the files are ever asked for that
//! way. A paste never waits for the rest: it is left out.
//!
//! Main thread only, like the pasteboard itself.

use std::ffi::c_void;
use std::ptr::null;
use std::time::{Duration, Instant};

use log::debug;
use objc2_app_kit::NSPasteboard;
use objc2_core_foundation::{CFArray, CFData, CFRetained, CFString};

const TEXT: &str = "public.utf8-plain-text";
const FILE: &str = "public.file-url";
/// The system offers these for any plain text, so they come back with it.
const SAME_TEXT: [&str; 3] = [
    "public.utf16-external-plain-text",
    "public.utf16-plain-text",
    "com.apple.traditional-mac-plain-text",
];
/// Kinds that say what was copied, so nothing else has to be read for it.
const CONTENT: [&str; 9] = [
    TEXT,
    FILE,
    "public.png",
    "public.tiff",
    "public.jpeg",
    "com.compuserve.gif",
    "com.adobe.pdf",
    "public.rtf",
    "public.html",
];
/// Says "leave me out of the clipboard history", as password managers do.
const MARKERS: &str = "org.nspasteboard.";
/// Another device's clipboard: reading it would fetch it.
const REMOTE: &str = "com.apple.is-remote-clipboard";

const SENDER_ONLY: u32 = 1 << 0;
const NOT_SAVED: u32 = 1 << 2;
const REQUEST_ONLY: u32 = 1 << 3;
/// The system makes it from another kind, and will again.
const SYSTEM_TRANSLATED: u32 = 1 << 8;
const PROMISED: u32 = 1 << 9;

const MOST_BYTES: usize = 32 * 1024 * 1024;
const MOST_ITEMS: usize = 1000;
/// How long to read beyond the text and the files, and how long for those.
const TIME: Duration = Duration::from_millis(30);
const MOST_TIME: Duration = Duration::from_millis(150);

#[repr(C)]
struct OpaquePasteboard {
    _private: [u8; 0],
}
type PasteboardRef = *const OpaquePasteboard;
type Item = *const c_void;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn PasteboardCreate(name: &CFString, out: *mut PasteboardRef) -> i32;
    fn PasteboardSynchronize(pasteboard: PasteboardRef) -> u32;
    fn PasteboardClear(pasteboard: PasteboardRef) -> i32;
    fn PasteboardGetItemCount(pasteboard: PasteboardRef, out: *mut usize) -> i32;
    fn PasteboardGetItemIdentifier(pasteboard: PasteboardRef, index: isize, out: *mut Item) -> i32;
    fn PasteboardCopyItemFlavors(
        pasteboard: PasteboardRef,
        item: Item,
        out: *mut *const CFArray,
    ) -> i32;
    fn PasteboardGetItemFlavorFlags(
        pasteboard: PasteboardRef,
        item: Item,
        flavor: &CFString,
        out: *mut u32,
    ) -> i32;
    fn PasteboardCopyItemFlavorData(
        pasteboard: PasteboardRef,
        item: Item,
        flavor: &CFString,
        out: *mut *const CFData,
    ) -> i32;
    fn PasteboardPutItemFlavor(
        pasteboard: PasteboardRef,
        item: Item,
        flavor: &CFString,
        data: &CFData,
        flags: u32,
    ) -> i32;
    fn CFRelease(object: *const c_void);
}

struct Pasteboard(PasteboardRef);

impl Pasteboard {
    fn same_as(pasteboard: &NSPasteboard) -> Option<Self> {
        let name = CFString::from_str(&pasteboard.name().to_string());
        let mut out = null();
        // SAFETY: `out` is a valid place for the reference, which is ours.
        let status = unsafe { PasteboardCreate(&name, &mut out) };
        (status == 0 && !out.is_null()).then_some(Self(out))
    }

    fn items(&self) -> Option<Vec<Item>> {
        let mut count = 0;
        // SAFETY: a live pasteboard, and places of the right type.
        unsafe {
            PasteboardSynchronize(self.0);
            if PasteboardGetItemCount(self.0, &mut count) != 0 || count > MOST_ITEMS {
                return None;
            }
            (1..=count as isize)
                .map(|index| {
                    let mut item = null();
                    (PasteboardGetItemIdentifier(self.0, index, &mut item) == 0).then_some(item)
                })
                .collect()
        }
    }

    fn flavors(&self, item: Item) -> Option<Vec<(CFRetained<CFString>, u32)>> {
        let mut out: *const CFArray = null();
        // SAFETY: a live pasteboard and one of its items; the array is ours
        // and holds strings.
        let names = unsafe {
            if PasteboardCopyItemFlavors(self.0, item, &mut out) != 0 {
                return None;
            }
            let names = CFRetained::from_raw(std::ptr::NonNull::new(out.cast_mut())?);
            CFRetained::cast_unchecked::<CFArray<CFString>>(names)
        };
        Some(
            names
                .iter()
                .filter_map(|name| {
                    let mut flags = 0;
                    // SAFETY: as above.
                    let status =
                        unsafe { PasteboardGetItemFlavorFlags(self.0, item, &name, &mut flags) };
                    (status == 0).then_some((name, flags))
                })
                .collect(),
        )
    }

    fn data(&self, item: Item, flavor: &CFString) -> Option<CFRetained<CFData>> {
        let mut out: *const CFData = null();
        // SAFETY: as above; the data is ours.
        unsafe {
            if PasteboardCopyItemFlavorData(self.0, item, flavor, &mut out) != 0 {
                return None;
            }
            std::ptr::NonNull::new(out.cast_mut()).map(|data| CFRetained::from_raw(data))
        }
    }
}

impl Drop for Pasteboard {
    fn drop(&mut self) {
        // SAFETY: created by us, released once.
        unsafe { CFRelease(self.0.cast()) }
    }
}

/// The kinds of data of one item, in its own order, which is the preference.
type KeptItem = Vec<(String, Vec<u8>)>;

/// Whether to keep a kind of data: `Some(true)` for what is read whatever it
/// takes, `Some(false)` when there is time.
fn worth_keeping(flavor: &str, flags: u32) -> Option<bool> {
    if flavor == TEXT || flavor == FILE || flavor.starts_with(MARKERS) {
        return Some(true);
    }
    // Files an app makes when they are dropped somewhere: only it can.
    let made_later = flavor.contains("FilePromise") || flavor.contains("pasteboard.promised");
    let left_out = SENDER_ONLY | NOT_SAVED | REQUEST_ONLY | SYSTEM_TRANSLATED | PROMISED;
    let useless = made_later || SAME_TEXT.contains(&flavor);
    (!useless && flags & left_out == 0).then_some(false)
}

#[derive(Debug, PartialEq)]
pub(super) struct Kept(Vec<KeptItem>);

impl Kept {
    /// None when it is empty, on another device, or too much to read now.
    pub(super) fn from(pasteboard: &NSPasteboard) -> Option<Self> {
        let started = Instant::now();
        let source = Pasteboard::same_as(pasteboard)?;
        let mut items = Vec::new();
        for item in source.items()? {
            let flavors: Vec<_> = source
                .flavors(item)?
                .into_iter()
                .map(|(flavor, flags)| (flavor.to_string(), flavor, flags))
                .collect();
            if flavors.iter().any(|(name, ..)| name == REMOTE) {
                return None;
            }
            items.push((item, flavors));
        }

        let mut kept: Vec<Vec<Option<Vec<u8>>>> = items
            .iter()
            .map(|(_, flavors)| vec![None; flavors.len()])
            .collect();
        let mut bytes = 0;
        for needed in [true, false] {
            for (i, (item, flavors)) in items.iter().enumerate() {
                for (f, (name, flavor, flags)) in flavors.iter().enumerate() {
                    if worth_keeping(name, *flags) != Some(needed) {
                        continue;
                    }
                    let spent = started.elapsed();
                    if needed && spent > MOST_TIME {
                        return None;
                    }
                    if !needed && spent > TIME {
                        break;
                    }
                    let data = source.data(*item, flavor);
                    let length = data.as_ref().map_or(0, |data| data.len());
                    if bytes + length > MOST_BYTES {
                        if needed {
                            return None;
                        }
                        continue;
                    }
                    bytes += length;
                    kept[i][f] = match data {
                        Some(data) => Some(data.to_vec()),
                        // A marker is there to be there, and mostly empty.
                        None if name.starts_with(MARKERS) => Some(Vec::new()),
                        None if needed => return None,
                        None => None,
                    };
                }
            }
        }
        let kept: Vec<KeptItem> = items
            .into_iter()
            .zip(kept)
            .map(|((_, flavors), data)| {
                flavors
                    .into_iter()
                    .zip(data)
                    .filter_map(|((name, ..), data)| Some((name, data?)))
                    .collect()
            })
            .filter(|item: &KeptItem| !item.is_empty())
            .collect();
        debug!(
            "[reliable-paste] kept the clipboard: {} items, {bytes} bytes, {:?}",
            kept.len(),
            started.elapsed()
        );
        (!kept.is_empty()).then_some(Self(kept))
    }

    fn holds(&self, kinds: &[&str]) -> bool {
        let mut all = self.0.iter().flatten();
        all.any(|(name, _)| kinds.contains(&name.as_str()))
    }

    pub(super) fn holds_text(&self) -> bool {
        self.holds(&[TEXT])
    }

    /// Whether what was copied is in here, and not only things about it.
    pub(super) fn holds_content(&self) -> bool {
        self.holds(&CONTENT)
    }

    /// Puts it back. False when that failed, with the pasteboard left empty.
    pub(super) fn put_back(&self, pasteboard: &NSPasteboard) -> bool {
        // First through AppKit, which lets go of the promised words' owner.
        pasteboard.clearContents();
        let Some(target) = Pasteboard::same_as(pasteboard) else {
            return false;
        };
        // SAFETY: a live pasteboard, which clearing makes ours to fill.
        if unsafe { PasteboardClear(target.0) } != 0 {
            return false;
        }
        for (index, item) in self.0.iter().enumerate() {
            for (name, data) in item {
                let status = unsafe {
                    // SAFETY: as above. An item's identifier is any number but 0.
                    PasteboardPutItemFlavor(
                        target.0,
                        (index + 1) as Item,
                        &CFString::from_str(name),
                        &CFData::from_bytes(data),
                        0,
                    )
                };
                if status != 0 {
                    debug!("[reliable-paste] couldn't put {name} back: {status}");
                    if worth_keeping(name, 0) == Some(true) {
                        pasteboard.clearContents();
                        return false;
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2::rc::Retained;
    use objc2_app_kit::NSPasteboardItem;
    use objc2_foundation::{NSArray, NSData, NSString, NSURL};
    use std::sync::{Mutex, MutexGuard, PoisonError};

    /// The pasteboard calls crash when two threads make them at once. The app
    /// makes them on its main thread; tests have one each and take turns.
    static TURN: Mutex<()> = Mutex::new(());

    /// Never the person's clipboard: a pasteboard of the test's own.
    struct Own(
        Retained<NSPasteboard>,
        #[allow(dead_code)] MutexGuard<'static, ()>,
    );

    impl Own {
        fn new() -> Self {
            let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
            Self(NSPasteboard::pasteboardWithUniqueName(), turn)
        }

        fn read(&self) -> Vec<Vec<(String, Vec<u8>)>> {
            let items = self.0.pasteboardItems().unwrap();
            let read = |item: Retained<NSPasteboardItem>| {
                let types = item.types();
                types
                    .iter()
                    .filter(|t| !SAME_TEXT.contains(&t.to_string().as_str()))
                    .map(|t| {
                        let data = item.dataForType(&t).map(|d| d.to_vec());
                        (t.to_string(), data.unwrap_or_default())
                    })
                    .collect()
            };
            items.iter().map(read).collect()
        }

        /// What Kalima does around a paste.
        fn paste_and_put_back(&self) -> Kept {
            let kept = Kept::from(&self.0).expect("something to keep");
            self.0.clearContents();
            let words = NSString::from_str("dictated words");
            assert!(self.0.setString_forType(&words, &NSString::from_str(TEXT)));
            assert!(kept.put_back(&self.0));
            kept
        }
    }

    impl Drop for Own {
        fn drop(&mut self) {
            let _: () = unsafe { objc2::msg_send![&*self.0, releaseGlobally] };
        }
    }

    fn item(flavors: &[(&str, &[u8])]) -> Retained<NSPasteboardItem> {
        let item = NSPasteboardItem::new();
        for (name, data) in flavors {
            assert!(item.setData_forType(&NSData::with_bytes(data), &NSString::from_str(name)));
        }
        item
    }

    fn write(own: &Own, items: &[Retained<NSPasteboardItem>]) {
        own.0.clearContents();
        let items: Vec<_> = items
            .iter()
            .map(|i| objc2::runtime::ProtocolObject::from_ref(&**i))
            .collect();
        assert!(own.0.writeObjects(&NSArray::from_slice(&items)));
    }

    #[test]
    fn formatting_comes_back_after_a_paste() {
        let own = Own::new();
        write(
            &own,
            &[item(&[
                ("public.html", b"<b>Total</b>"),
                ("public.rtf", b"{\\rtf1 {\\b Total}}"),
                (TEXT, b"Total"),
            ])],
        );
        let before = own.read();
        assert!(own.paste_and_put_back().holds_text());
        assert_eq!(own.read(), before);
    }

    #[test]
    fn copied_files_come_back_as_files() {
        let own = Own::new();
        own.0.clearContents();
        let paths = ["/tmp/one.txt", "/tmp/two words.txt"];
        let urls: Vec<_> = paths
            .iter()
            .map(|p| NSURL::fileURLWithPath(&NSString::from_str(p)))
            .collect();
        let urls: Vec<_> = urls
            .iter()
            .map(|u| objc2::runtime::ProtocolObject::from_ref(&**u))
            .collect();
        assert!(own.0.writeObjects(&NSArray::from_slice(&urls)));
        let before = own.read();
        assert_eq!(before.len(), 2);

        let kept = own.paste_and_put_back();
        assert!(kept.holds_content() && !kept.holds_text());
        let after = own.read();
        let files = |items: &[Vec<(String, Vec<u8>)>]| -> Vec<Vec<u8>> {
            let all = items.iter().flatten();
            all.filter(|(name, _)| name == FILE)
                .map(|(_, data)| data.clone())
                .collect()
        };
        assert_eq!(files(&after), files(&before));
        assert_eq!(files(&after).len(), 2);
    }

    #[test]
    fn a_password_stays_marked_as_one() {
        let own = Own::new();
        write(
            &own,
            &[item(&[
                (TEXT, b"hunter2"),
                ("org.nspasteboard.ConcealedType", b""),
            ])],
        );
        own.paste_and_put_back();
        let types = own.0.types().unwrap();
        let types: Vec<_> = types.iter().map(|t| t.to_string()).collect();
        assert!(types.contains(&"org.nspasteboard.ConcealedType".to_string()));
        let text = own.0.stringForType(&NSString::from_str(TEXT)).unwrap();
        assert_eq!(text.to_string(), "hunter2");
    }

    #[test]
    fn what_is_only_promised_is_not_asked_for() {
        assert_eq!(worth_keeping("public.tiff", PROMISED), None);
        assert_eq!(worth_keeping("public.html", 0), Some(false));
        assert_eq!(worth_keeping("public.html", SYSTEM_TRANSLATED), None);
        assert_eq!(worth_keeping(TEXT, PROMISED), Some(true));
        assert_eq!(worth_keeping(FILE, PROMISED), Some(true));
        assert_eq!(
            worth_keeping("com.apple.pasteboard.promised-file-url", 0),
            None
        );
    }

    #[test]
    fn what_is_too_big_to_keep_is_left_out() {
        let own = Own::new();
        let big = vec![7u8; MOST_BYTES + 1];
        write(&own, &[item(&[("public.tiff", &big), (TEXT, b"a chart")])]);
        let kept = Kept::from(&own.0).unwrap();
        assert!(kept.holds_text());
        assert!(!kept.holds(&["public.tiff"]));
    }

    #[test]
    fn an_empty_clipboard_keeps_nothing() {
        let own = Own::new();
        own.0.clearContents();
        assert_eq!(Kept::from(&own.0), None);
    }
}
