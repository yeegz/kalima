//! The computer's sound when it plays through a device that also records, a
//! USB headset say. cpal opens such a device as a microphone, so this makes
//! the tap itself: everything the computer plays, whichever device plays it.

use objc2::{rc::Retained, AnyThread};
use objc2_core_audio::{
    AudioHardwareCreateAggregateDevice, AudioHardwareCreateProcessTap,
    AudioHardwareDestroyAggregateDevice, AudioHardwareDestroyProcessTap, AudioObjectID,
    CATapDescription, CATapMuteBehavior,
};
use objc2_core_foundation::CFDictionary;
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSObject, NSString};
use rodio::cpal::{
    self,
    traits::{DeviceTrait, HostTrait},
};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

/// Gone from the system when dropped.
pub struct Tap {
    tap: AudioObjectID,
    device: AudioObjectID,
}

impl Drop for Tap {
    fn drop(&mut self) {
        // SAFETY: both were made by `open` and are only destroyed here.
        unsafe {
            if self.device != 0 {
                AudioHardwareDestroyAggregateDevice(self.device);
            }
            AudioHardwareDestroyProcessTap(self.tap);
        }
    }
}

fn text(s: &str) -> Retained<NSObject> {
    Retained::into_super(NSString::from_str(s))
}

fn yes() -> Retained<NSObject> {
    Retained::into_super(Retained::into_super(NSNumber::new_bool(true)))
}

fn dictionary(
    entries: &[(&str, Retained<NSObject>)],
) -> Retained<NSDictionary<NSString, NSObject>> {
    let keys: Vec<_> = entries.iter().map(|e| NSString::from_str(e.0)).collect();
    let keys: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let values: Vec<_> = entries.iter().map(|e| e.1.clone()).collect();
    NSDictionary::from_retained_objects(&keys, &values)
}

/// A device to record from that hears all the computer plays, and the tap to
/// keep for as long.
pub fn open(host: &cpal::Host) -> Result<(cpal::Device, Tap), String> {
    static MADE: AtomicU32 = AtomicU32::new(0);
    let name = format!(
        "com.yeegz.kalima.tap.{}.{}",
        std::process::id(),
        MADE.fetch_add(1, Ordering::Relaxed)
    );

    // SAFETY: plain Core Audio calls, with objects that outlive them.
    let (tap, uuid) = unsafe {
        let tap = CATapDescription::initStereoGlobalTapButExcludeProcesses(
            CATapDescription::alloc(),
            &NSArray::new(),
        );
        // It still plays for them too.
        tap.setMuteBehavior(CATapMuteBehavior::Unmuted);
        tap.setName(&NSString::from_str(&name));
        tap.setPrivate(true);
        let mut id: AudioObjectID = 0;
        let status = AudioHardwareCreateProcessTap(Some(&tap), &mut id);
        if status != 0 {
            return Err(format!(
                "The computer's sound could not be opened ({status})."
            ));
        }
        (
            Tap { tap: id, device: 0 },
            tap.UUID().UUIDString().to_string(),
        )
    };
    let mut tap = tap;

    let sub = dictionary(&[("uid", text(&uuid)), ("drift", yes())]);
    let taps: Retained<NSArray<NSDictionary<NSString, NSObject>>> =
        NSArray::from_retained_slice(&[sub]);
    let taps: Retained<NSObject> = Retained::into_super(taps);
    let about = dictionary(&[
        ("name", text(&name)),
        ("uid", text(&name)),
        ("taps", taps),
        ("tapautostart", yes()),
        ("private", yes()),
    ]);
    // SAFETY: NSDictionary is a CFDictionary; `device` is written on success.
    let status = unsafe {
        let about: &CFDictionary = &*(&*about as *const NSDictionary<_, _>).cast();
        AudioHardwareCreateAggregateDevice(about, NonNull::from(&mut tap.device))
    };
    if status != 0 {
        tap.device = 0;
        return Err(format!(
            "The computer's sound could not be opened ({status})."
        ));
    }

    // It takes a moment to be there for others to find.
    let since = Instant::now();
    loop {
        let found = host.devices().ok().and_then(|mut all| {
            all.find(|d| d.id().is_ok_and(|id| id.to_string().contains(&name)))
        });
        if let Some(device) = found.filter(|d| d.default_input_config().is_ok()) {
            return Ok((device, tap));
        }
        if since.elapsed() > Duration::from_secs(2) {
            return Err("The computer's sound could not be opened.".to_string());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::cpal::traits::StreamTrait;
    use std::sync::{Arc, Mutex};

    /// The device it makes is there, records, and is gone when dropped. Hears
    /// silence unless whoever runs it may record the computer's sound.
    #[test]
    #[ignore = "opens the computer's sound"]
    fn makes_a_device_and_takes_it_away() {
        let host = crate::audio_toolkit::get_cpal_host();
        let count = || host.devices().unwrap().count();
        let before = count();
        let (device, tap) = open(&host).unwrap();
        let config = device.default_input_config().unwrap();
        println!(
            "{} Hz, {} channels",
            config.sample_rate(),
            config.channels()
        );
        let heard = Arc::new(Mutex::new((0usize, 0f32)));
        let into = heard.clone();
        let stream = device
            .build_input_stream(
                config.into(),
                move |data: &[f32], _: &_| {
                    let mut h = into.lock().unwrap();
                    h.0 += data.len();
                    h.1 = data.iter().fold(h.1, |m, s| m.max(s.abs()));
                },
                |e| println!("{e}"),
                None,
            )
            .unwrap();
        stream.play().unwrap();
        std::thread::sleep(Duration::from_secs(3));
        println!("samples and loudest: {:?}", heard.lock().unwrap());
        assert!(heard.lock().unwrap().0 > 0);
        drop(stream);
        drop(tap);
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(count(), before);
    }
}
