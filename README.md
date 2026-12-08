<p align="center"><img src="src-tauri/icons/128x128@2x.png" width="96" alt=""></p>

# Kalima

**Speech to text that stays on your computer, built to understand the languages you actually speak.**

Kalima (كلمة, "word") is a free, open-source dictation app for macOS and Windows. Hold a shortcut, speak, and your words appear wherever your cursor is. Audio is turned into text on your own computer and never uploaded.

> **Kalima is a fork of [Handy](https://github.com/cjpais/Handy) by CJ Pais**, used under the MIT license. Handy does the hard work underneath: recording, voice detection, local models, shortcuts and pasting. Kalima keeps that engine and builds its own app on top. Kalima isn't affiliated with or endorsed by Handy; please don't report Kalima bugs to Handy.

## What Kalima adds

Kalima is in early development. Today it runs Handy's engine under Kalima's name. What it's building towards:

- **Every language you speak.** Pick several languages, including a main one, and switch between them mid-sentence.
- **How you speak.** Dialects, accents and scripts per language, such as Egyptian or Gulf Arabic, or Traditional or Simplified Chinese, with the models graded for each.
- **Models that fit.** Each model is rated for your languages from published and on-device benchmarks, so you can see which one will understand you.
- **A calm, native-feeling app.** A short first-run setup, a Home that shows your week at a glance, and downloads that show their progress anywhere in the app.

The designs and research live in [`docs/design-drafts`](docs/design-drafts) and [`docs/study`](docs/study).

## How it works

1. **Hold** your shortcut (or tap it to start and stop).
2. **Speak.**
3. **Let go**: Kalima turns your speech into text on your computer.
4. **The text appears** in whatever app you're using.

Underneath, silence is filtered with Silero VAD and speech is transcribed with your choice of local model (Whisper, Parakeet, Moonshine, SenseVoice and others, via transcribe.cpp and ggml), with GPU acceleration where available.

## Install

There are no Kalima releases yet. Build it from source:

```bash
bun install
mkdir -p src-tauri/resources/models
curl -L -o src-tauri/resources/models/silero-vad-v6.2-F32.gguf \
  https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-F32.gguf
bun run tauri dev
```

On macOS, if CMake complains, prefix the command with `CMAKE_POLICY_VERSION_MINIMUM=3.5`. See [BUILD.md](BUILD.md) for each platform's requirements.

On first launch, grant microphone and accessibility access, pick your languages and a model, and set your shortcut.

Automatic updates are switched off until Kalima publishes its own signed releases.

## Platforms

- **macOS** (Apple silicon and Intel): the first target.
- **Windows**: next, once the macOS app is complete.
- **Linux**: Handy's Linux support is still in the code but isn't tested for Kalima yet.

## Debug mode

Kalima includes an advanced debug mode for development and troubleshooting. Access it by pressing:

- **macOS**: `Cmd+Shift+D`
- **Windows/Linux**: `Ctrl+Shift+D`

## Command-line flags

Kalima supports command-line flags for controlling a running instance and customizing startup behavior. These work on all platforms (macOS, Windows, Linux). Largely this is a beta feature.

**Remote control flags** (sent to an already-running instance via the single-instance plugin; if Kalima isn't running, the toggle flags start it and begin recording):

```bash
kalima --toggle-transcription    # Toggle recording on/off
kalima --toggle-post-process     # Toggle recording with post-processing on/off
kalima --cancel                  # Cancel the current operation
```

**Startup flags:**

```bash
kalima --start-hidden            # Start without showing the main window
kalima --no-tray                 # Start without the system tray icon
kalima --debug                   # Enable debug mode with verbose logging
kalima --help                    # Show all available flags
```

Flags can be combined for autostart scenarios:

```bash
kalima --start-hidden --no-tray
```

This runs Kalima with no window and no tray icon; control it with your shortcut or `--toggle-transcription`, and launch Kalima again to open its window. Without a tray icon, closing the window quits Kalima on Windows and Linux (on macOS it stays in the Dock).

> **macOS tip:** When Kalima is installed as an app bundle, invoke the binary directly:
>
> ```bash
> /Applications/Kalima.app/Contents/MacOS/Kalima --toggle-transcription
> ```

## Transcription hook

Advanced users on macOS and Linux can rewrite text right before Kalima pastes it. Put an executable at `hooks/transcription` in Kalima's app data folder (`~/Library/Application Support/com.yeegz.kalima/` on macOS, `~/.local/share/com.yeegz.kalima/` on Linux). Kalima writes the text to its stdin, after any LLM post-processing, and pastes its stdout. One trailing newline is removed, and empty output pastes nothing. If the hook fails or runs longer than 30 seconds, the original text is pasted.

The hook doesn't get your shell's `PATH`: on macOS, Kalima started from the Dock or Finder only sees `/usr/bin:/bin:/usr/sbin:/sbin`. Use absolute paths for anything else, such as `/opt/homebrew/bin/opencc`.

Example that prefixes `#` when Terminal is the frontmost app (macOS):

```bash
mkdir -p ~/Library/Application\ Support/com.yeegz.kalima/hooks
cd ~/Library/Application\ Support/com.yeegz.kalima/hooks
cat > transcription << 'EOF'
#!/bin/bash
app=$(osascript -e 'tell application "System Events" to get name of first application process whose frontmost is true')
if [ "$app" = "Terminal" ]; then echo "# $(cat)"; else cat; fi
EOF
chmod +x transcription
```

## Known issues and limitations

Most of these come from Kalima and apply to Kalima unchanged.

### Bluetooth Headset Microphones (macOS)

Using a Bluetooth headset microphone on macOS may temporarily reduce playback quality or volume while recording because Bluetooth switches to bidirectional audio. Keep your headphones as the output device and select your Mac's built-in or an external microphone in Kalima to avoid this.

### fn and Globe Key Shortcuts (macOS)

Shortcuts that include the `fn` (Globe) key **only work on Apple keyboards** — your Mac's built-in keyboard or an Apple external keyboard. They will never trigger on a third-party keyboard, even while it is connected to the same Mac.

This is a hardware limitation rather than a Kalima bug. `fn` is not part of the standard USB HID keyboard specification: Apple reports it through a vendor-specific usage that macOS honors only from Apple devices, while third-party keyboards handle their `Fn` key entirely in firmware and send nothing to the computer. There is no event for Kalima to listen for.

If you switch between a MacBook keyboard and an external one, pick a shortcut built from standard modifiers (`ctrl`, `option`, `shift`, `command`) or a regular key instead.

### Administrator Apps (Windows)

Windows doesn't let Kalima paste into apps that are running as administrator, so Kalima shows an error and the transcript is saved in History. With the Handy Keys keyboard implementation, the shortcut also won't work while an administrator app is focused. This is expected. To use Kalima with these apps, run Kalima as administrator too.

### Linux Notes

**Paste Method:**

On Linux, new installs paste with **Shift+Insert** (**Clipboard (Shift+Insert)** in **Advanced → Paste Method**). It puts the transcript on both the clipboard and the primary selection, so the same key pastes in GUI apps (which read the clipboard) and in terminals such as kitty, Ghostty, Alacritty and GNOME Terminal (which read the primary selection), then restores both. **Direct** typing is still available, but it depends on your keyboard layout: it can drop capitals and accented characters or type the wrong characters on non-US layouts.

**Text Input Tools:**

Kalima needs a tool to send the paste key (or to type, with Direct). Install the appropriate one for your display server:

| Display Server | Recommended Tool | Install Command                                    |
| -------------- | ---------------- | -------------------------------------------------- |
| X11            | `xdotool`        | `sudo apt install xdotool`                         |
| Wayland        | `wtype`          | `sudo apt install wtype`                           |
| Both           | `dotool`         | `sudo apt install dotool` (requires `input` group) |

- **X11**: Install `xdotool` for both direct typing and clipboard paste shortcuts
- **Ubuntu 26.04**: Has Wayland display server by default. `wtype` does not work, you need to install `ydotool` and configure systemd as described [here](https://github.com/cjpais/Handy/pull/557#issuecomment-3781249267).
- **Wayland**: Install `wtype` (preferred) or `dotool` for text input to work correctly
- **dotool setup**: Requires adding your user to the `input` group: `sudo usermod -aG input $USER` (then log out and back in)

Without these tools, Kalima falls back to enigo which may have limited compatibility, especially on Wayland.

**Wayland Support (Linux):**

- Limited support for Wayland display server
- Requires [`wtype`](https://github.com/atx/wtype) or [`dotool`](https://sr.ht/~geb/dotool/) for text input to work correctly (see [Linux Notes](#linux-notes) below for installation)

**Other Notes:**

- **Runtime library dependency (`libgtk-layer-shell.so.0`)**:
  - Kalima links `gtk-layer-shell` on Linux. If startup fails with `error while loading shared libraries: libgtk-layer-shell.so.0`, install the runtime package for your distro:

    | Distro        | Package to install    | Example command                        |
    | ------------- | --------------------- | -------------------------------------- |
    | Ubuntu/Debian | `libgtk-layer-shell0` | `sudo apt install libgtk-layer-shell0` |
    | Fedora/RHEL   | `gtk-layer-shell`     | `sudo dnf install gtk-layer-shell`     |
    | Arch Linux    | `gtk-layer-shell`     | `sudo pacman -S gtk-layer-shell`       |

  - For building from source on Ubuntu/Debian, you may also need `libgtk-layer-shell-dev`.

- The recording overlay is disabled by default on Linux (`Overlay Position: None`) because certain compositors treat it as the active window. When the overlay is visible it can steal focus, which prevents Kalima from pasting back into the application that triggered transcription. If you enable the overlay anyway, be aware that clipboard-based pasting might fail or end up in the wrong window.
- Kalima picks the WebKit renderer on Linux from the linked WebKitGTK version: 2.54 and newer keep the compositor on shared memory (`WEBKIT_DMABUF_RENDERER_FORCE_SHM=1`), older releases disable DMA-BUF rendering (`WEBKIT_DISABLE_DMABUF_RENDERER=1`). Explicit values for either variable are preserved. For rendering workarounds, see [Troubleshooting → Configure the WebKit renderer](#3-configure-the-webkit-renderer).
- If Kalima fails to start reliably on Linux, see [Troubleshooting → Linux Startup Crashes or Instability](#linux-startup-crashes-or-instability).
- **Global keyboard shortcuts (Wayland):** On Wayland, system-level shortcuts must be configured through your desktop environment or window manager. Use the [CLI flags](#cli-parameters) as the command for your custom shortcut.

  **GNOME:**
  1. Open **Settings > Keyboard > Keyboard Shortcuts > Custom Shortcuts**
  2. Click the **+** button to add a new shortcut
  3. Set the **Name** to `Toggle Kalima Transcription`
  4. Set the **Command** to `kalima --toggle-transcription`
  5. Click **Set Shortcut** and press your desired key combination (e.g., `Super+O`)

  **KDE Plasma:**
  1. Open **System Settings > Shortcuts > Custom Shortcuts**
  2. Click **Edit > New > Global Shortcut > Command/URL**
  3. Name it `Toggle Kalima Transcription`
  4. In the **Trigger** tab, set your desired key combination
  5. In the **Action** tab, set the command to `kalima --toggle-transcription`

  **Sway / i3:**

  Add to your config file (`~/.config/sway/config` or `~/.config/i3/config`):

  ```ini
  bindsym $mod+o exec kalima --toggle-transcription
  ```

  **Hyprland:**

  Add to your config file (`~/.config/hypr/hyprland.conf`):

  ```ini
  bind = $mainMod, O, exec, kalima --toggle-transcription
  ```

- You can also trigger Kalima externally via Unix signals or the CLI flags, which lets Wayland window managers or other hotkey daemons keep ownership of keybindings:

  | Action                                    | Trigger                                                    |
  | ----------------------------------------- | ---------------------------------------------------------- |
  | Toggle transcription                      | `pkill -USR2 -n kalima` or `kalima --toggle-transcription` |
  | Toggle transcription with post-processing | `kalima --toggle-post-process`                             |

  Example Sway config:

  ```ini
  bindsym $mod+o exec pkill -USR2 -n kalima
  bindsym $mod+p exec kalima --toggle-post-process
  ```

  `pkill` here simply delivers the signal—it does not terminate the process.

  > **Behavior change:** older releases also accepted `SIGUSR1` for toggling transcription with post-processing. WebKitGTK — the webview engine embedded in Kalima on Linux — uses SIGUSR1 internally to coordinate JavaScript garbage collection, so listening for it caused phantom recordings and interrupted dictations every few minutes ([Kalima #1660](https://github.com/cjpais/Handy/issues/1660)). Kalima no longer listens for SIGUSR1 on Linux; the post-processing toggle is still available via `kalima --toggle-post-process`. **Remove any `pkill -USR1` bindings**: the signal is now delivered straight to WebKit's internal handler and can crash the app.

**Overlay & Pasting Issues (Linux):**

- The recording overlay window can interfere with pasting transcribed text into target applications on Linux (X11)
- **Solution:** Open **Settings > Advanced** and set **"Overlay Position"** to **"None"** to disable the overlay
- Enable **"Audio Feedback"** (also in Advanced) if you still want audible confirmation of recording state
- Users who upgrade from older versions or import settings from other platforms may need to manually apply this change

## Troubleshooting

### Previous Clipboard Content Is Pasted Instead of the Transcription

If the transcription is correct in **History** but Kalima inserts text you copied earlier, see [Kalima issue #502](https://github.com/cjpais/Handy/issues/502). With the standard clipboard paste method, Kalima restores your previous clipboard after a fixed delay. Under load, the receiving application may read the clipboard only after that restoration.

1. Open Kalima's settings window and press `Cmd+Shift+D` (macOS) or `Ctrl+Shift+D` (Windows/Linux) to reveal **Debug**.
2. On **macOS and Windows**, try **Reliable Paste (Beta)** in Debug with a clipboard paste method selected. It uses clipboard read notifications to delay restoration instead of relying on the standard fixed delay. Test it in the application where the problem occurs; it is still experimental.
3. If Reliable Paste is disabled or unavailable, increase **Paste Delay (After)** in Debug and test again. This controls the wait before restoring your previous clipboard. **Paste Delay (Before)** controls the wait before sending the paste keystroke and addresses a different part of the operation. These delay settings apply to the standard paste path, not Reliable Paste.

If the problem persists, add your Kalima version, operating system, receiving application, paste method, Reliable Paste setting, and before/after delays to the existing issue. Redact private dictated text before sharing logs.

### Manual Model Installation (For Proxy Users or Network Restrictions)

If you're behind a proxy, firewall, or in a restricted network environment where Kalima cannot download models automatically, you can manually download and install them. The URLs are publicly accessible from any browser.

#### Step 1: Find Your App Data Directory

1. Open Kalima settings
2. Navigate to the **About** section
3. Copy the "App Data Directory" path shown there, or use the shortcuts:
   - **macOS**: `Cmd+Shift+D` to open debug menu
   - **Windows/Linux**: `Ctrl+Shift+D` to open debug menu

The typical paths are:

- **macOS**: `~/Library/Application Support/com.yeegz.kalima/`
- **Windows**: `C:\Users\{username}\AppData\Roaming\com.yeegz.kalima\`
- **Linux**: `~/.config/com.yeegz.kalima/`

#### Step 2: Create Models Directory

Inside your app data directory, create a `models` folder if it doesn't already exist:

```bash
# macOS/Linux
mkdir -p ~/Library/Application\ Support/com.yeegz.kalima/models

# Windows (PowerShell)
New-Item -ItemType Directory -Force -Path "$env:APPDATA\com.yeegz.kalima\models"
```

#### Step 3: Download Model Files

Download the models you want from below

**Whisper Models (single .bin files):**

- Small (487 MB): `https://blob.handy.computer/ggml-small.bin`
- Medium (492 MB): `https://blob.handy.computer/whisper-medium-q4_1.bin`
- Turbo (1600 MB): `https://blob.handy.computer/ggml-large-v3-turbo.bin`
- Large (1100 MB): `https://blob.handy.computer/ggml-large-v3-q5_0.bin`

**Parakeet Unified EN 0.6B (single `.gguf` file, recommended):**

- Q8_0 (731 MB): `https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf/resolve/main/parakeet-unified-en-0.6b-Q8_0.gguf`

#### Step 4: Install Models

**For Whisper Models (.bin files):**

Simply place the `.bin` file directly into the `models` directory:

```
{app_data_dir}/models/
├── ggml-small.bin
├── whisper-medium-q4_1.bin
├── ggml-large-v3-turbo.bin
└── ggml-large-v3-q5_0.bin
```

**For GGUF Models (.gguf files):**

Place the `.gguf` file directly into the `models` directory, exactly like the Whisper `.bin` files above. Kalima also picks up models already present in the shared Hugging Face cache (`~/.cache/huggingface/hub`), so a copy downloaded by another tool works without being moved.

**Important Notes:**

- Do not rename the `.bin` or `.gguf` files—use the exact filenames from the download URLs
- After placing the files, restart Kalima to detect the new models

#### Step 5: Verify Installation

1. Restart Kalima
2. Open Settings → Models
3. Your manually installed models should now appear as "Downloaded"
4. Select the model you want to use and test transcription

### Custom Whisper Models

Kalima can auto-discover custom Whisper GGML models placed in the `models` directory. This is useful for users who want to use fine-tuned or community models not included in the default model list.

**How to use:**

1. Obtain a Whisper model in GGML `.bin` format (e.g., from [Hugging Face](https://huggingface.co/models?search=whisper%20ggml))
2. Place the `.bin` file in your `models` directory (see paths above)
3. Restart Kalima to discover the new model
4. The model will appear in the "Custom Models" section of the Models settings page

**Important:**

- Community models are user-provided and may not receive troubleshooting assistance
- The model must be a valid Whisper GGML format (`.bin` file)
- Model name is derived from the filename (e.g., `my-custom-model.bin` → "My Custom Model")

### Linux Startup Crashes or Instability

If Kalima fails to start reliably on Linux — for example, it crashes shortly after launch, never shows its window, or reports a Wayland protocol error — try the steps below in order.

**1. Install (or reinstall) `gtk-layer-shell`**

Kalima uses `gtk-layer-shell` for its recording overlay and links against it at runtime. A missing or broken installation is the most common cause of startup failures and can manifest as a crash or a hang well before any window is shown. Make sure the runtime package is installed for your distro:

| Distro        | Package to install    | Example command                        |
| ------------- | --------------------- | -------------------------------------- |
| Ubuntu/Debian | `libgtk-layer-shell0` | `sudo apt install libgtk-layer-shell0` |
| Fedora/RHEL   | `gtk-layer-shell`     | `sudo dnf install gtk-layer-shell`     |
| Arch Linux    | `gtk-layer-shell`     | `sudo pacman -S gtk-layer-shell`       |

If it is already installed and you still see startup problems, try reinstalling it (e.g. `sudo pacman -S gtk-layer-shell` again) in case the library files were corrupted by a partial upgrade.

**2. Disable the GTK layer shell overlay (`HANDY_NO_GTK_LAYER_SHELL`)**

If installing the library does not help, you can skip `gtk-layer-shell` initialization entirely as a workaround. On some compositors (notably KDE Plasma under Wayland) it has been reported to interact poorly with the recording overlay. With this variable set, the overlay falls back to a regular always-on-top window:

```bash
HANDY_NO_GTK_LAYER_SHELL=1 kalima
```

**3. Configure the WebKit renderer (`WEBKIT_DISABLE_DMABUF_RENDERER` / `WEBKIT_DMABUF_RENDERER_FORCE_SHM`)**

Kalima picks the renderer at startup from the WebKitGTK build it links, because the DMA-BUF renderer crashes on some GPU/driver combinations but the non-composited fallback loses pixels on the 2.54 series:

- **WebKitGTK 2.54 and newer:** the compositor stays enabled and is forced onto shared memory with `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1`. 2.54 composites only the damaged region of every frame, so the previous workaround (`WEBKIT_DISABLE_DMABUF_RENDERER=1`) left transparent windows — such as the recording overlay — showing only their animated parts ([Kalima #2166](https://github.com/cjpais/Handy/issues/2166)).
- **Older releases:** DMA-BUF rendering is disabled with `WEBKIT_DISABLE_DMABUF_RENDERER=1`, which can cause blank windows but matches the previous behavior.

Explicit environment-variable values are preserved, including in the Nix package:

```bash
# Force the legacy non-composited renderer (2.54: partial frames may reappear)
WEBKIT_DISABLE_DMABUF_RENDERER=1 kalima

# Keep the compositor on shared memory (the 2.54 default below)
WEBKIT_DMABUF_RENDERER_FORCE_SHM=1 kalima

# Let WebKit use DMA-BUF when supported (may reintroduce the GPU/driver crashes)
WEBKIT_DISABLE_DMABUF_RENDERER=0 kalima
```

Fully quit Kalima, including its tray instance, before testing a value. Running a second instance with `--toggle-transcription` does not change the running process's environment.

**Making a workaround permanent**

Set the variable in the environment of the launcher that actually starts Kalima. Shell profile exports may not apply to desktop-menu or autostart launches. If you launch Kalima from a `.desktop` file, you can prefix the `Exec=` line, e.g.:

```ini
Exec=env HANDY_NO_GTK_LAYER_SHELL=1 kalima
```

Kalima's built-in autostart rewrites its generated desktop entry, so editing that entry is not a durable workaround. For autostart, use an appropriate session/service environment, or disable Kalima's built-in autostart and manage your own startup entry with the required variable.

If a workaround helps you, please [open an issue](https://github.com/yeegz/kalima/issues) describing your distro, desktop environment, and session type — that information helps us narrow down the underlying bug.

### Empty recording overlay on Hyprland / Omarchy

If the recording overlay is empty or bordered, fully quit Kalima and launch a
[native installation](BUILD.md#linux-install-from-source) with Wayland enabled:

```bash
env -u HANDY_NO_GTK_LAYER_SHELL GDK_BACKEND=wayland kalima
```

If this works, apply `GDK_BACKEND=wayland` only to Kalima's launcher.

The AppImage forces `GDK_BACKEND=x11` in its launch script, after your environment, so
`GDK_BACKEND=wayland ./Kalima.AppImage` has no effect. Use `HANDY_GDK_BACKEND` instead; Kalima copies it
into `GDK_BACKEND` before GTK starts:

```bash
HANDY_GDK_BACKEND=wayland ./Kalima_x.y.z_amd64.AppImage
```

For a launcher, put the variable in the `.desktop` entry, for example
`Exec=env HANDY_GDK_BACKEND=wayland /path/to/Kalima_x.y.z_amd64.AppImage`.

Try native Wayland if the AppImage shows a frozen Language dropdown, a black window after closing
to the tray and relaunching ([Kalima #1729](https://github.com/cjpais/Handy/issues/1729)), or exits with
`Failed to initialize gtk backend` on a Wayland-only compositor such as Niri without XWayland
([Kalima #2034](https://github.com/cjpais/Handy/issues/2034)). The AppImage defaults to X11 because of
[tauri#8541](https://github.com/tauri-apps/tauri/issues/8541), so this stays opt-in.

### Vulkan Overlays and Capture Tools on Windows (`HANDY_KEEP_VULKAN_IMPLICIT_LAYERS`)

On Windows, Kalima asks the Vulkan loader to skip implicit layers to avoid crashes caused by overlay and capture hooks ([Kalima #2049](https://github.com/cjpais/Handy/issues/2049)). GPU acceleration remains enabled; this does not change system-wide settings.

To opt out for GPU selection or debugging tools, fully quit Kalima (including the tray icon), then run both commands in the same PowerShell window:

```powershell
$env:HANDY_KEEP_VULKAN_IMPLICIT_LAYERS = "1"
& "$env:ProgramFiles\Kalima\kalima.exe"
```

Adjust the executable path if needed. This override only applies to apps launched from that PowerShell session, not the Start menu. Kalima also preserves any existing `VK_LOADER_LAYERS_DISABLE` value.

## Contributing

Kalima is young. Issues and pull requests are welcome at [github.com/yeegz/kalima](https://github.com/yeegz/kalima). If a bug is in the shared engine, check whether it also happens in [Handy](https://github.com/cjpais/Handy) and report it upstream there.

Before you start, read [AGENTS.md](AGENTS.md) for the code layout and conventions, and [CONTRIBUTING_TRANSLATIONS.md](CONTRIBUTING_TRANSLATIONS.md) for translations.

## License and credit

MIT. See [LICENSE](LICENSE).

Kalima is a fork of [Handy](https://github.com/cjpais/Handy), copyright (c) 2025 CJ Pais, under the MIT license. Handy's name, logo, icon and mascot are Handy's own and aren't used in Kalima's branding. If Kalima is useful to you, consider [supporting Handy](https://handy.computer/donate) too.

Built on:

- **Handy** by CJ Pais and its contributors: the app Kalima is forked from
- **transcribe.cpp** and **ggml** by Georgi Gerganov and contributors: local speech recognition
- **Whisper** by OpenAI, **Parakeet** by NVIDIA and the other open models Kalima can run
- **Silero** for voice activity detection
- **Tauri** for the Rust app framework
