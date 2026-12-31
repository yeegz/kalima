//! Phase 0 of meetings: record the microphone and the computer's own sound
//! side by side for a few seconds, write each to a WAV, and report levels.
//!
//! It answers the questions the meetings MVP depends on before any of it is
//! built: does the system-audio tap open on this machine, does the
//! permission prompt appear, is the captured sound clean, and does the
//! microphone keep working while the tap runs.
//!
//! System audio uses cpal's loopback: opening an *input* stream on an
//! *output* device creates a Core Audio process tap on macOS 14.2+ and a
//! WASAPI loopback stream on Windows. This path never goes through the
//! recording manager, so `mute_while_recording` cannot silence the sound it
//! is trying to capture. The meetings path must keep that property.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use handy_recorder::{AudioChunk, Recorder, RecorderConfig, Sink};
use rodio::cpal::{
    self,
    traits::{DeviceTrait, HostTrait, StreamTrait},
    FromSample, SizedSample,
};
use serde::Serialize;
use specta::Type;
use tauri::AppHandle;

/// Shortest and longest test, in seconds.
const MIN_SECONDS: u32 = 3;
const MAX_SECONDS: u32 = 60;
const DEFAULT_SECONDS: u32 = 10;

/// Below this peak a channel is reported as silent.
const SILENT_PEAK: f32 = 0.002;

#[derive(Serialize, Type, Debug, Clone, Default)]
pub struct ChannelReport {
    /// The device the channel recorded from.
    pub device: Option<String>,
    /// The WAV written for it.
    pub path: Option<String>,
    pub sample_rate: u32,
    pub channels: u16,
    /// Seconds of audio actually captured.
    pub seconds: f32,
    /// Peak and RMS level, 0 to 1.
    pub peak: f32,
    pub rms: f32,
    /// True when the channel captured nothing above the noise floor.
    pub silent: bool,
    /// Why the channel could not record, in plain words.
    pub error: Option<String>,
}

#[derive(Serialize, Type, Debug, Clone)]
pub struct SystemAudioTestReport {
    pub mic: ChannelReport,
    pub system: ChannelReport,
    /// Folder holding both WAVs.
    pub folder: String,
    /// The OS version, where known ("14.4.1").
    pub os_version: Option<String>,
    /// False when this OS is too old for system audio capture.
    pub system_audio_supported: bool,
}

/// What one channel collected while the test ran.
#[derive(Default)]
pub(crate) struct Capture {
    pub(crate) samples: Vec<f32>,
    pub(crate) sample_rate: u32,
    pub(crate) channels: u16,
    pub(crate) device: Option<String>,
    pub(crate) error: Option<String>,
}

#[tauri::command]
#[specta::specta]
pub async fn run_system_audio_test(
    app: AppHandle,
    seconds: Option<u32>,
) -> Result<SystemAudioTestReport, String> {
    let seconds = seconds
        .unwrap_or(DEFAULT_SECONDS)
        .clamp(MIN_SECONDS, MAX_SECONDS);
    let folder = crate::portable::app_data_dir(&app)
        .map_err(|e| e.to_string())?
        .join("diagnostics");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;

    let os_version = os_version();
    let system_audio_supported = system_audio_supported(os_version.as_deref());

    let (mic, system) = tauri::async_runtime::spawn_blocking(move || {
        record_both(Duration::from_secs(seconds as u64), system_audio_supported)
    })
    .await
    .map_err(|e| e.to_string())?;

    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let mic_path = folder.join(["system-audio-test-", &stamp, "-mic.wav"].concat());
    let sys_path = folder.join(["system-audio-test-", &stamp, "-system.wav"].concat());

    Ok(SystemAudioTestReport {
        mic: finish(mic, &mic_path),
        system: finish(system, &sys_path),
        folder: folder.to_string_lossy().into_owned(),
        os_version,
        system_audio_supported,
    })
}

