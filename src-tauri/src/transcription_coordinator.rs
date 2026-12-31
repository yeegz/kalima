use crate::actions::ACTION_MAP;
use crate::managers::audio::AudioRecordingManager;
use crate::settings::ShortcutActivation;
use log::{debug, error, warn};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use tauri_specta::Event;

const DEBOUNCE: Duration = Duration::from_millis(30);
const RELEASE_GRACE: Duration = Duration::from_millis(50);

/// A press this soon after a take lost its microphone was meant to stop it.
const LATE_STOP: Duration = Duration::from_secs(1);

/// The key of a take that lost its microphone is still held down.
static KEY_LEFT_DOWN: AtomicBool = AtomicBool::new(false);
/// How long the words wait for that key to come up.
const KEY_UP_WAIT: Duration = Duration::from_secs(10);
/// Ctrl, Alt and Space are let go one after another, and the first one up
/// counts as the shortcut's release.
const KEYS_APART: Duration = Duration::from_millis(200);

/// Waits until the key of a take that lost its microphone is let go: with a
/// modifier still down, the paste keys would be another shortcut.
pub(crate) fn wait_for_key_up() {
    let since = Instant::now();
    let held = || KEY_LEFT_DOWN.load(Ordering::SeqCst) && since.elapsed() < KEY_UP_WAIT;
    // Asked again after the pause: X11 repeats a held key as up and down.
    while held() {
        while held() {
            thread::sleep(Duration::from_millis(25));
        }
        thread::sleep(KEYS_APART);
    }
}

/// Recording phase events for windows that follow along (onboarding's Try it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum RecordingPhase {
    /// Recording began.
    Started,
    /// The key came up before the hold threshold (or the binding toggles):
    /// recording stays on until the next press.
    Locked,
    /// Recording ended; transcription follows.
    Stopped,
    /// The session was cancelled.
    Cancelled,
}

#[derive(Clone, Debug, Serialize, Deserialize, Type, tauri_specta::Event)]
pub struct RecordingStateEvent {
    pub phase: RecordingPhase,
}

fn emit_recording_phase(app: &AppHandle, phase: RecordingPhase) {
    if let Err(e) = (RecordingStateEvent { phase }).emit(app) {
        warn!("Failed to emit recording state {phase:?}: {e}");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PttAction {
    Passthrough,
    DeferRelease,
    CancelRelease,
}

/// A key-up deferred by `RELEASE_GRACE` so a synthesized X11 auto-repeat
/// press can cancel it (#1539). When the grace elapses the hold is resolved
/// by [`CoordinatorState::finish_hold`] (recording) or
/// [`CoordinatorState::finish_pending_hold`] (press remembered while busy).
struct PendingRelease {
    binding_id: String,
    hotkey_string: String,
    deadline: Instant,
    /// When the key actually went up. The hold duration is measured to this
    /// instant, not to the grace expiry.
    released_at: Instant,
    /// Holds at least this long stop recording; shorter ones lock it on.
    /// Push-to-talk passes zero so every release stops.
    hold_threshold: Duration,
    /// Holds shorter than this drop the take (push-to-talk's accidental tap).
    discard_below: Duration,
}

/// A press that arrived while the pipeline was still busy processing the
/// previous transcription. Toggle-style triggers (SIGUSR2, CLI flags, some
/// pedal setups) flip state on every edge, so dropping a busy press desyncs
/// the parity: the next edge starts a recording nobody will ever stop.
struct PendingPress {
    binding_id: String,
    hotkey_string: String,
    /// The real key-down time, so a hold that straddles the drain is still
    /// measured from when the user pressed, not from when recording began.
    pressed_at: Instant,
    /// The recording will start locked on when the pipeline drains: set from
    /// the start for toggle, and for hold-or-toggle once the key came back up
    /// within the threshold (a tap). An unlocked pending press is a key we
    /// believe is still held.
    locked: bool,
}

impl PendingPress {
    fn remembered(&self) -> Remembered {
        if self.locked {
            Remembered::Locked
        } else {
            Remembered::Held
        }
    }
}

/// What kind of press is already waiting for the pipeline to drain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Remembered {
    /// The key is still down as far as we know.
    Held,
    /// A toggle press or a classified tap: it will start a locked session.
    Locked,
}

/// Bookkeeping for the key press that started the current recording.
struct Hold {
    pressed_at: Instant,
    /// Recording outlives the key: the next press stops it, releases are
    /// ignored. Always set for toggle; set for hold-or-toggle once a release
    /// has been classified as a tap.
    locked: bool,
}

/// What still comes for a take that lost its microphone, and must not start
/// another one.
#[derive(Debug, PartialEq, Eq)]
enum Leftover {
    /// The key is held: its auto-repeats, and letting go of it. `up` is when
    /// it last came up.
    Key {
        binding_id: String,
        up: Option<Instant>,
    },
    /// The press that was to stop it, just too late.
    Stop { binding_id: String, until: Instant },
}

/// What to do with an input that arrives while the pipeline is busy
/// (`Stage::Processing`). `remembered` is the press for the same binding
/// already waiting for the pipeline to drain, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BusyAction {
    /// Ignore the input entirely.
    Ignore,
    /// Remember the press; start recording when the pipeline finishes.
    Remember,
    /// This press cancels a previously remembered press: two presses during
    /// one busy window net to no-op, exactly as a press stops a locked
    /// session once recording.
    Forget,
}

fn classify_busy_input(
    is_pressed: bool,
    mode: ShortcutActivation,
    remembered: Option<Remembered>,
) -> BusyAction {
    use ShortcutActivation::*;
    match (mode, is_pressed, remembered) {
        // Toggle: presses alternate remember/forget to preserve parity.
        (Toggle, true, Some(_)) => BusyAction::Forget,
        (Toggle, true, None) => BusyAction::Remember,
        // Toggle mode ignores releases.
        (Toggle, false, _) => BusyAction::Ignore,
        // Hold modes: a press while busy means the user is holding the key —
        // start as soon as the pipeline drains. A press on a queued tap stops
        // it (parity); a press while the key is already down is a repeat.
        (PushToTalk | HoldOrToggle, true, None) => BusyAction::Remember,
        (PushToTalk | HoldOrToggle, true, Some(Remembered::Locked)) => BusyAction::Forget,
        (PushToTalk | HoldOrToggle, true, Some(Remembered::Held)) => BusyAction::Ignore,
        // Releases of a held pending press are deferred by the grace window
        // before reaching here and resolved by `finish_pending_hold`; any
        // other release (no press remembered, or already locked) is noise.
        (PushToTalk | HoldOrToggle, false, _) => BusyAction::Ignore,
    }
}

/// Pipeline lifecycle.
#[derive(Debug, PartialEq, Eq)]
enum Stage {
    Idle,
    Recording(String), // binding_id
    Processing,
}

/// A keyboard/signal edge for a transcribe binding.
struct InputEvent {
    binding_id: String,
    hotkey_string: String,
    is_pressed: bool,
    mode: ShortcutActivation,
    /// Hold-or-toggle: minimum press duration that counts as a hold.
    hold_threshold: Duration,
    /// External triggers (SIGUSR2, CLI flags) rather than physical keys.
    /// They fire on every edge by design and must never be debounced —
    /// dropping one desyncs toggle parity and wedges recording on.
    external: bool,
    /// Push-to-talk from a real key: a tap shorter than the hold threshold
    /// drops the take instead of transcribing a blip.
    drop_taps: bool,
    /// When the sender observed the edge, not when the coordinator thread
    /// dequeues it. The coordinator executes `Effect::Start` inline, and the
    /// first activation after startup spends hundreds of milliseconds
    /// initializing the microphone; a release queued behind that block must
    /// still be measured from the real key-up, or a short tap classifies as
    /// a hold and the just-started recording stops with zero samples
    /// (#2089). The loop passes this as the `now` of `on_input`.
    received_at: Instant,
}

impl InputEvent {
    // A lone Command also starts other apps' shortcuts. Wait briefly for
    // key-up before opening CoreAudio. Preserve the original press timestamp.
    fn command_guard(&self) -> Duration {
        if self.is_pressed
            && self.binding_id == "transcribe"
            && matches!(
                self.hotkey_string.as_str(),
                "command_right" | "command_left" | "command"
            )
        {
            self.effective_discard_below()
                .min(Duration::from_millis(85))
        } else {
            Duration::ZERO
        }
    }

    /// The hold duration at or above which a release stops recording.
    fn effective_hold_threshold(&self) -> Duration {
        match self.mode {
            ShortcutActivation::HoldOrToggle => self.hold_threshold,
            // Every release stops; toggle never defers releases at all.
            ShortcutActivation::PushToTalk | ShortcutActivation::Toggle => Duration::ZERO,
        }
    }

    /// Below this hold the take is dropped rather than transcribed.
    fn effective_discard_below(&self) -> Duration {
        match self.mode {
            // Push-to-talk: a key let go sooner than Settings' hold threshold
            // was a tap, not speech (a modifier brushed on the way to a
            // shortcut, say). The take is dropped: nothing is transcribed.
            // Capped at 250 ms, so a quick "yes" or "ok" still counts.
            ShortcutActivation::PushToTalk if self.drop_taps && !self.external => {
                self.hold_threshold.min(Duration::from_millis(250))
            }
            _ => Duration::ZERO,
        }
    }
}

/// A side effect decided by [`CoordinatorState`]; the coordinator thread is
/// the only executor. Keeping decisions pure lets tests drive the exact
/// production transitions without a Tauri `AppHandle` or real timers.
#[derive(Debug, PartialEq, Eq)]
enum Effect {
    Start {
        binding_id: String,
        hotkey_string: String,
    },
    Stop {
        binding_id: String,
        hotkey_string: String,
    },
    /// A push-to-talk tap: end the take without transcribing it.
    Discard { binding_id: String },
}

/// Commands processed sequentially by the coordinator thread.
enum Command {
    Input(InputEvent),
    /// A click on the bar.
    BarClick,
    Cancel {
        recording_was_active: bool,
    },
    ProcessingFinished,
    MicrophoneLost,
}

