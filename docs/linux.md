# Kalima on Linux

Linux asks for no permissions when you set Kalima up. Whether the shortcut works in every app, and whether your words are typed for you, depends on your desktop.

Start by finding out which kind you have:

```bash
echo "$XDG_SESSION_TYPE"
```

## If it says `x11`

The shortcut works in every app. For pasting, install `xdotool`:

```bash
sudo apt install xdotool
```

## If it says `wayland`

Wayland keeps apps from seeing your keys and from typing into each other, so both take a step.

### 1. The shortcut

Kalima's own shortcut may only work while its window is in front. Add one in your desktop's settings that runs this command:

```bash
kalima --toggle-transcription
```

- **GNOME:** Settings › Keyboard › View and Customize Shortcuts › Custom Shortcuts, then **+**.
- **KDE Plasma:** System Settings › Keyboard › Shortcuts › Add New › Command or Script.
- **Hyprland:** `bind = SUPER, period, exec, kalima --toggle-transcription`
- **Sway:** `bindsym $mod+period exec kalima --toggle-transcription`

With the AppImage, use the full path of the file instead of `kalima`. Press once to start and again to stop. Holding a key down doesn't work this way. For that, see [hold to talk on Wayland](#hold-to-talk-on-wayland).

### 2. Pasting

- **GNOME and KDE:** `ydotool` and `wl-clipboard`
- **Sway, Hyprland and others:** `wtype` and `wl-clipboard`

Kalima finds them by itself. `wtype` needs nothing more. `ydotool` needs its service running, and you in the `input` group:

```bash
sudo apt install ydotool wl-clipboard
sudo usermod -aG input "$USER"
systemctl --user enable --now ydotool
```

> [!WARNING]
> Every app you run can then read what you type, and type for you. If you'd rather not, set **How the text goes in** to **Copy only** in Settings, and paste with `Ctrl+V` yourself.

Log out and back in, click into a text field and try it:

```bash
ydotool type "hello"
```

If you log in automatically, logging out may not be enough. Restart the computer instead.

## If words land in the wrong place, or nowhere

Turn off **Show the bar** in Settings. On some desktops the bar is an ordinary window that takes the focus. On Linux it's off until you turn it on.

## Hold to talk on Wayland

Kalima can read the keys itself, once you're in the `input` group (see the warning above). There's no switch for this in Settings yet, so quit Kalima and change its settings file:

```bash
sed -i 's/"keyboard_implementation": *"tauri"/"keyboard_implementation": "handy_keys"/' ~/.local/share/com.yeegz.kalima/settings_store.json
```

Then open Kalima again.

## Keyboards other than QWERTY

`ydotool` presses keys by their place on the keyboard, so on layouts such as bépo or Dvorak pasting presses the wrong one. A small script can press the right one. Save this as `~/.local/bin/kalima-paste`. It's for bépo, where `v` is on key 22. On Dvorak use 52.

```sh
#!/bin/sh
printf '%s' "$1" | wl-copy
sleep 0.1
ydotool key 29:1 22:1 22:0 29:0
```

Make it runnable, quit Kalima, and set these two in `~/.local/share/com.yeegz.kalima/settings_store.json`, with your own path:

```json
"paste_method": "external_script",
"external_script_path": "/home/you/.local/bin/kalima-paste"
```

## What has been tried

These steps come from [Handy](https://handy.computer/docs/linux), which Kalima is built on. Its users tried them on Ubuntu 26.04 with GNOME on Wayland. Nobody has gone through them with Kalima on a real Linux computer yet. If something doesn't work, please [open an issue](https://github.com/yeegz/kalima/issues). What has been tested is in [Platforms](platforms.md).
