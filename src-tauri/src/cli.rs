use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone, Default)]
#[command(name = "kalima", about = "Kalima - Speech to Text (a fork of Handy)")]
pub struct CliArgs {
    /// Start with the main window hidden
    #[arg(long)]
    pub start_hidden: bool,

    /// Disable the system tray icon
    #[arg(long)]
    pub no_tray: bool,

    /// Toggle transcription on/off (sent to the running instance, or starts
    /// recording once Handy has launched)
    #[arg(long)]
    pub toggle_transcription: bool,

    /// Toggle transcription with post-processing on/off (sent to the running
    /// instance, or starts recording once Handy has launched)
    #[arg(long)]
    pub toggle_post_process: bool,

    /// Cancel the current operation (sent to the running instance; does
    /// nothing if Handy isn't running yet)
    #[arg(long)]
    pub cancel: bool,

    /// Enable debug mode with verbose logging
    #[arg(long)]
    pub debug: bool,

    /// Transcribe this WAV (16 kHz mono) headlessly and exit. Runs the same
    /// batch transcription path as the app — no mic, no silence removal, no
    /// download (the model must already be installed). Long audio is still
    /// chunked at pauses, as in the app.
    #[arg(short = 'f', long, value_name = "WAV")]
    pub transcribe_file: Option<PathBuf>,

    /// Transcribe every WAV named in this file (one path per line) with one
    /// model load, printing one JSON object per line. For measuring accuracy
    /// over a set of clips; --as-recording runs them as dictations.
    #[arg(long, value_name = "LIST")]
    pub transcribe_list: Option<PathBuf>,

    /// Turn this recording into a session, as the Sessions page does, print
    /// its notes and transcript as Markdown, and remove it again.
    #[arg(long, value_name = "AUDIO")]
    pub session_from: Option<PathBuf>,

    /// What --session-from is: meeting, lecture or note.
    #[arg(long, value_name = "KIND", default_value = "lecture")]
    pub session_kind: String,

    /// Model id to load for --transcribe-file (default: the selected model).
    #[arg(long)]
    pub model: Option<String>,

    /// Hard-select the compute device for --transcribe-file by its registry
    /// index (see --list-devices). Omit to use the persisted accelerator
    /// setting. transcribe-cpp (whisper-family) models only.
    #[arg(long, value_name = "N")]
    pub device_index: Option<usize>,

    /// List the transcribe-cpp compute devices (with indices) and exit.
    #[arg(long)]
    pub list_devices: bool,

    /// List the available models (with ids) and exit. Pass an id to --model.
    /// Honors --json for machine-readable output.
    #[arg(long)]
    pub list_models: bool,

    /// Print Kalima's version, active model, spoken languages, and tidy-up status and exit.
    /// Honors --json for machine-readable output.
    #[arg(long)]
    pub status: bool,

    /// Print the N most recent dictation history entries and exit (capped at 100).
    /// Honors --json for machine-readable output.
    #[arg(long, value_name = "N")]
    pub history: Option<usize>,

    /// Print personal dictionary custom words and snippets and exit.
    /// Honors --json for machine-readable output.
    #[arg(long)]
    pub dictionary: bool,

    /// Explicitly transform selected text using a spoken/written editing instruction
    /// (e.g. "make this shorter", "turn this into a list") and exit.
    /// Prefer --selection-stdin or --transform-stdin over --selection so sensitive text
    /// is never exposed in process arguments.
    #[arg(long, value_name = "INSTRUCTION")]
    pub transform_selection: Option<String>,

    /// Selected text to transform with --transform-selection (for quick tests; prefer --selection-stdin).
    #[arg(long, value_name = "TEXT")]
    pub selection: Option<String>,

    /// Read selected text securely from stdin (up to 64 KiB) for --transform-selection.
    #[arg(long)]
    pub selection_stdin: bool,

    /// Read a JSON object {"instruction":"...","selection":"..."} securely from stdin (up to 64 KiB)
    /// so neither instruction nor selection appears in process arguments.
    #[arg(long)]
    pub transform_stdin: bool,

    /// Probe standard loopback local LLM endpoints (Ollama, LM Studio, llama.cpp)
    /// without starting services or downloading models, and report hardware-adaptive
    /// model recommendations. Honors --json.
    #[arg(long)]
    pub discover_local_llm: bool,

    /// Repeat the transcription N times (best_ms reports the fastest run).
    #[arg(long, value_name = "N")]
    pub repeat: Option<usize>,

    /// Run --transcribe-file as a dictation does: language routing, and the
    /// decode that starts before detection finishes. For measuring.
    #[arg(long)]
    pub as_recording: bool,

    /// With --transcribe-list and --as-recording: play each clip in at the
    /// speed it was spoken, as a microphone would, and time only what comes
    /// after its end. For measuring.
    #[arg(long)]
    pub live: bool,

    /// Pretend these are the spoken languages, such as `en,fr`, without
    /// saving them. For measuring.
    #[arg(long, value_name = "CODES", value_delimiter = ',')]
    pub languages: Vec<String>,

    /// Wait this long between --repeat runs, as between dictations. For
    /// measuring what idle time costs.
    #[arg(long, value_name = "MS")]
    pub gap_ms: Option<u64>,

    /// Warm the model up after loading it, as the app does, before the
    /// timed runs. For measuring.
    #[arg(long)]
    pub warm_up: bool,

    /// Emit --transcribe-file results as JSON.
    #[arg(long)]
    pub json: bool,
}