/// Opens both streams, records for `duration`, and returns what each caught.
/// Streams are built and dropped on this one thread: cpal streams are not
/// `Send` on every platform.
fn record_both(duration: Duration, system_supported: bool) -> (Capture, Capture) {
    let host = crate::audio_toolkit::get_cpal_host();

    let mic_buf = Arc::new(Mutex::new(Capture::default()));
    let sys_buf = Arc::new(Mutex::new(Capture::default()));

    let mic_stream = match host.default_input_device() {
        Some(device) => open(&device, false, mic_buf.clone()),
        None => Err("No microphone found.".to_string()),
    };
    let sys_stream = if system_supported {
        match host.default_output_device() {
            Some(device) => open(&device, true, sys_buf.clone()),
            None => Err("No sound output device found.".to_string()),
        }
    } else {
        Err(unsupported_message())
    };

    if let Err(e) = &mic_stream {
        mic_buf.lock().unwrap().error = Some(e.clone());
    }
    if let Err(e) = &sys_stream {
        sys_buf.lock().unwrap().error = Some(e.clone());
    }

    if mic_stream.is_ok() || sys_stream.is_ok() {
        std::thread::sleep(duration);
    }
    drop(mic_stream);
    drop(sys_stream);

    let take = |buf: Arc<Mutex<Capture>>| std::mem::take(&mut *buf.lock().unwrap());
    (take(mic_buf), take(sys_buf))
}

/// Opens an input stream on `device`. With `loopback`, `device` is an output
/// device and cpal records what it plays.
#[cfg(target_os = "macos")]
fn has_input(device: &cpal::Device) -> bool {
    device
        .supported_input_configs()
        .map(|mut configs| configs.next().is_some())
        .unwrap_or(false)
}

/// Records until dropped.
pub(crate) struct Recording {
    // The cpal stream or the recorder. First, so nothing reads from a tap that
    // is gone.
    _stream: Box<dyn std::any::Any>,
    #[cfg(target_os = "macos")]
    _tap: Option<crate::system_tap::Tap>,
}

pub(crate) fn open(
    device: &cpal::Device,
    loopback: bool,
    buf: Arc<Mutex<Capture>>,
) -> Result<Recording, String> {
    // A device that also records (a USB headset, an audio interface) would be
    // opened as a microphone: its sound is tapped another way.
    #[cfg(target_os = "macos")]
    if loopback && has_input(device) {
        let name = crate::audio_toolkit::audio::output_device_name(device);
        let (tapped, tap) = crate::system_tap::open(&crate::audio_toolkit::get_cpal_host())?;
        let stream = open_stream(&tapped, false, buf.clone())?;
        buf.lock().unwrap_or_else(|e| e.into_inner()).device = name;
        return Ok(Recording {
            _stream: Box::new(stream),
            _tap: Some(tap),
        });
    }
    Ok(Recording {
        _stream: Box::new(open_stream(device, loopback, buf)?),
        #[cfg(target_os = "macos")]
        _tap: None,
    })
}

/// The microphone by the name it has in Settings, through handy-recorder as in
/// dictation. For Linux: there cpal only has ALSA's names. The system's
/// default when it isn't there or doesn't open.
pub(crate) fn open_listed(
    wanted: Option<&str>,
    buf: Arc<Mutex<Capture>>,
) -> Result<Recording, String> {
    let chosen = wanted.and_then(|name| {
        let devices = handy_recorder::list_input_devices()
            .map_err(|e| log::warn!("Could not list the microphones: {e}"))
            .ok()?;
        devices.into_iter().find(|d| d.name == name).map(|d| d.id)
    });
    let open = |device: Option<String>| {
        let errors = buf.clone();
        // At its own rate, with all its channels.
        let config = RecorderConfig {
            device,
            ..RecorderConfig::default()
        };
        Recorder::open_with_failure_handler(config, move |e| {
            if let Ok(mut b) = errors.lock() {
                b.error
                    .get_or_insert_with(|| ["Stream error: ", &e.to_string()].concat());
            }
        })
    };
    let recorder = match chosen {
        Some(id) => open(Some(id)).or_else(|e| {
            log::warn!("{wanted:?} didn't open ({e}); using the default microphone");
            open(None)
        }),
        None => open(None),
    }
    .map_err(|e| describe_build_error(&e.to_string(), false))?;

    {
        let mut b = buf.lock().unwrap();
        b.device = Some(recorder.info().device.name.clone());
        b.sample_rate = recorder.info().format.sample_rate;
        b.channels = recorder.info().format.channels;
    }
    recorder
        .start(Keep(buf))
        .map_err(|e| ["The microphone would not start: ", &e.to_string()].concat())?;
    Ok(Recording {
        _stream: Box::new(recorder),
        #[cfg(target_os = "macos")]
        _tap: None,
    })
}