// Only defer idle starts. A release during the guard consumes both edges.
// Cancel and competing commands take precedence over an unconfirmed press.
fn guard_command_press(rx: &mpsc::Receiver<Command>, cmd: Command, idle: bool) -> Option<Command> {
    match cmd {
        Command::Input(input) if idle && !input.command_guard().is_zero() => {
            let deadline = input.received_at + input.command_guard();
            loop {
                match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                    Ok(Command::Input(edge)) if edge.binding_id == input.binding_id => {
                        if edge.is_pressed {
                            continue;
                        }
                        debug!(
                            "Command guard dropped short tap ({:?}) for '{}'",
                            edge.received_at
                                .saturating_duration_since(input.received_at),
                            input.binding_id
                        );
                        break None;
                    }
                    // Nothing is recording: neither has a say in this press.
                    Ok(Command::ProcessingFinished | Command::MicrophoneLost) => continue,
                    Ok(other) => break Some(other),
                    Err(mpsc::RecvTimeoutError::Timeout) => break Some(Command::Input(input)),
                    Err(mpsc::RecvTimeoutError::Disconnected) => return None,
                }
            }
        }
        other => Some(other),
    }
}

/// Decide whether a key-up should be deferred (so auto-repeat can cancel it)
/// or a key-down cancels a deferred release. `hold_to_talk` is whether a
/// release currently ends the session: true for push-to-talk and for an
/// unlocked hold-or-toggle session, false for toggle and a locked session.
/// `held_binding` is the binding whose key we believe is down — the one
/// recording, or the one remembered while the pipeline is busy.
fn classify_ptt_event(
    pending_release_binding: Option<&str>,
    is_pressed: bool,
    hold_to_talk: bool,
    binding_id: &str,
    held_binding: Option<&str>,
) -> PttAction {
    if !hold_to_talk {
        return PttAction::Passthrough;
    }

    if is_pressed {
        if pending_release_binding == Some(binding_id) {
            PttAction::CancelRelease
        } else {
            PttAction::Passthrough
        }
    } else if held_binding == Some(binding_id) && pending_release_binding.is_none() {
        PttAction::DeferRelease
    } else {
        PttAction::Passthrough
    }
}

/// Pure lifecycle state machine: owns every transition decision (release
/// grace, hold-vs-tap classification, debounce, busy-pipeline
/// remember/forget, cancel, drain). Produces [`Effect`]s instead of touching
/// the app, so unit tests exercise the real production logic.
///
/// All three activation modes run through one machine. A recording starts on
/// key-down in every mode; what differs is how it ends:
///
/// * push-to-talk — every release stops (hold threshold of zero)
/// * toggle — releases are ignored, the next press stops (locked from the start)
/// * hold-or-toggle — a release after a long hold stops; a release after a
///   short tap locks the session, and the next press stops
struct CoordinatorState {
    stage: Stage,
    hold: Option<Hold>,
    last_press: Option<Instant>,
    pending_release: Option<PendingRelease>,
    pending_press: Option<PendingPress>,
    leftover: Option<Leftover>,
}

impl CoordinatorState {
    fn new() -> Self {
        Self {
            stage: Stage::Idle,
            hold: None,
            last_press: None,
            pending_release: None,
            pending_press: None,
            leftover: None,
        }
    }

    /// Deadline of the deferred release, if any — drives `recv_timeout`.
    fn grace_deadline(&self) -> Option<Instant> {
        self.pending_release.as_ref().map(|p| p.deadline)
    }

    /// Whether the current session (recording, or remembered for the drain)
    /// outlives the key, so releases are ignored and the next press ends it.
    fn is_locked(&self) -> bool {
        self.hold.as_ref().is_some_and(|h| h.locked)
            || self.pending_press.as_ref().is_some_and(|p| p.locked)
    }

    /// A recording is running and outlives its key (a tap, or toggle mode).
    fn is_recording_locked(&self) -> bool {
        matches!(self.stage, Stage::Recording(_)) && self.hold.as_ref().is_some_and(|h| h.locked)
    }

    /// Whether the key of a take that lost its microphone is still down.
    fn key_left_down(&self) -> bool {
        matches!(self.leftover, Some(Leftover::Key { up: None, .. }))
    }

    /// Whether `input` belongs to a take that lost its microphone.
    fn is_leftover(&mut self, input: &InputEvent, now: Instant) -> bool {
        match &mut self.leftover {
            Some(Leftover::Key { binding_id, up })
                if *binding_id == input.binding_id && !input.external =>
            {
                if !input.is_pressed {
                    *up = Some(now);
                    return true;
                }
                // X11 repeats a held key as up and down again, at once.
                if up.is_none_or(|up| now.saturating_duration_since(up) < RELEASE_GRACE) {
                    *up = None;
                    return true;
                }
                self.leftover = None;
                false
            }
            Some(Leftover::Stop { binding_id, until })
                if *binding_id == input.binding_id && input.is_pressed =>
            {
                let late = now < *until;
                self.leftover = None;
                late
            }
            _ => false,
        }
    }

    fn on_input(&mut self, input: InputEvent, now: Instant) -> Option<Effect> {
        if self.is_leftover(&input, now) {
            debug!(
                "Ignoring input for '{}': the microphone ended its take",
                input.binding_id
            );
            return None;
        }

        let pending_release_binding = self
            .pending_release
            .as_ref()
            .map(|pending| pending.binding_id.as_str());
        let held_binding = match &self.stage {
            Stage::Recording(id) => Some(id.as_str()),
            Stage::Processing => self.pending_press.as_ref().map(|p| p.binding_id.as_str()),
            Stage::Idle => None,
        };
        let hold_to_talk = input.mode != ShortcutActivation::Toggle && !self.is_locked();

        match classify_ptt_event(
            pending_release_binding,
            input.is_pressed,
            hold_to_talk,
            &input.binding_id,
            held_binding,
        ) {
            PttAction::CancelRelease => {
                self.pending_release = None;
                return None;
            }
            PttAction::DeferRelease => {
                self.pending_release = Some(PendingRelease {
                    hold_threshold: input.effective_hold_threshold(),
                    discard_below: input.effective_discard_below(),
                    binding_id: input.binding_id,
                    hotkey_string: input.hotkey_string,
                    deadline: now + RELEASE_GRACE,
                    released_at: now,
                });
                return None;
            }
            PttAction::Passthrough => {}
        }

        // Debounce rapid-fire press events (key repeat / double-tap).
        // Releases in the hold modes are deferred above to absorb X11 auto-repeat.
        // External triggers are exempt: each one is a deliberate edge from the
        // user's own integration, and dropping it desyncs toggle parity.
        if input.is_pressed && !input.external && input.binding_id != HANDS_FREE_BINDING {
            if self
                .last_press
                .is_some_and(|t| now.duration_since(t) < DEBOUNCE)
            {
                debug!("Debounced press for '{}'", input.binding_id);
                return None;
            }
            self.last_press = Some(now);
        }

        // A busy pipeline can't accept lifecycle changes now: classify the
        // input against any already-remembered press instead of dropping it
        // silently.
        if let Stage::Processing = self.stage {
            // Only one press can be remembered. Once a binding has claimed it,
            // inputs for a different binding are ignored — the same rule as a
            // different binding pressed while recording — rather than silently
            // replacing the remembered press and breaking its parity.
            if let Some(pending) = &self.pending_press {
                if pending.binding_id != input.binding_id {
                    debug!(
                        "Ignoring input for '{}': '{}' is already pending",
                        input.binding_id, pending.binding_id
                    );
                    return None;
                }
            }
            let remembered = self.pending_press.as_ref().map(|p| p.remembered());
            match classify_busy_input(input.is_pressed, input.mode, remembered) {
                BusyAction::Remember => {
                    debug!(
                        "Remembering press for '{}': pipeline busy",
                        input.binding_id
                    );
                    self.pending_press = Some(PendingPress {
                        // Toggle never ends on a release: locked from the start.
                        locked: input.mode == ShortcutActivation::Toggle,
                        binding_id: input.binding_id,
                        hotkey_string: input.hotkey_string,
                        pressed_at: now,
                    });
                }
                BusyAction::Forget => {
                    debug!("Forgetting remembered press for '{}'", input.binding_id);
                    self.pending_press = None;
                }
                BusyAction::Ignore => {
                    debug!("Ignoring input for '{}': pipeline busy", input.binding_id);
                }
            }
            return None;
        }

        if input.is_pressed {
            match &self.stage {
                Stage::Idle => {
                    // Toggle never ends on a release: locked from the start.
                    let locked = input.mode == ShortcutActivation::Toggle;
                    return Some(self.begin_recording(
                        input.binding_id,
                        input.hotkey_string,
                        now,
                        locked,
                    ));
                }
                // Hands-free pressed while talking with the hold key (fn, then
                // Space): the same recording carries on, locked on, and the
                // next hands-free or talk-key press ends it.
                Stage::Recording(id)
                    if input.binding_id == HANDS_FREE_BINDING && id == "transcribe" =>
                {
                    self.stage = Stage::Recording(input.binding_id);
                    self.pending_release = None;
                    if let Some(hold) = self.hold.as_mut() {
                        hold.locked = true;
                    }
                    return None;
                }
                // The talk key ends a hands-free recording too.
                Stage::Recording(id)
                    if id == HANDS_FREE_BINDING && input.binding_id == "transcribe" =>
                {
                    let id = id.clone();
                    return Some(self.begin_processing(id, input.hotkey_string));
                }
                Stage::Recording(id) if id == &input.binding_id => {
                    // A locked session ends on the next press. In toggle mode
                    // every press ends it, even if the recording began under a
                    // hold mode (the setting changed mid-recording) — otherwise
                    // nothing but Escape could stop it.
                    if self.is_locked() || input.mode == ShortcutActivation::Toggle {
                        return Some(self.begin_processing(input.binding_id, input.hotkey_string));
                    }
                    // The key is still held (its release will end this
                    // recording), so a repeated press means nothing.
                    debug!("Ignoring press for '{}': key is held", input.binding_id);
                }
                _ => debug!(
                    "Ignoring press for '{}': another binding is recording",
                    input.binding_id
                ),
            }
        } else if hold_to_talk
            && matches!(&self.stage, Stage::Recording(id) if id == &input.binding_id)
        {
            // A release that was not deferred (one is already pending for this
            // binding): resolve it immediately rather than dropping it.
            let threshold = input.effective_hold_threshold();
            let discard_below = input.effective_discard_below();
            return self.finish_hold(
                input.binding_id,
                input.hotkey_string,
                now,
                threshold,
                discard_below,
            );
        }
        None
    }

