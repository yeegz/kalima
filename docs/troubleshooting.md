# Troubleshooting

## macOS: "Kalima is damaged" or Gatekeeper warning

Until Kalima is notarized with an Apple Developer ID, macOS may warn on first launch from a downloaded DMG. Open Kalima by right-clicking **Kalima.app** in Applications and choosing **Open**, or run:

```bash
xattr -dr com.apple.quarantine /Applications/Kalima.app
```

## macOS: using the `fn` / Globe key as your shortcut

macOS reserves the Globe (`fn`) key for Emoji or Input Sources by default. To use `fn` for Hold to talk:

1. Open **System Settings › Keyboard**.
2. Set **Press 🌐 key to** to **Do Nothing**.

## macOS: permissions after an update or reinstall

If your shortcut stops responding or text doesn't paste, toggle **Kalima** off and back on in **System Settings › Privacy & Security › Accessibility** (and **Microphone**), then relaunch Kalima.

## Bluetooth headsets and AirPods

AirPods can take a moment to switch into microphone mode. Keep **AirPods mode** enabled in Settings › Microphone, or select your built-in microphone if the bar stays flat.

## Windows: SmartScreen warning

Because the Windows NSIS installer is not yet signed with a commercial code-signing certificate, Windows SmartScreen may show "Windows protected your PC" on first run. Click **More info → Run anyway**.

## Windows: portable mode

The Windows installer supports portable mode (`/PORTABLE` or choosing Portable in the installer wizard), which stores settings, history, and models in a `Data` folder beside `kalima.exe`.

## Debug mode and CLI flags

- Press `Cmd+Shift+D` (macOS) or `Ctrl+Shift+D` (Windows) to toggle Debug mode.
- CLI flags: `--toggle-transcription`, `--toggle-post-process`, `--cancel`, `--start-hidden`, `--no-tray`, `--debug`, `--list-devices`, `--list-models`, `--help`.