/// Keeps what a recorder hears, without the silence that fills its last chunk.
struct Keep(Arc<Mutex<Capture>>);

impl Sink for Keep {
    fn process_chunk(&mut self, chunk: AudioChunk<'_>) {
        let real = chunk.valid_frames * chunk.channels as usize;
        if let Ok(mut b) = self.0.lock() {
            b.samples.extend_from_slice(&chunk.samples[..real]);
        }
    }
}

fn open_stream(
    device: &cpal::Device,
    loopback: bool,
    buf: Arc<Mutex<Capture>>,
) -> Result<cpal::Stream, String> {
    let name = crate::audio_toolkit::audio::output_device_name(device);
    let supported = if loopback {
        device.default_output_config()
    } else {
        device.default_input_config()
    }
    .map_err(|e| ["Could not read the device format: ", &e.to_string()].concat())?;

    {
        let mut b = buf.lock().unwrap();
        b.device = name;
        b.sample_rate = supported.sample_rate();
        b.channels = supported.channels();
    }

    let config: cpal::StreamConfig = supported.config();
    let built = match supported.sample_format() {
        cpal::SampleFormat::F32 => build::<f32>(device, &config, buf),
        cpal::SampleFormat::I16 => build::<i16>(device, &config, buf),
        cpal::SampleFormat::I32 => build::<i32>(device, &config, buf),
        cpal::SampleFormat::U16 => build::<u16>(device, &config, buf),
        other => return Err(["Unsupported sample format: ", &other.to_string()].concat()),
    };
    let stream = built.map_err(|e| describe_build_error(&e.to_string(), loopback))?;

    stream
        .play()
        .map_err(|e| ["The stream would not start: ", &e.to_string()].concat())?;
    Ok(stream)
}

fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    buf: Arc<Mutex<Capture>>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let errors = buf.clone();
    device.build_input_stream(
        config.clone(),
        move |data: &[T], _| {
            if let Ok(mut b) = buf.lock() {
                b.samples.extend(data.iter().map(|s| s.to_sample::<f32>()));
            }
        },
        move |err| note_error(&errors, &err),
        None,
    )
}

/// Keeps what ended a stream. A glitch on a busy computer, or a system that
/// gives no better priority, doesn't end it: the sound goes on after both.
fn note_error(buf: &Mutex<Capture>, err: &cpal::Error) {
    if matches!(
        err.kind(),
        cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied
    ) {
        log::debug!("Sound capture goes on after: {err}");
        return;
    }
    if let Ok(mut b) = buf.lock() {
        b.error
            .get_or_insert_with(|| ["Stream error: ", &err.to_string()].concat());
    }
}

/// Writes the WAV and measures levels.
fn finish(capture: Capture, path: &Path) -> ChannelReport {
    let mut report = ChannelReport {
        device: capture.device,
        sample_rate: capture.sample_rate,
        channels: capture.channels,
        error: capture.error,
        ..Default::default()
    };
    if capture.samples.is_empty() || capture.channels == 0 || capture.sample_rate == 0 {
        report.silent = true;
        if report.error.is_none() {
            report.error = Some("No audio arrived from this device.".into());
        }
        return report;
    }

    let (peak, rms) = levels(&capture.samples);
    report.peak = peak;
    report.rms = rms;
    report.silent = peak < SILENT_PEAK;
    report.seconds =
        capture.samples.len() as f32 / (capture.sample_rate as f32 * capture.channels as f32);

    match write_wav(
        path,
        &capture.samples,
        capture.sample_rate,
        capture.channels,
    ) {
        Ok(()) => report.path = Some(path.to_string_lossy().into_owned()),
        Err(e) => {
            report
                .error
                .get_or_insert_with(|| ["Could not save the recording: ", &e].concat());
        }
    }
    report
}