    /// The `RELEASE_GRACE` window elapsed with no cancelling press arriving:
    /// resolve the deferred release against whatever that binding's key was
    /// holding — the live recording, or a press remembered while busy.
    fn on_grace_expired(&mut self) -> Option<Effect> {
        let pending = self.pending_release.take()?;
        match &self.stage {
            Stage::Recording(id) if *id == pending.binding_id => self.finish_hold(
                pending.binding_id,
                pending.hotkey_string,
                pending.released_at,
                pending.hold_threshold,
                pending.discard_below,
            ),
            Stage::Processing => {
                self.finish_pending_hold(&pending);
                None
            }
            _ => None,
        }
    }

    /// A press remembered while the pipeline was busy has been released for
    /// real, still before the drain. A completed hold has nothing left to
    /// start; a tap queues a locked session so the drain starts it — the
    /// same hold-vs-tap rule as [`CoordinatorState::finish_hold`].
    fn finish_pending_hold(&mut self, release: &PendingRelease) {
        let Some(pending) = self
            .pending_press
            .as_mut()
            .filter(|p| p.binding_id == release.binding_id)
        else {
            return;
        };
        let held = release
            .released_at
            .saturating_duration_since(pending.pressed_at);
        if held < release.hold_threshold {
            debug!(
                "Tap ({held:?}) for '{}' while busy: will start locked on when the pipeline drains",
                release.binding_id
            );
            pending.locked = true;
        } else {
            debug!(
                "Forgetting remembered press for '{}': released after a {held:?} hold while busy",
                release.binding_id
            );
            self.pending_press = None;
        }
    }

    /// The key that started the current recording has been released for real.
    /// A hold at least `threshold` long stops recording; anything shorter was a
    /// tap, which locks the session on until the next press. In push-to-talk
    /// a hold shorter than `discard_below` drops the take instead.
    fn finish_hold(
        &mut self,
        binding_id: String,
        hotkey_string: String,
        released_at: Instant,
        threshold: Duration,
        discard_below: Duration,
    ) -> Option<Effect> {
        let held = self
            .hold
            .as_ref()
            .map(|h| released_at.saturating_duration_since(h.pressed_at))
            // No hold bookkeeping means we cannot tell a tap from a hold;
            // stopping is the safe reading (it is what push-to-talk always did).
            .unwrap_or(Duration::MAX);
        if held < discard_below {
            debug!("Tap ({held:?}) for '{binding_id}': too short to be speech, dropped");
            self.stage = Stage::Idle;
            self.hold = None;
            self.pending_release = None;
            return Some(Effect::Discard { binding_id });
        }
        if held >= threshold {
            return Some(self.begin_processing(binding_id, hotkey_string));
        }
        if let Some(hold) = &mut self.hold {
            debug!("Tap ({held:?}) for '{binding_id}': recording locked on until the next press");
            hold.locked = true;
        }
        None
    }

    /// A click on the bar starts a hands-free take, or ends the take that is
    /// running on its own, whichever shortcut began it. While a key is held,
    /// letting go ends the take, so a click does nothing.
    fn on_bar_click(&mut self, now: Instant) -> Option<Effect> {
        let source = "bar".to_string();
        // Meant to end the take that just lost its microphone.
        if matches!(&self.leftover, Some(Leftover::Stop { until, .. }) if now < *until) {
            self.leftover = None;
            return None;
        }
        match &self.stage {
            Stage::Idle => {
                Some(self.begin_recording(HANDS_FREE_BINDING.to_string(), source, now, true))
            }
            Stage::Recording(id) if self.is_recording_locked() => {
                let id = id.clone();
                Some(self.begin_processing(id, source))
            }
            Stage::Recording(_) | Stage::Processing => None,
        }
    }

    /// The microphone is gone, so the take ends here, as if its key had been
    /// let go or its stop pressed. `lost` tells whether it is this take's
    /// microphone, and is asked only while one is recording.
    fn on_microphone_lost(&mut self, now: Instant, lost: impl FnOnce() -> bool) -> Option<Effect> {
        let Stage::Recording(id) = &self.stage else {
            return None;
        };
        if !lost() {
            return None;
        }
        let binding_id = id.clone();
        let locked = self.is_recording_locked();
        // A release waiting out its grace is the key coming up already.
        let up = self.pending_release.take().map(|p| p.released_at);
        self.leftover = Some(if locked {
            Leftover::Stop {
                binding_id: binding_id.clone(),
                until: now + LATE_STOP,
            }
        } else {
            Leftover::Key {
                binding_id: binding_id.clone(),
                up,
            }
        });
        Some(self.begin_processing(binding_id, "microphone lost".to_string()))
    }

    fn on_cancel(&mut self, recording_was_active: bool) {
        self.pending_release = None;
        // An explicit cancel abandons any remembered start too — the user
        // asked for silence, not a deferred recording.
        self.pending_press = None;
        // Don't reset during processing — wait for the pipeline to finish.
        if !matches!(self.stage, Stage::Processing)
            && (recording_was_active || matches!(self.stage, Stage::Recording(_)))
        {
            self.stage = Stage::Idle;
            self.hold = None;
        }
    }

    fn on_processing_finished(&mut self) -> Option<Effect> {
        self.stage = Stage::Idle;
        self.hold = None;
        let pending = self.pending_press.take()?;
        debug!(
            "Pipeline drained; starting remembered press for '{}'",
            pending.binding_id
        );
        Some(self.begin_recording(
            pending.binding_id,
            pending.hotkey_string,
            pending.pressed_at,
            pending.locked,
        ))
    }

    /// Reconcile the optimistic `Stage::Recording` after the executor reports
    /// whether recording actually began (microphone access can be denied).
    fn on_start_result(&mut self, binding_id: &str, started: bool) {
        if !started && matches!(&self.stage, Stage::Recording(id) if id == binding_id) {
            self.stage = Stage::Idle;
            self.hold = None;
        }
    }

    /// Optimistic transition to `Recording`; rolled back via
    /// [`CoordinatorState::on_start_result`] if the effect fails to start
    /// recording for real.
    fn begin_recording(
        &mut self,
        binding_id: String,
        hotkey_string: String,
        pressed_at: Instant,
        locked: bool,
    ) -> Effect {
        self.stage = Stage::Recording(binding_id.clone());
        self.hold = Some(Hold { pressed_at, locked });
        Effect::Start {
            binding_id,
            hotkey_string,
        }
    }

    fn begin_processing(&mut self, binding_id: String, hotkey_string: String) -> Effect {
        self.stage = Stage::Processing;
        self.hold = None;
        Effect::Stop {
            binding_id,
            hotkey_string,
        }
    }
}

/// Serialises all transcription lifecycle events through a single thread
/// to eliminate race conditions between keyboard shortcuts, signals, and
/// the async transcribe-paste pipeline. The thread is a thin shell: it
/// transports commands to the pure [`CoordinatorState`] and executes the
/// returned [`Effect`]s.
pub struct TranscriptionCoordinator {
    tx: Sender<Command>,
}

pub fn is_transcribe_binding(id: &str) -> bool {
    id == "transcribe"
        || id == "transcribe_with_post_process"
        || id == HANDS_FREE_BINDING
        || id == crate::kalima_shortcuts::TRANSLATE_BINDING
        || id == crate::kalima_shortcuts::EDIT_SELECTION_BINDING
}

/// Kalima's "Hands-free" shortcut (fn Space by default): press once to start,
/// again to stop. Pressed while the talk key is held, it keeps that recording
/// going after the talk key is let go.
pub const HANDS_FREE_BINDING: &str = "hands_free";

impl TranscriptionCoordinator {
    pub fn new(app: AppHandle) -> Self {
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut state = CoordinatorState::new();

                loop {
                    let cmd = if let Some(deadline) = state.grace_deadline() {
                        match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                            Ok(cmd) => cmd,
                            Err(mpsc::RecvTimeoutError::Timeout) => {
                                let was_locked = state.is_recording_locked();
                                if let Some(effect) = state.on_grace_expired() {
                                    run_effect(&app, &mut state, effect);
                                }
                                if !was_locked && state.is_recording_locked() {
                                    emit_recording_phase(&app, RecordingPhase::Locked);
                                }
                                continue;
                            }
                            Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        }
                    } else {
                        match rx.recv() {
                            Ok(cmd) => cmd,
                            Err(_) => break,
                        }
                    };

                    let Some(cmd) =
                        guard_command_press(&rx, cmd, matches!(state.stage, Stage::Idle))
                    else {
                        continue;
                    };
                    let was_locked = state.is_recording_locked();
                    match cmd {
                        Command::Input(input) => {
                            // Hold durations are measured edge-to-edge via the
                            // sender's stamp, so time spent blocked in a prior
                            // effect (first-activation mic init) cannot turn a
                            // tap into a hold (#2089).
                            let now = input.received_at;
                            let effect = state.on_input(input, now);
                            KEY_LEFT_DOWN.store(state.key_left_down(), Ordering::SeqCst);
                            if let Some(effect) = effect {
                                run_effect(&app, &mut state, effect);
                            }
                        }
                        Command::BarClick => {
                            if let Some(effect) = state.on_bar_click(Instant::now()) {
                                run_effect(&app, &mut state, effect);
                            }
                        }
                        Command::Cancel {
                            recording_was_active,
                        } => {
                            // A cancel while transcribing ends the take too.
                            let busy =
                                recording_was_active || matches!(state.stage, Stage::Processing);
                            state.on_cancel(recording_was_active);
                            if busy {
                                emit_recording_phase(&app, RecordingPhase::Cancelled);
                            }
                        }
                        Command::ProcessingFinished => {
                            if let Some(effect) = state.on_processing_finished() {
                                run_effect(&app, &mut state, effect);
                            }
                        }
                        Command::MicrophoneLost => {
                            let effect = state.on_microphone_lost(Instant::now(), || {
                                app.try_state::<Arc<AudioRecordingManager>>()
                                    .is_some_and(|rm| rm.recording_lost_microphone())
                            });
                            KEY_LEFT_DOWN.store(state.key_left_down(), Ordering::SeqCst);
                            if let Some(effect) = effect {
                                warn!("The microphone was lost; ending the take");
                                run_effect(&app, &mut state, effect);
                            }
                        }
                    }
                    if !was_locked && state.is_recording_locked() {
                        emit_recording_phase(&app, RecordingPhase::Locked);
                    }
                }
                debug!("Transcription coordinator exited");
            }));
            if let Err(e) = result {
                error!(
                    "Transcription coordinator panicked: {}",
                    crate::managers::transcription::panic_payload_message(e.as_ref())
                );
            }
        });

        Self { tx }
    }

    /// Send a keyboard input event for a transcribe binding. `hold_threshold`
    /// only matters for [`ShortcutActivation::HoldOrToggle`].
    pub fn send_input(
        &self,
        binding_id: &str,
        hotkey_string: &str,
        is_pressed: bool,
        mode: ShortcutActivation,
        hold_threshold: Duration,
    ) {
        self.send(
            binding_id,
            hotkey_string,
            is_pressed,
            mode,
            hold_threshold,
            false,
        );
    }

    /// Send an external trigger (SIGUSR2, CLI flag). Always a toggle press,
    /// always exempt from debounce — see [`InputEvent::external`].
    pub fn send_external_input(&self, binding_id: &str, source: &str) {
        self.send(
            binding_id,
            source,
            true,
            ShortcutActivation::Toggle,
            Duration::ZERO,
            true,
        );
    }

    fn send(
        &self,
        binding_id: &str,
        hotkey_string: &str,
        is_pressed: bool,
        mode: ShortcutActivation,
        hold_threshold: Duration,
        external: bool,
    ) {
        if self
            .tx
            .send(Command::Input(InputEvent {
                binding_id: binding_id.to_string(),
                hotkey_string: hotkey_string.to_string(),
                is_pressed,
                mode,
                hold_threshold,
                external,
                drop_taps: !external,
                received_at: Instant::now(),
            }))
            .is_err()
        {
            warn!("Transcription coordinator channel closed");
        }
    }

    /// The bar was clicked: see [`CoordinatorState::on_bar_click`].
    pub fn notify_bar_click(&self) {
        if self.tx.send(Command::BarClick).is_err() {
            warn!("Transcription coordinator channel closed");
        }
    }

    pub fn notify_cancel(&self, recording_was_active: bool) {
        if self
            .tx
            .send(Command::Cancel {
                recording_was_active,
            })
            .is_err()
        {
            warn!("Transcription coordinator channel closed");
        }
    }

    pub fn notify_processing_finished(&self) {
        if self.tx.send(Command::ProcessingFinished).is_err() {
            warn!("Transcription coordinator channel closed");
        }
    }

    /// See [`CoordinatorState::on_microphone_lost`]. Never blocks.
    pub fn notify_microphone_lost(&self) {
        if self.tx.send(Command::MicrophoneLost).is_err() {
            warn!("Transcription coordinator channel closed");
        }
    }
}