/// Peak and RMS over all samples, each 0 to 1.
fn levels(samples: &[f32]) -> (f32, f32) {
    if samples.is_empty() {
        return (0.0, 0.0);
    }
    let mut peak = 0f32;
    let mut sum = 0f64;
    for s in samples {
        peak = peak.max(s.abs());
        sum += (*s as f64) * (*s as f64);
    }
    let rms = (sum / samples.len() as f64).sqrt() as f32;
    (peak.min(1.0), rms.min(1.0))
}

fn write_wav(path: &Path, samples: &[f32], sample_rate: u32, channels: u16) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(path, spec).map_err(|e| e.to_string())?;
    for s in samples {
        writer.write_sample(*s).map_err(|e| e.to_string())?;
    }
    writer.finalize().map_err(|e| e.to_string())
}

fn describe_build_error(raw: &str, loopback: bool) -> String {
    if loopback {
        [
            "System audio could not be opened (",
            raw,
            "). On a Mac, allow Kalima in System Settings › Privacy & Security › Screen & System Audio Recording.",
        ]
        .concat()
    } else {
        ["The microphone could not be opened (", raw, ")."].concat()
    }
}

/// Whether another app is playing something, loud or not. Asked when the
/// computer's sound comes in silent: macOS sends silence, and no error, when
/// it hasn't been allowed.
#[cfg(target_os = "macos")]
pub(crate) fn something_plays() -> bool {
    use std::ffi::c_void;

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }
    #[link(name = "CoreAudio", kind = "framework")]
    extern "C" {
        fn AudioObjectGetPropertyDataSize(
            object: u32,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
        ) -> i32;
        fn AudioObjectGetPropertyData(
            object: u32,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
            data: *mut c_void,
        ) -> i32;
    }
    const SYSTEM: u32 = 1;
    let address = |selector: &[u8; 4]| Address {
        selector: u32::from_be_bytes(*selector),
        scope: u32::from_be_bytes(*b"glob"),
        element: 0,
    };
    let number = |object: u32, selector: &[u8; 4]| -> Option<u32> {
        let (mut value, mut size) = (0u32, 4u32);
        // SAFETY: both properties are 32-bit, and `size` says so.
        let status = unsafe {
            AudioObjectGetPropertyData(
                object,
                &address(selector),
                0,
                std::ptr::null(),
                &mut size,
                (&mut value as *mut u32).cast(),
            )
        };
        (status == 0 && size == 4).then_some(value)
    };
    // kAudioHardwarePropertyProcessObjectList
    let list = address(b"prs#");
    let mut size = 0u32;
    // SAFETY: only writes the size.
    let status =
        unsafe { AudioObjectGetPropertyDataSize(SYSTEM, &list, 0, std::ptr::null(), &mut size) };
    if status != 0 {
        return false;
    }
    let mut processes = vec![0u32; size as usize / 4];
    size = processes.len() as u32 * 4;
    // SAFETY: the buffer holds `size` bytes; it writes back how many it used.
    let status = unsafe {
        AudioObjectGetPropertyData(
            SYSTEM,
            &list,
            0,
            std::ptr::null(),
            &mut size,
            processes.as_mut_ptr().cast(),
        )
    };
    if status != 0 {
        return false;
    }
    processes.truncate(size as usize / 4);
    // kAudioProcessPropertyPID, kAudioProcessPropertyIsRunningOutput
    processes.into_iter().any(|p| {
        number(p, b"ppid") != Some(std::process::id()) && number(p, b"piro").is_some_and(|r| r != 0)
    })
}

/// Only macOS stays silent about it.
#[cfg(not(target_os = "macos"))]
pub(crate) fn something_plays() -> bool {
    false
}