fn run_effect(app: &AppHandle, state: &mut CoordinatorState, effect: Effect) {
    match effect {
        Effect::Start {
            binding_id,
            hotkey_string,
        } => {
            let started = start(app, &binding_id, &hotkey_string);
            state.on_start_result(&binding_id, started);
            if started {
                emit_recording_phase(app, RecordingPhase::Started);
            }
        }
        Effect::Stop {
            binding_id,
            hotkey_string,
        } => {
            stop(app, &binding_id, &hotkey_string);
            emit_recording_phase(app, RecordingPhase::Stopped);
        }
        Effect::Discard { binding_id } => {
            debug!("Dropping the take for '{binding_id}'");
            // The state is idle already. A cancel sent to this thread from here
            // would land after a press that is waiting, and end that new take.
            crate::utils::abandon_current_operation(app);
            emit_recording_phase(app, RecordingPhase::Cancelled);
        }
    }
}

/// Execute a start effect; returns whether recording actually began, so the
/// state machine can roll back its optimistic transition on failure.
fn start(app: &AppHandle, binding_id: &str, hotkey_string: &str) -> bool {
    let Some(action) = ACTION_MAP.get(binding_id) else {
        warn!("No action in ACTION_MAP for '{binding_id}'");
        return false;
    };
    action.start(app, binding_id, hotkey_string);
    let recording = app
        .try_state::<Arc<AudioRecordingManager>>()
        .is_some_and(|a| a.is_recording());
    if !recording {
        debug!("Start for '{binding_id}' did not begin recording; staying idle");
    }
    recording
}

fn stop(app: &AppHandle, binding_id: &str, hotkey_string: &str) {
    let Some(action) = ACTION_MAP.get(binding_id) else {
        warn!("No action in ACTION_MAP for '{binding_id}'");
        return;
    };
    action.stop(app, binding_id, hotkey_string);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_to_talk_release_while_recording_defers_release() {
        assert_eq!(
            classify_ptt_event(None, false, true, "transcribe", Some("transcribe")),
            PttAction::DeferRelease
        );
    }

    #[test]
    fn push_to_talk_press_matching_pending_release_cancels_release() {
        assert_eq!(
            classify_ptt_event(
                Some("transcribe"),
                true,
                true,
                "transcribe",
                Some("transcribe")
            ),
            PttAction::CancelRelease
        );
    }

    #[test]
    fn toggle_mode_press_and_release_pass_through() {
        assert_eq!(
            classify_ptt_event(
                Some("transcribe"),
                true,
                false,
                "transcribe",
                Some("transcribe")
            ),
            PttAction::Passthrough
        );
        assert_eq!(
            classify_ptt_event(None, false, false, "transcribe", Some("transcribe")),
            PttAction::Passthrough
        );
    }

    #[test]
    fn press_for_different_binding_than_pending_release_passes_through() {
        assert_eq!(
            classify_ptt_event(
                Some("transcribe"),
                true,
                true,
                "transcribe_with_post_process",
                Some("transcribe")
            ),
            PttAction::Passthrough
        );
    }

    #[test]
    fn press_matching_pending_release_cancels_without_recording_state() {
        assert_eq!(
            classify_ptt_event(Some("transcribe"), true, true, "transcribe", None),
            PttAction::CancelRelease
        );
    }

    // ---------------------------------------------------------------------
    // Busy-pipeline input classification.
    //
    // Toggle-style triggers (SIGUSR2, CLI flags, pedals that signal on both
    // edges) flip state on every edge. Dropping a press that arrives while
    // the previous pipeline is still processing desyncs the parity: the next
    // edge then starts a recording no one will stop, leaving the overlay
    // waiting for input with the button long released.
    // ---------------------------------------------------------------------

    #[test]
    fn toggle_press_during_processing_remembers_start() {
        assert_eq!(
            classify_busy_input(true, ShortcutActivation::Toggle, None),
            BusyAction::Remember
        );
    }

    #[test]
    fn second_toggle_press_during_processing_forgets_press() {
        assert_eq!(
            classify_busy_input(true, ShortcutActivation::Toggle, Some(Remembered::Locked)),
            BusyAction::Forget
        );
    }

    #[test]
    fn toggle_release_during_processing_is_ignored() {
        assert_eq!(
            classify_busy_input(false, ShortcutActivation::Toggle, None),
            BusyAction::Ignore
        );
        assert_eq!(
            classify_busy_input(false, ShortcutActivation::Toggle, Some(Remembered::Locked)),
            BusyAction::Ignore
        );
    }

    #[test]
    fn hold_modes_classify_busy_inputs_by_pending_state() {
        let cases = [
            (true, None, BusyAction::Remember),
            (true, Some(Remembered::Held), BusyAction::Ignore),
            (true, Some(Remembered::Locked), BusyAction::Forget),
            (false, None, BusyAction::Ignore),
            (false, Some(Remembered::Held), BusyAction::Ignore),
            (false, Some(Remembered::Locked), BusyAction::Ignore),
        ];

        for mode in [
            ShortcutActivation::PushToTalk,
            ShortcutActivation::HoldOrToggle,
        ] {
            for (is_pressed, remembered, expected) in cases {
                assert_eq!(classify_busy_input(is_pressed, mode, remembered), expected);
            }
        }
    }

    /// Toggle parity across a busy window: an odd number of presses remembers
    /// one start, each further press flips the remembered press off/on again.
    #[test]
    fn toggle_presses_alternate_remember_and_forget_while_busy() {
        let mut remembered = None;
        for expected in [
            BusyAction::Remember,
            BusyAction::Forget,
            BusyAction::Remember,
        ] {
            let action = classify_busy_input(true, ShortcutActivation::Toggle, remembered);
            assert_eq!(action, expected);
            remembered = (action == BusyAction::Remember).then_some(Remembered::Locked);
        }
        assert!(remembered.is_some());
    }

    // ---------------------------------------------------------------------
    // Sequence-level regression coverage for issue #1539.
    //
    // Under X11 key auto-repeat, holding a push-to-talk key does not emit one
    // long press. It emits the initial press followed by a stream of
    // synthesized release/press pairs, then a single genuine release on key-up.
    // Before the fix, every synthesized release passed straight through and
    // stopped recording, so holding the key "rapidly toggled" recording on and
    // off. The fix defers each release for a short grace window and cancels it
    // when the matching auto-repeat press arrives.
    //
    // The unit tests above assert the classifiers in isolation. The harness
    // below drives the real `CoordinatorState` through whole event sequences
    // — the same `on_input` / `on_grace_expired` handlers the coordinator
    // thread runs — so a burst can be exercised deterministically without a
    // Tauri AppHandle or real timers, and the tests can never drift from the
    // production transitions.
    // ---------------------------------------------------------------------

    const BINDING: &str = "transcribe";

    #[derive(Clone, Copy)]
    enum Ev {
        /// A key-down event (real initial press or a synthesized auto-repeat press).
        Press,
        /// A key-up event (synthesized auto-repeat release or the genuine key-up).
        Release,
        /// The `RELEASE_GRACE` window elapsed with no cancelling press arriving.
        Grace,
    }

    struct DriveResult {
        starts: u32,
        stops: u32,
        stage: Stage,
    }

    #[test]
    fn only_guard_physical_command_holds() {
        let mut input = ptt_input(true);
        input.binding_id = "transcribe".into();
        input.hotkey_string = "command_right".into();
        input.hold_threshold = Duration::from_millis(300);
        input.drop_taps = true;
        assert_eq!(input.command_guard(), Duration::from_millis(85));
        let (tx, rx) = mpsc::channel();
        let make_press = || {
            Command::Input(InputEvent {
                binding_id: "transcribe".into(),
                hotkey_string: "command_right".into(),
                hold_threshold: Duration::from_millis(300),
                drop_taps: true,
                ..ptt_input(true)
            })
        };
        tx.send(Command::Input(InputEvent {
            binding_id: "transcribe".into(),
            ..ptt_input(false)
        }))
        .unwrap();
        assert!(guard_command_press(&rx, make_press(), true).is_none());
        tx.send(Command::Cancel {
            recording_was_active: false,
        })
        .unwrap();
        assert!(matches!(
            guard_command_press(&rx, make_press(), true),
            Some(Command::Cancel { .. })
        ));
        assert!(
            matches!(guard_command_press(&rx, make_press(), true), Some(Command::Input(i)) if i.is_pressed)
        );
        input.external = true;
        assert!(input.command_guard().is_zero());
        input.external = false;
        input.mode = ShortcutActivation::Toggle;
        assert!(input.command_guard().is_zero());
        input.mode = ShortcutActivation::PushToTalk;
        input.hotkey_string = "command+space".into();
        assert!(input.command_guard().is_zero());
    }

    fn ptt_input(is_pressed: bool) -> InputEvent {
        InputEvent {
            binding_id: BINDING.to_string(),
            hotkey_string: BINDING.to_string(),
            is_pressed,
            mode: ShortcutActivation::PushToTalk,
            hold_threshold: Duration::ZERO,
            external: false,
            drop_taps: false,
            received_at: Instant::now(),
        }
    }

    /// Feeds an event sequence to a real [`CoordinatorState`] the way the
    /// coordinator thread would; effects are counted instead of executed.
    fn drive(events: &[Ev]) -> DriveResult {
        let mut state = CoordinatorState::new();
        let mut clock = Instant::now();
        let mut starts = 0u32;
        let mut stops = 0u32;

        for ev in events {
            // Auto-repeat events arrive a few ms apart, well inside DEBOUNCE.
            clock += Duration::from_millis(5);

            let effect = match ev {
                Ev::Grace => state.on_grace_expired(),
                Ev::Press | Ev::Release => {
                    state.on_input(ptt_input(matches!(ev, Ev::Press)), clock)
                }
            };
            match effect {
                Some(Effect::Start { .. }) => starts += 1,
                // A dropped tap ends the take too.
                Some(Effect::Stop { .. } | Effect::Discard { .. }) => stops += 1,
                None => {}
            }
        }

        DriveResult {
            starts,
            stops,
            stage: state.stage,
        }
    }

    /// Initial press plus several synthesized release/press pairs, as X11 emits
    /// while a push-to-talk key is held down.
    fn autorepeat_burst() -> Vec<Ev> {
        let mut events = vec![Ev::Press];
        for _ in 0..6 {
            events.push(Ev::Release);
            events.push(Ev::Press);
        }
        events
    }

    /// Regression for #1539: a burst of X11 auto-repeat release/press pairs must
    /// not stop recording. Before the fix the first synthesized release stopped
    /// recording immediately (stops == 1, stage left Recording), which produced
    /// the rapid on/off toggling. With the fix the releases are coalesced and
    /// recording stays continuously active for the whole burst.
    #[test]
    fn x11_autorepeat_burst_does_not_toggle_recording() {
        let result = drive(&autorepeat_burst());
        assert_eq!(result.starts, 1, "recording should start exactly once");
        assert_eq!(
            result.stops, 0,
            "synthesized auto-repeat releases must not stop recording mid-burst"
        );
        assert_eq!(
            result.stage,
            Stage::Recording(BINDING.to_string()),
            "recording must remain active across the entire auto-repeat burst"
        );
    }

    /// Complements the burst test: once the key is genuinely released and the
    /// grace window elapses with no re-press, recording stops exactly once. This
    /// proves the debounce only coalesces synthesized releases and does not wedge
    /// the coordinator or swallow the real key-up.
    #[test]
    fn genuine_release_after_grace_stops_recording_once() {
        let mut events = autorepeat_burst();
        events.push(Ev::Release); // genuine key-up
        events.push(Ev::Grace); // grace window elapses, no cancelling press
        let result = drive(&events);
        assert_eq!(result.starts, 1, "recording should start exactly once");
        assert_eq!(
            result.stops, 1,
            "a genuine release should stop recording exactly once"
        );
        assert_eq!(result.stage, Stage::Processing);
    }

    // ---------------------------------------------------------------------
    // Sequence-level coverage of the busy-pipeline and cancel paths, driven
    // through the real machine.
    // ---------------------------------------------------------------------

    /// PTT press while the pipeline is busy is remembered and starts recording
    /// once the pipeline drains.
    #[test]
    fn press_during_processing_starts_after_drain() {
        let mut state = CoordinatorState::new();
        let now = Instant::now();

        let effect = state.on_input(ptt_input(true), now);
        assert!(matches!(effect, Some(Effect::Start { .. })));

        let effect = state.on_input(ptt_input(false), now + Duration::from_millis(100));
        assert!(effect.is_none(), "release should be deferred, not fired");

        let effect = state.on_grace_expired();
        assert!(matches!(effect, Some(Effect::Stop { .. })));

        let effect = state.on_input(ptt_input(true), now + Duration::from_millis(200));
        assert!(effect.is_none(), "busy pipeline must remember, not start");

        let effect = state.on_processing_finished();
        assert!(
            matches!(effect, Some(Effect::Start { .. })),
            "remembered press should start once the pipeline drains"
        );
    }

    /// Two toggle presses inside one busy window net to no-op: nothing starts
    /// when the pipeline drains (toggle parity).
    #[test]
    fn toggle_presses_during_processing_net_noop_after_drain() {
        let mut state = CoordinatorState::new();
        let now = Instant::now();

        let effect = state.on_input(ptt_input(true), now);
        assert!(matches!(effect, Some(Effect::Start { .. })));
        let effect = state.on_input(ptt_input(false), now + Duration::from_millis(100));
        assert!(effect.is_none());
        let effect = state.on_grace_expired();
        assert!(matches!(effect, Some(Effect::Stop { .. })));

        let toggle = |state: &mut CoordinatorState, at: Instant| {
            state.on_input(
                InputEvent {
                    binding_id: BINDING.to_string(),
                    hotkey_string: BINDING.to_string(),
                    is_pressed: true,
                    mode: ShortcutActivation::Toggle,
                    hold_threshold: Duration::ZERO,
                    external: true,
                    drop_taps: false,
                    received_at: at,
                },
                at,
            )
        };

        let effect = toggle(&mut state, now + Duration::from_millis(200));
        assert!(effect.is_none());
        let effect = toggle(&mut state, now + Duration::from_millis(300));
        assert!(effect.is_none());

        let effect = state.on_processing_finished();
        assert!(
            effect.is_none(),
            "even number of busy toggle presses must not start recording"
        );
        assert_eq!(state.stage, Stage::Idle);
    }

    /// Cancel while processing abandons a remembered press: the pipeline drains
    /// to idle and nothing starts.
    #[test]
    fn cancel_during_processing_drops_remembered_press() {
        let mut state = CoordinatorState::new();
        let now = Instant::now();

        let effect = state.on_input(ptt_input(true), now);
        assert!(matches!(effect, Some(Effect::Start { .. })));
        let effect = state.on_input(ptt_input(false), now + Duration::from_millis(100));
        assert!(effect.is_none());
        let effect = state.on_grace_expired();
        assert!(matches!(effect, Some(Effect::Stop { .. })));

        let effect = state.on_input(ptt_input(true), now + Duration::from_millis(200));
        assert!(effect.is_none());

        state.on_cancel(false);
        assert_eq!(
            state.stage,
            Stage::Processing,
            "cancel must not reset mid-processing — the pipeline still finishes"
        );

        let effect = state.on_processing_finished();
        assert!(
            effect.is_none(),
            "cancelled session must not spawn a deferred recording"
        );
        assert_eq!(state.stage, Stage::Idle);
    }

    fn toggle_input(external: bool) -> InputEvent {
        toggle_input_for(BINDING, external)
    }

    fn toggle_input_for(binding_id: &str, external: bool) -> InputEvent {
        InputEvent {
            binding_id: binding_id.to_string(),
            hotkey_string: binding_id.to_string(),
            is_pressed: true,
            mode: ShortcutActivation::Toggle,
            hold_threshold: Duration::ZERO,
            external,
            drop_taps: false,
            received_at: Instant::now(),
        }
    }

    /// Start and stop one toggle recording so the machine sits in `Processing`.
    fn drive_into_processing(state: &mut CoordinatorState, now: Instant) {
        let effect = state.on_input(toggle_input(true), now);
        assert!(matches!(effect, Some(Effect::Start { .. })));
        let effect = state.on_input(toggle_input(true), now + Duration::from_millis(100));
        assert!(matches!(effect, Some(Effect::Stop { .. })));
        assert_eq!(state.stage, Stage::Processing);
    }

    const OTHER_BINDING: &str = "transcribe_with_post_process";

    /// Only one press can be pending. Once a binding has claimed it, a toggle
    /// for a different binding is ignored (as it is while recording) instead of
    /// replacing the remembered press, so the pending binding's parity holds:
    /// two transcribe toggles still net to no-op.
    #[test]
    fn different_binding_does_not_replace_pending_press() {
        let mut state = CoordinatorState::new();
        let now = Instant::now();
        drive_into_processing(&mut state, now);

        let at = |ms| now + Duration::from_millis(ms);
        assert!(state.on_input(toggle_input(true), at(200)).is_none());
        assert!(state
            .on_input(toggle_input_for(OTHER_BINDING, true), at(300))
            .is_none());
        assert!(state.on_input(toggle_input(true), at(400)).is_none());

        let effect = state.on_processing_finished();
        assert!(
            effect.is_none(),
            "two transcribe toggles net to no-op; the ignored post-process toggle must not start"
        );
        assert_eq!(state.stage, Stage::Idle);
    }

    /// The binding that claimed the pending press is the one that starts on
    /// drain, regardless of other bindings toggled in between.
    #[test]
    fn drain_starts_the_pending_binding_not_a_later_one() {
        let mut state = CoordinatorState::new();
        let now = Instant::now();
        drive_into_processing(&mut state, now);

        let at = |ms| now + Duration::from_millis(ms);
        assert!(state.on_input(toggle_input(true), at(200)).is_none());
        assert!(state
            .on_input(toggle_input_for(OTHER_BINDING, true), at(300))
            .is_none());

        match state.on_processing_finished() {
            Some(Effect::Start { binding_id, .. }) => assert_eq!(binding_id, BINDING),
            other => panic!("expected Start for '{BINDING}', got {other:?}"),
        }
    }

    /// External triggers fire on every edge by design (e.g. SIGUSR2 sent on
    /// both key press and release). Two edges inside the debounce window must
    /// both be honoured, or the parity desyncs and recording wedges on.
    #[test]
    fn external_edges_inside_debounce_window_are_not_dropped() {
        let mut state = CoordinatorState::new();
        let now = Instant::now();

        let effect = state.on_input(toggle_input(true), now);
        assert!(matches!(effect, Some(Effect::Start { .. })));

        let effect = state.on_input(toggle_input(true), now + Duration::from_millis(5));
        assert!(
            matches!(effect, Some(Effect::Stop { .. })),
            "second external edge inside DEBOUNCE must stop the recording"
        );
        assert_eq!(state.stage, Stage::Processing);
    }

    /// Physical keyboard presses keep the debounce: a repeat inside the window
    /// is still dropped and recording stays active.
    #[test]
    fn keyboard_press_inside_debounce_window_is_still_dropped() {
        let mut state = CoordinatorState::new();
        let now = Instant::now();

        let effect = state.on_input(toggle_input(false), now);
        assert!(matches!(effect, Some(Effect::Start { .. })));

        let effect = state.on_input(toggle_input(false), now + Duration::from_millis(5));
        assert!(
            effect.is_none(),
            "keyboard repeat inside DEBOUNCE must be debounced"
        );
        assert_eq!(state.stage, Stage::Recording(BINDING.to_string()));
    }

    /// If the start effect fails to begin recording (e.g. microphone access
    /// denied), the optimistic transition rolls back to idle.
    #[test]
    fn failed_start_rolls_back_to_idle() {
        let mut state = CoordinatorState::new();

        let effect = state.on_input(ptt_input(true), Instant::now());
        assert!(matches!(effect, Some(Effect::Start { .. })));

        state.on_start_result(BINDING, false);
        assert_eq!(state.stage, Stage::Idle);
    }

    // ---------------------------------------------------------------------
    // Hold-or-toggle (the combined mode from #147) and the two legacy modes,
    // driven through the real machine on a synthetic clock. Recording starts
    // on key-down in every mode; the tests pin how each mode ends it.
    // ---------------------------------------------------------------------

    const HOLD_THRESHOLD: Duration = Duration::from_millis(300);

    fn input_for(id: &str, mode: ShortcutActivation, is_pressed: bool) -> InputEvent {
        InputEvent {
            binding_id: id.to_string(),
            hotkey_string: id.to_string(),
            ..input(mode, is_pressed)
        }
    }

    #[test]
    fn a_bar_click_starts_a_take_and_the_next_one_ends_it() {
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        assert!(matches!(
            state.on_bar_click(t0),
            Some(Effect::Start { binding_id, .. }) if binding_id == super::HANDS_FREE_BINDING
        ));
        assert!(state.is_recording_locked());
        assert!(matches!(
            state.on_bar_click(t0 + ms(2000)),
            Some(Effect::Stop { binding_id, .. }) if binding_id == super::HANDS_FREE_BINDING
        ));
        // The words are being written: a third click does nothing.
        assert_eq!(state.on_bar_click(t0 + ms(2100)), None);
        assert_eq!(state.stage, Stage::Processing);
    }

    #[test]
    fn a_bar_click_ends_any_locked_take_but_never_a_held_one() {
        for id in ["transcribe", "translate"] {
            let mut state = CoordinatorState::new();
            let t0 = Instant::now();
            state.on_input(input_for(id, ShortcutActivation::Toggle, true), t0);
            assert!(matches!(
                state.on_bar_click(t0 + ms(900)),
                Some(Effect::Stop { binding_id, .. }) if binding_id == id
            ));
        }

        let mut held = CoordinatorState::new();
        let t0 = Instant::now();
        held.on_input(
            input_for("transcribe", ShortcutActivation::PushToTalk, true),
            t0,
        );
        assert_eq!(held.on_bar_click(t0 + ms(900)), None);
        assert_eq!(held.stage, Stage::Recording("transcribe".into()));
    }

    /// fn held, then Space: hands-free takes over the running recording, the
    /// fn release no longer stops it, and the next hands-free press does.
    #[test]
    fn hands_free_pressed_while_holding_talk_key_locks_recording() {
        let hold = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        assert!(matches!(
            state.on_input(input_for("transcribe", hold, true), t0),
            Some(Effect::Start { .. })
        ));
        assert_eq!(
            state.on_input(
                input_for(super::HANDS_FREE_BINDING, ShortcutActivation::Toggle, true),
                t0 + ms(10)
            ),
            None
        );
        assert_eq!(
            state.stage,
            Stage::Recording(super::HANDS_FREE_BINDING.into())
        );
        // fn let go long after the threshold: still recording.
        assert_eq!(
            state.on_input(input_for("transcribe", hold, false), t0 + ms(900)),
            None
        );
        assert_eq!(state.on_grace_expired(), None);
        assert_eq!(
            state.stage,
            Stage::Recording(super::HANDS_FREE_BINDING.into())
        );
        // Next hands-free press stops it.
        assert!(matches!(
            state.on_input(
                input_for(super::HANDS_FREE_BINDING, ShortcutActivation::Toggle, true),
                t0 + ms(3000)
            ),
            Some(Effect::Stop { .. })
        ));
    }

    /// Push-to-talk: a tap of the talk key (Right ⌘ brushed on the way to a
    /// shortcut) is dropped, not locked on and not transcribed.
    #[test]
    fn push_to_talk_tap_drops_the_take() {
        let ptt = ShortcutActivation::PushToTalk;
        let key = |pressed| InputEvent {
            drop_taps: true,
            ..input_for("transcribe", ptt, pressed)
        };
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        assert!(matches!(
            state.on_input(key(true), t0),
            Some(Effect::Start { .. })
        ));
        assert_eq!(state.on_input(key(false), t0 + ms(140)), None);
        assert_eq!(
            state.on_grace_expired(),
            Some(Effect::Discard {
                binding_id: "transcribe".into()
            })
        );
        assert_eq!(state.stage, Stage::Idle);
        assert!(!state.is_recording_locked());
        // The next press starts a fresh take.
        assert!(matches!(
            state.on_input(key(true), t0 + ms(1000)),
            Some(Effect::Start { .. })
        ));
    }

    /// Push-to-talk: holding past the tap stops on release, every time.
    #[test]
    fn push_to_talk_hold_stops_on_release() {
        let ptt = ShortcutActivation::PushToTalk;
        let key = |pressed| InputEvent {
            drop_taps: true,
            ..input_for("transcribe", ptt, pressed)
        };
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        state.on_input(key(true), t0);
        state.on_input(key(false), t0 + ms(400));
        assert!(matches!(
            state.on_grace_expired(),
            Some(Effect::Stop { .. })
        ));
        assert_eq!(state.stage, Stage::Processing);
    }

    /// Push-to-talk plus Hands-free: tap the talk key, nothing stays on; hold
    /// it and press Hands-free, and the take keeps going after the release.
    #[test]
    fn push_to_talk_hands_free_still_locks() {
        let ptt = ShortcutActivation::PushToTalk;
        let key = |pressed| InputEvent {
            drop_taps: true,
            ..input_for("transcribe", ptt, pressed)
        };
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        state.on_input(key(true), t0);
        state.on_input(
            input_for(super::HANDS_FREE_BINDING, ShortcutActivation::Toggle, true),
            t0 + ms(60),
        );
        assert_eq!(state.on_input(key(false), t0 + ms(120)), None);
        assert_eq!(state.on_grace_expired(), None);
        assert!(state.is_recording_locked());
    }

    /// Hands-free from idle starts locked; the talk key also ends it.
    #[test]
    fn hands_free_from_idle_stops_on_talk_key() {
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        assert!(matches!(
            state.on_input(
                input_for(super::HANDS_FREE_BINDING, ShortcutActivation::Toggle, true),
                t0
            ),
            Some(Effect::Start { .. })
        ));
        assert_eq!(
            state.on_input(
                input_for(super::HANDS_FREE_BINDING, ShortcutActivation::Toggle, false),
                t0 + ms(80)
            ),
            None
        );
        assert!(matches!(
            state.on_input(input_for("transcribe", ShortcutActivation::HoldOrToggle, true), t0 + ms(4000)),
            Some(Effect::Stop { binding_id, .. }) if binding_id == super::HANDS_FREE_BINDING
        ));
    }

    fn input(mode: ShortcutActivation, is_pressed: bool) -> InputEvent {
        InputEvent {
            binding_id: BINDING.to_string(),
            hotkey_string: BINDING.to_string(),
            is_pressed,
            mode,
            hold_threshold: HOLD_THRESHOLD,
            external: false,
            drop_taps: false,
            received_at: Instant::now(),
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// Hold-or-toggle: a key held past the threshold is push-to-talk — the
    /// (deferred) release stops recording.
    #[test]
    fn hold_or_toggle_long_hold_stops_on_release() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        assert!(matches!(
            state.on_input(input(mode, true), t0),
            Some(Effect::Start { .. })
        ));
        assert!(state.on_input(input(mode, false), t0 + ms(800)).is_none());
        assert!(
            matches!(state.on_grace_expired(), Some(Effect::Stop { .. })),
            "an 800ms hold must stop when its release grace elapses"
        );
        assert_eq!(state.stage, Stage::Processing);
    }

    /// Hold-or-toggle: a tap keeps recording (locked on); the next press stops.
    #[test]
    fn hold_or_toggle_tap_locks_recording_until_next_press() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        assert!(matches!(
            state.on_input(input(mode, true), t0),
            Some(Effect::Start { .. })
        ));
        assert!(state.on_input(input(mode, false), t0 + ms(120)).is_none());
        assert!(
            state.on_grace_expired().is_none(),
            "a 120ms tap must not stop recording"
        );
        assert_eq!(state.stage, Stage::Recording(BINDING.to_string()));
        assert!(state.is_locked());

        // Seconds later the user presses again to finish.
        assert!(matches!(
            state.on_input(input(mode, true), t0 + ms(5000)),
            Some(Effect::Stop { .. })
        ));
        assert_eq!(state.stage, Stage::Processing);
        // The release of that stopping press lands in the busy window and is
        // ignored, so nothing is remembered for the drain.
        assert!(state.on_input(input(mode, false), t0 + ms(5080)).is_none());
        assert!(state.on_processing_finished().is_none());
        assert_eq!(state.stage, Stage::Idle);
    }

    /// Regression for #2089: the first activation after startup blocks the
    /// coordinator thread in `Effect::Start` while the microphone initializes
    /// (~400ms in the report). A short tap whose release is queued behind
    /// that block must still classify as a tap. The loop therefore measures
    /// the hold from the sender's `received_at` stamps (edge-to-edge), never
    /// from its own dequeue time; this drives the machine with exactly those
    /// stamps. Before the fix the release was stamped at dequeue — after the
    /// init — so a 150ms tap measured past the 300ms threshold, the
    /// just-started recording stopped on the spot, and the transcription
    /// came back empty.
    #[test]
    fn auto_mode_tap_survives_first_activation_start_latency() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        let mut press = input(mode, true);
        press.received_at = t0;
        assert!(matches!(
            state.on_input(press, t0),
            Some(Effect::Start { .. })
        ));

        // The user taps: the key really goes up 150ms in, while the
        // coordinator is still blocked initializing the microphone. The
        // release carries the edge time, not the much later dequeue time.
        let mut release = input(mode, false);
        release.received_at = t0 + ms(150);
        assert!(state.on_input(release, t0 + ms(150)).is_none());
        assert!(
            state.on_grace_expired().is_none(),
            "a 150ms tap measured edge-to-edge must not stop the recording"
        );
        assert_eq!(state.stage, Stage::Recording(BINDING.to_string()));
        assert!(state.is_locked(), "the tap must lock the session on");

        // The next press — long after the drain of that empty start — is what
        // ends the session, per tap semantics.
        let mut stop_press = input(mode, true);
        stop_press.received_at = t0 + ms(5000);
        assert!(matches!(
            state.on_input(stop_press, t0 + ms(5000)),
            Some(Effect::Stop { .. })
        ));
    }

    /// Hold-or-toggle: a locked session ignores stray releases — only a press
    /// ends it.
    #[test]
    fn hold_or_toggle_locked_session_ignores_release() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        state.on_input(input(mode, true), t0);
        state.on_input(input(mode, false), t0 + ms(100));
        assert!(state.on_grace_expired().is_none());
        assert!(state.is_locked());

        assert!(state.on_input(input(mode, false), t0 + ms(900)).is_none());
        assert!(
            state.grace_deadline().is_none(),
            "no release may be deferred once locked"
        );
        assert_eq!(state.stage, Stage::Recording(BINDING.to_string()));
    }

    /// Hold-or-toggle: while the key is genuinely held, extra presses do not
    /// stop the recording (that is the release's job).
    #[test]
    fn hold_or_toggle_press_while_held_is_ignored() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        state.on_input(input(mode, true), t0);
        assert!(state.on_input(input(mode, true), t0 + ms(400)).is_none());
        assert_eq!(state.stage, Stage::Recording(BINDING.to_string()));
        assert!(!state.is_locked());
    }

    /// Hold-or-toggle under X11 auto-repeat: the synthesized release/press
    /// pairs must not be misread as taps. The hold is measured from the
    /// original key-down to the genuine key-up.
    #[test]
    fn hold_or_toggle_autorepeat_burst_is_one_long_hold() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        let mut clock = t0;

        assert!(matches!(
            state.on_input(input(mode, true), clock),
            Some(Effect::Start { .. })
        ));
        // ~600ms of auto-repeat pairs a few ms apart.
        for _ in 0..60 {
            clock += ms(5);
            assert!(state.on_input(input(mode, false), clock).is_none());
            clock += ms(5);
            assert!(state.on_input(input(mode, true), clock).is_none());
            assert!(
                state.grace_deadline().is_none(),
                "auto-repeat press must cancel the deferred release"
            );
        }
        assert!(!state.is_locked(), "no tap may be classified mid-burst");

        clock += ms(5);
        assert!(state.on_input(input(mode, false), clock).is_none());
        assert!(
            matches!(state.on_grace_expired(), Some(Effect::Stop { .. })),
            "the genuine release after a ~600ms hold must stop recording"
        );
    }

    /// Hold-or-toggle: a press remembered during the busy window is measured
    /// from the real key-down, so a hold that straddles the drain still counts
    /// as a hold when it is released shortly after recording actually starts.
    #[test]
    fn hold_or_toggle_remembered_press_measures_hold_from_real_key_down() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        // Previous session: hold, release, stop → Processing.
        state.on_input(input(mode, true), t0);
        state.on_input(input(mode, false), t0 + ms(800));
        assert!(matches!(
            state.on_grace_expired(),
            Some(Effect::Stop { .. })
        ));

        // Pressed again while busy; still held when the pipeline drains 700ms later.
        assert!(state.on_input(input(mode, true), t0 + ms(1000)).is_none());
        assert!(matches!(
            state.on_processing_finished(),
            Some(Effect::Start { .. })
        ));
        // Released 100ms after recording began — but 800ms after key-down.
        assert!(state.on_input(input(mode, false), t0 + ms(1800)).is_none());
        assert!(
            matches!(state.on_grace_expired(), Some(Effect::Stop { .. })),
            "held 800ms overall: must stop, not lock"
        );
    }

    /// Toggle: releases never stop, the next press does. (Toggle is the
    /// combined machine with the session locked from the start.)
    #[test]
    fn toggle_mode_ignores_release_and_stops_on_next_press() {
        let mode = ShortcutActivation::Toggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        assert!(matches!(
            state.on_input(input(mode, true), t0),
            Some(Effect::Start { .. })
        ));
        assert!(state.is_locked());
        assert!(state.on_input(input(mode, false), t0 + ms(100)).is_none());
        assert!(
            state.grace_deadline().is_none(),
            "toggle never defers releases"
        );
        assert!(state.on_input(input(mode, false), t0 + ms(3000)).is_none());
        assert!(matches!(
            state.on_input(input(mode, true), t0 + ms(4000)),
            Some(Effect::Stop { .. })
        ));
    }

    /// Push-to-talk: even a very short press stops on release — there is no
    /// tap-to-lock in this mode (hold threshold of zero).
    #[test]
    fn push_to_talk_short_press_still_stops_on_release() {
        let mode = ShortcutActivation::PushToTalk;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        assert!(matches!(
            state.on_input(input(mode, true), t0),
            Some(Effect::Start { .. })
        ));
        assert!(state.on_input(input(mode, false), t0 + ms(40)).is_none());
        assert!(matches!(
            state.on_grace_expired(),
            Some(Effect::Stop { .. })
        ));
    }

    /// Cancel (Escape) during a locked hold-or-toggle session resets cleanly so
    /// the next press starts a fresh recording rather than stopping a dead one.
    #[test]
    fn hold_or_toggle_cancel_clears_locked_session() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        state.on_input(input(mode, true), t0);
        state.on_input(input(mode, false), t0 + ms(100));
        assert!(state.on_grace_expired().is_none());
        assert!(state.is_locked());

        state.on_cancel(true);
        assert_eq!(state.stage, Stage::Idle);
        assert!(!state.is_locked());
        assert!(matches!(
            state.on_input(input(mode, true), t0 + ms(2000)),
            Some(Effect::Start { .. })
        ));
    }

    /// Switching to toggle while an unlocked hold recording is running must not
    /// strand it: in toggle mode a press always stops.
    #[test]
    fn toggle_press_stops_recording_started_as_hold() {
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();

        state.on_input(input(ShortcutActivation::HoldOrToggle, true), t0);
        assert!(!state.is_locked());
        assert!(matches!(
            state.on_input(input(ShortcutActivation::Toggle, true), t0 + ms(2000)),
            Some(Effect::Stop { .. })
        ));
    }

    // Hold-vs-tap classification while the previous transcription is busy.
    fn hold_or_toggle_into_processing(state: &mut CoordinatorState, t0: Instant) {
        let mode = ShortcutActivation::HoldOrToggle;
        assert!(matches!(
            state.on_input(input(mode, true), t0),
            Some(Effect::Start { .. })
        ));
        assert!(state.on_input(input(mode, false), t0 + ms(800)).is_none());
        assert!(matches!(
            state.on_grace_expired(),
            Some(Effect::Stop { .. })
        ));
        assert_eq!(state.stage, Stage::Processing);
    }

    #[test]
    fn hold_or_toggle_tap_during_processing_queues_locked_start() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        hold_or_toggle_into_processing(&mut state, t0);

        assert!(state.on_input(input(mode, true), t0 + ms(1000)).is_none());
        assert!(state.on_input(input(mode, false), t0 + ms(1100)).is_none());
        assert!(state.on_grace_expired().is_none());
        assert!(state.is_locked(), "a busy tap should queue a locked start");
        assert!(matches!(
            state.on_processing_finished(),
            Some(Effect::Start { .. })
        ));
        assert!(state.is_locked());
    }

    #[test]
    fn hold_or_toggle_completed_hold_during_processing_nets_noop() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        hold_or_toggle_into_processing(&mut state, t0);

        assert!(state.on_input(input(mode, true), t0 + ms(1000)).is_none());
        assert!(state.on_input(input(mode, false), t0 + ms(1600)).is_none());
        assert!(state.on_grace_expired().is_none());
        assert!(!state.is_locked());

        assert!(
            state.on_processing_finished().is_none(),
            "a 600ms hold that ended before the drain has nothing left to start"
        );
        assert_eq!(state.stage, Stage::Idle);
    }

    #[test]
    fn hold_or_toggle_two_taps_during_processing_net_noop() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        hold_or_toggle_into_processing(&mut state, t0);

        assert!(state.on_input(input(mode, true), t0 + ms(1000)).is_none());
        assert!(state.on_input(input(mode, false), t0 + ms(1100)).is_none());
        assert!(state.on_grace_expired().is_none());
        assert!(state.is_locked());

        assert!(state.on_input(input(mode, true), t0 + ms(1500)).is_none());
        assert!(
            !state.is_locked(),
            "the second tap's press forgets the queued tap"
        );
        assert!(state.on_input(input(mode, false), t0 + ms(1600)).is_none());
        assert!(state.grace_deadline().is_none());

        assert!(state.on_processing_finished().is_none());
        assert_eq!(state.stage, Stage::Idle);
    }

    #[test]
    fn ptt_tap_inside_busy_window_nets_noop() {
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        hold_or_toggle_into_processing(&mut state, t0);

        assert!(state.on_input(ptt_input(true), t0 + ms(1000)).is_none());
        assert!(state.on_input(ptt_input(false), t0 + ms(1040)).is_none());
        assert!(state.on_grace_expired().is_none());
        assert!(state.on_processing_finished().is_none());
    }

    /// The pipeline drains inside the 50ms grace of a busy tap: recording
    /// starts first (unlocked, from the real key-down), and the grace then
    /// resolves against the live recording, locking it as the tap it was.
    #[test]
    fn hold_or_toggle_drain_inside_busy_release_grace_still_classifies_tap() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        hold_or_toggle_into_processing(&mut state, t0);

        assert!(state.on_input(input(mode, true), t0 + ms(1000)).is_none());
        assert!(state.on_input(input(mode, false), t0 + ms(1100)).is_none());
        assert!(matches!(
            state.on_processing_finished(),
            Some(Effect::Start { .. })
        ));
        assert!(!state.is_locked());

        assert!(state.on_grace_expired().is_none());
        assert!(state.is_locked(), "the deferred 100ms release is a tap");
    }

    /// X11 auto-repeat while busy, key still held at the drain: recording
    /// starts measured from the first press, not from the last synthesized
    /// press before the drain. Released 400ms after the real key-down but
    /// only ~100ms after the drain — a hold, so it must stop rather than lock.
    #[test]
    fn hold_or_toggle_autorepeat_burst_straddling_drain_measures_from_first_press() {
        let mode = ShortcutActivation::HoldOrToggle;
        let mut state = CoordinatorState::new();
        let t0 = Instant::now();
        hold_or_toggle_into_processing(&mut state, t0);

        let mut clock = t0 + ms(1000);
        assert!(state.on_input(input(mode, true), clock).is_none());
        for _ in 0..30 {
            clock += ms(5);
            assert!(state.on_input(input(mode, false), clock).is_none());
            clock += ms(5);
            assert!(state.on_input(input(mode, true), clock).is_none());
            assert!(state.grace_deadline().is_none());
        }

        // Drain at ~t0 + 1300ms with the key still down.
        assert!(matches!(
            state.on_processing_finished(),
            Some(Effect::Start { .. })
        ));
        assert!(!state.is_locked());

        for _ in 0..10 {
            clock += ms(5);
            assert!(state.on_input(input(mode, false), clock).is_none());
            clock += ms(5);
            assert!(state.on_input(input(mode, true), clock).is_none());
        }
        assert_eq!(clock, t0 + ms(1400));
        assert!(state.on_input(input(mode, false), clock).is_none());
        assert!(
            matches!(state.on_grace_expired(), Some(Effect::Stop { .. })),
            "held 400ms since the real key-down: must stop, not lock"
        );
        assert_eq!(state.stage, Stage::Processing);
    }

    // ---------------------------------------------------------------------
    // The microphone goes away during a take.
    // ---------------------------------------------------------------------

    /// A take running since `t0`, begun by a press in `mode`.
    fn taking(mode: ShortcutActivation, t0: Instant) -> CoordinatorState {
        let mut state = CoordinatorState::new();
        assert!(matches!(
            state.on_input(input(mode, true), t0),
            Some(Effect::Start { .. })
        ));
        state
    }

    #[test]
    fn a_lost_microphone_ends_a_held_take_and_letting_go_does_nothing() {
        use ShortcutActivation::{HoldOrToggle, PushToTalk};
        // Let go while it is transcribed, or only after.
        for (mode, drained) in [
            (PushToTalk, false),
            (PushToTalk, true),
            (HoldOrToggle, false),
            (HoldOrToggle, true),
        ] {
            let t0 = Instant::now();
            let mut state = taking(mode, t0);
            let effect = state.on_microphone_lost(t0 + ms(2000), || true);
            assert!(
                matches!(effect, Some(Effect::Stop { binding_id, .. }) if binding_id == BINDING)
            );
            assert_eq!(state.stage, Stage::Processing);
            assert!(state.key_left_down());
            if drained {
                assert!(state.on_processing_finished().is_none());
            }
            assert!(state.on_input(input(mode, false), t0 + ms(3000)).is_none());
            assert!(state.grace_deadline().is_none());
            assert!(!state.key_left_down());
            if !drained {
                assert!(state.on_processing_finished().is_none());
            }
            assert_eq!(state.stage, Stage::Idle);
            // The next press is a new take, and ends as ever.
            assert!(matches!(
                state.on_input(input(mode, true), t0 + ms(5000)),
                Some(Effect::Start { .. })
            ));
            assert!(state.on_input(input(mode, false), t0 + ms(8000)).is_none());
            assert!(matches!(
                state.on_grace_expired(),
                Some(Effect::Stop { .. })
            ));
        }
    }

    /// X11 repeats a held key as up and down again; other systems as down.
    #[test]
    fn a_key_still_held_after_a_lost_microphone_starts_nothing() {
        let t0 = Instant::now();
        let mode = ShortcutActivation::PushToTalk;
        let mut state = taking(mode, t0);
        // Lost between the up and the down of a repeat.
        assert!(state.on_input(input(mode, false), t0 + ms(1000)).is_none());
        assert!(state.on_microphone_lost(t0 + ms(1001), || true).is_some());
        assert!(state.grace_deadline().is_none());
        for n in 0..40 {
            if n == 20 {
                assert!(state.on_processing_finished().is_none());
            }
            let at = t0 + ms(1002 + n * 40);
            assert!(state.on_input(input(mode, true), at).is_none());
            assert!(state.key_left_down());
            if n % 2 == 0 {
                assert!(state.on_input(input(mode, false), at + ms(39)).is_none());
            }
        }
        assert_eq!(state.stage, Stage::Idle);
        assert!(state.pending_press.is_none());
    }

    #[test]
    fn a_lost_microphone_ends_a_hands_free_take_whichever_way_it_began() {
        let t0 = Instant::now();
        let mut state = CoordinatorState::new();
        assert!(state.on_input(toggle_input(true), t0).is_some());
        assert!(state.on_microphone_lost(t0 + ms(2000), || true).is_some());
        assert!(!state.key_left_down());
        // The press meant to stop it comes just too late, transcribed or not.
        assert!(state.on_processing_finished().is_none());
        assert!(state.on_input(toggle_input(true), t0 + ms(2400)).is_none());
        assert_eq!(state.stage, Stage::Idle);
        // One press only.
        assert!(matches!(
            state.on_input(toggle_input(true), t0 + ms(2800)),
            Some(Effect::Start { .. })
        ));

        // Later than that, it is a new take.
        assert!(state.on_microphone_lost(t0 + ms(4000), || true).is_some());
        assert!(state.on_processing_finished().is_none());
        assert!(matches!(
            state.on_input(toggle_input(true), t0 + ms(5000)),
            Some(Effect::Start { .. })
        ));

        // From the bar.
        let mut state = CoordinatorState::new();
        assert!(state.on_bar_click(t0).is_some());
        assert!(matches!(
            state.on_microphone_lost(t0 + ms(2000), || true),
            Some(Effect::Stop { binding_id, .. }) if binding_id == HANDS_FREE_BINDING
        ));
        // And the click that comes just too late.
        assert!(state.on_processing_finished().is_none());
        assert!(state.on_bar_click(t0 + ms(2400)).is_none());
        assert!(matches!(
            state.on_bar_click(t0 + ms(2800)),
            Some(Effect::Start { .. })
        ));
    }

    #[test]
    fn a_lost_microphone_ends_a_take_once_and_no_other() {
        let t0 = Instant::now();
        let mode = ShortcutActivation::PushToTalk;
        let asked = || -> bool { panic!("no take is recording") };

        // Nothing is recording: an always-on microphone, say.
        let mut state = CoordinatorState::new();
        assert!(state.on_microphone_lost(t0, asked).is_none());
        assert_eq!(state.stage, Stage::Idle);

        // Told twice, or once it is stopping already.
        let mut state = taking(mode, t0);
        assert!(state.on_microphone_lost(t0 + ms(500), || true).is_some());
        assert!(state.on_microphone_lost(t0 + ms(501), asked).is_none());
        assert_eq!(state.stage, Stage::Processing);

        // Cancelled first.
        let mut state = taking(mode, t0);
        state.on_cancel(true);
        assert!(state.on_microphone_lost(t0 + ms(500), asked).is_none());
        assert_eq!(state.stage, Stage::Idle);

        // Late word about the last take's microphone: the new one goes on.
        let mut state = taking(mode, t0);
        assert!(state.on_microphone_lost(t0 + ms(500), || false).is_none());
        assert_eq!(state.stage, Stage::Recording(BINDING.to_string()));
        assert!(state.leftover.is_none());
    }

    #[test]
    fn the_paste_waits_for_every_key_of_the_shortcut() {
        let since = Instant::now();
        wait_for_key_up();
        assert!(since.elapsed() < KEYS_APART);

        KEY_LEFT_DOWN.store(true, Ordering::SeqCst);
        let let_go = thread::spawn(|| {
            // One X11 repeat, then let go.
            for (after, down) in [(60, false), (30, true), (300, false)] {
                thread::sleep(ms(after));
                KEY_LEFT_DOWN.store(down, Ordering::SeqCst);
            }
            Instant::now()
        });
        wait_for_key_up();
        let pasted = Instant::now();
        assert!(pasted.duration_since(let_go.join().unwrap()) >= KEYS_APART - ms(20));
    }

    #[test]
    fn a_lost_microphone_does_not_drop_a_press_waiting_out_the_guard() {
        let (tx, rx) = mpsc::channel();
        let mut press = ptt_input(true);
        press.hotkey_string = "command_right".into();
        press.hold_threshold = ms(300);
        press.drop_taps = true;
        tx.send(Command::MicrophoneLost).unwrap();
        assert!(matches!(
            guard_command_press(&rx, Command::Input(press), true),
            Some(Command::Input(i)) if i.is_pressed
        ));
    }
}