fn unsupported_message() -> String {
    if cfg!(target_os = "macos") {
        "Recording system audio needs macOS 14.2 or later.".into()
    } else {
        "Recording system audio is not supported on this system yet.".into()
    }
}

/// The OS version string, where cheap to read.
pub(crate) fn os_version() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .ok()?;
        let v = String::from_utf8(out.stdout).ok()?.trim().to_string();
        (!v.is_empty()).then_some(v)
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// Whether this OS can capture system audio through cpal's loopback.
pub(crate) fn system_audio_supported(os_version: Option<&str>) -> bool {
    if cfg!(target_os = "macos") {
        os_version.is_some_and(macos_at_least_14_2)
    } else {
        cfg!(target_os = "windows")
    }
}

/// True for macOS 14.2 and later ("14.2", "14.4.1", "15.0", "27.1").
fn macos_at_least_14_2(version: &str) -> bool {
    let mut parts = version.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    major > 14 || (major == 14 && minor >= 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recorders_sound_is_kept_without_its_filling() {
        let kept = Arc::new(Mutex::new(Capture::default()));
        let mut sink = Keep(kept.clone());
        let mut hear = |samples: &[f32], valid_frames| {
            sink.process_chunk(AudioChunk {
                samples,
                sample_rate: 48_000,
                channels: 2,
                valid_frames,
            })
        };
        hear(&[0.1, 0.2, 0.3, 0.4], 2);
        hear(&[0.5, 0.6, 0.0, 0.0], 1);
        assert_eq!(kept.lock().unwrap().samples, [0.1, 0.2, 0.3, 0.4, 0.5, 0.6]);
    }

    #[test]
    fn macos_version_gate() {
        assert!(!macos_at_least_14_2("13.6"));
        assert!(!macos_at_least_14_2("14.1.2"));
        assert!(macos_at_least_14_2("14.2"));
        assert!(macos_at_least_14_2("14.4.1"));
        assert!(macos_at_least_14_2("15.0"));
        assert!(macos_at_least_14_2("27.2"));
        assert!(!macos_at_least_14_2(""));
    }

    #[test]
    fn a_glitch_is_not_the_end_of_a_stream() {
        let buf = Mutex::new(Capture::default());
        note_error(&buf, &cpal::ErrorKind::Xrun.into());
        note_error(&buf, &cpal::ErrorKind::RealtimeDenied.into());
        assert_eq!(buf.lock().unwrap().error, None);
        note_error(&buf, &cpal::ErrorKind::DeviceNotAvailable.into());
        assert!(buf.lock().unwrap().error.is_some());
    }

    #[test]
    fn levels_of_silence_and_a_tone() {
        assert_eq!(levels(&[]), (0.0, 0.0));
        assert_eq!(levels(&[0.0; 100]), (0.0, 0.0));
        let (peak, rms) = levels(&[0.5, -0.5, 0.5, -0.5]);
        assert!((peak - 0.5).abs() < 1e-6);
        assert!((rms - 0.5).abs() < 1e-6);
    }

    #[test]
    fn empty_capture_reports_why() {
        let r = finish(Capture::default(), Path::new("/nonexistent/x.wav"));
        assert!(r.silent);
        assert!(r.path.is_none());
        assert!(r.error.is_some());
    }

    #[test]
    fn writes_a_readable_wav() {
        let dir = std::env::temp_dir().join(format!("kalima-sat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("tone.wav");
        let samples: Vec<f32> = (0..4800).map(|i| ((i as f32) * 0.05).sin() * 0.3).collect();
        let r = finish(
            Capture {
                samples,
                sample_rate: 48_000,
                channels: 1,
                device: Some("Test".into()),
                error: None,
            },
            &path,
        );
        assert!(!r.silent);
        assert!((r.seconds - 0.1).abs() < 1e-3);
        let reader = hound::WavReader::open(&path).unwrap();
        assert_eq!(reader.spec().sample_rate, 48_000);
        assert_eq!(reader.len(), 4800);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
