# Depth, material, motion and feel: how Kalima should look and move on macOS 27

Researched 8 Dec 2026. Web sources, Apple's HIG and docs, Context7 (window-vibrancy, Motion) and read-only GitHub lookups. Nothing was installed or built. No reference app was run.

**Labels**

- **OBSERVED**: stated in the source at the URL given. Section 11 lists every URL.
- **INFERRED**: our reading, arithmetic or recollection. Check these before relying on them.
- **3P**: a third-party claim with no primary source.

Read with: `00-design-study.md`, `01-design-system.md`, `raycast-and-mac-craft.md`, the frame notes, and the drafts in `../design-drafts/`.

---

## 0. One-screen summary

**The platform moved under us.**

- macOS 27 ("Golden Gate") walked back part of Tahoe:
  - Sidebars are edge-to-edge again, not floating glass panes.
  - Sidebar icons have colour again.
  - All windows share one smaller corner radius, applied to third-party apps automatically.
  - Users get a Liquid Glass opacity slider (OBSERVED, MacRumors).
- So the floating inset sidebar we might have copied from Tahoe is already dated. Kalima's flat, tinted, full-height sidebar (#ECEEF1 / #101116) is the right call for macOS 27.

**Transparency costs a lot in Tauri.**

- Any window effect (vibrancy or Liquid Glass) needs `transparent: true`.
- An open Tauri issue measured a transparent window re-compositing every frame, even when static: about 620 mW of GPU against 75 mW opaque (OBSERVED, tauri#15471).
- So the main window stays opaque. Depth there comes from surfaces and shadows, not blur.

**CSS blur in a floating window does not blur the desktop.**

- `backdrop-filter` inside a transparent Tauri window blurs only the page, not the apps behind it (OBSERVED, tauri#15512).
- The draft's `.chip` glass (white 74% + blur 24) will look like flat translucent white over other apps. It needs to be solid, or a native material.

**Liquid Glass from Tauri is possible but not worth it yet.**

- Tauri 2.12+ has `liquidGlassRegular` / `liquidGlassClear` window effects (OBSERVED).
- Problems:
  - Glass looks foggy in windows that never become key, which is exactly our pill (OBSERVED, window-vibrancy#208).
  - An open crash report covers packaged macOS 27 builds (OBSERVED, window-vibrancy#229).
  - Apple says glass belongs to the controls layer, used "sparingly" (OBSERVED, HIG Materials).
- Our pill is solid near-black by design anyway.

**Native where the OS is better.**

- Real traffic lights: use `titleBarStyle: "Overlay"`, `hiddenTitle`, `trafficLightPosition`. Delete the fake ones.
- Use native context menus (`Menu.popup()`) and the native menu bar.
- Play NSSound for start and stop cues.
- Read the accent colour and Reduce Transparency / Increase Contrast in Rust and pass them to CSS. WebKit does not expose `prefers-reduced-transparency` (OBSERVED, WebKit bug 175497).

**Feel comes from restraint plus a few exact recipes.**

- Hover appears instantly and fades out over 150 ms (OBSERVED, Linear CSS).
- Press scales to 0.97.
- Floating layers get three things: a hairline, a top-edge highlight and a soft wide shadow (OBSERVED, Linear and Raycast CSS).
- Dark mode is near-black (#08090A to #0B0C10), never #000. Each raised layer is about +5 RGB lighter (OBSERVED, Linear).
- Frequent actions get no animation. Rare moments may delight (OBSERVED, Emil Kowalski; Rauno Freiberg).

**Motion stack.**

- Use CSS transitions with our own tokens, plus springs written as CSS `linear()` curves (generated in section 8.6).
- Use a 30-line WAAPI FLIP helper for list moves.
- Skip framer-motion's full `motion` component (about 33 kB). If we need it, `motion/react-mini` `useAnimate` is 3.3 kB (OBSERVED, motion.dev).

**Depth hierarchy (section 8.4a).**

- Eight layers: ground → sidebar → content → cards → rows → selected or expanded row → popovers and sheets → the floating bar.
- Each layer is one step lighter, with a softer, wider shadow (light mode) or a top highlight (dark mode).
- No extra borders, boxes or text.

**Premium motion (sections 8.6a and 8.6b).**

- Five named springs in Apple's response/dampingFraction terms, each with a CSS `linear()` curve.
- No bounce on large surfaces. Matched enter and exit. Every motion can be retargeted.
- Only `transform` and `opacity` animate. WKWebView caps `requestAnimationFrame` at 60 fps (OBSERVED, WebKit bugs 294338 and 272226), so 120 Hz smoothness only comes from compositor CSS and WAAPI.
- Four signature moments carry the motion budget: the bar appearing, the text landing, the model finishing, and onboarding steps.
- Page change, row open and copy stay quiet.

**RTL.**

- Mirror progress, navigation and carousels, including their animation direction.
- Never mirror the logo, checkmarks, clocks or the voice bars' time axis. The bars are a level meter, not a timeline.
- Arabic needs more line height and zero tracking. Next to Latin capitals it needs about +10% (2 pt) of size (OBSERVED, Apple HIG and WWDC22).

---

## 1. macOS 26 Tahoe and macOS 27: window design for third-party apps

### 1.1 Liquid Glass: where it belongs

- **OBSERVED (HIG Materials):** Liquid Glass "forms a distinct functional layer for controls and navigation elements — like tab bars and sidebars — that floats above the content layer."
- **OBSERVED:** "Don't use Liquid Glass in the content layer." App backgrounds use standard materials.
- **OBSERVED:** "Use Liquid Glass effects sparingly." Standard components pick it up automatically.
- **OBSERVED:** The _regular_ variant blurs and adjusts luminosity. Use it for text-heavy components: alerts, sidebars, popovers. The _clear_ variant is only for components over rich media.
  - Over bright content, Apple suggests a dimming layer at **35% opacity** behind clear glass.
- **OBSERVED (HIG Materials, macOS):** Choose materials by meaning, not by the colour they give. Use vibrant system colours on top of them.
- **INFERRED for Kalima:** We have no media backgrounds and no toolbar. Glass has almost nothing to do in our main window. The design law ("no glass everywhere") agrees.

### 1.2 Tahoe (macOS 26) window anatomy

All OBSERVED from WWDC25 session 310, "Build an AppKit app with the new design", unless marked.

**Corners**

- Windows get "a softer, more generous corner radius, which varies based on the style of window".
- Windows with toolbars use a larger radius that wraps concentrically around the glass toolbar items.
- "Titlebar-only windows retain a smaller corner radius."
- Large corners can clip content near the edge. The fix is the `NSView.LayoutRegion` API with corner adaptation.

**Toolbar**

- Toolbar items sit on glass, and the whole toolbar "appears to float above the content".
- Toolbar glass flips light or dark when the content scrolled under it is very bright or very dark.

**Sidebar**

- In Tahoe, sidebars are "a pane of glass that floats above the window's content". Inspectors use edge-to-edge glass.
- A legacy `NSVisualEffectView` inside the sidebar "will prevent the glass material from showing through".

**Content under the sidebar**

- Set `automaticallyAdjustsSafeAreaInsets = true` on the content split item.
- `NSBackgroundExtensionView` mirrors and blurs content into the area under the sidebar.
- HIG Sidebars: "Extend visually rich content beneath the sidebar."

**Scroll edge effect**

- Two styles: soft ("progressively fades and blurs the content") and hard ("a more opaque backing").
- It is applied under toolbar items, titlebar accessories and split-item accessories.

**Controls**

- Mini, small and medium controls are "slightly taller". Large and the new extra-large become capsules; mini to medium stay rounded rectangles.
- No point heights are published. Apple says don't hard-code them.

**Corner numbers**

- No official numbers exist.
- 3P (Macworld; MacRumors forum): Tahoe toolbar windows are about **26 pt**; pre-Tahoe windows were **10 pt**.
- 3P (MacRumors forum, from the `NSConvolutionOverride1` default): Golden Gate uses **20 pt**.
- One forum poster says 12 → 16 pt; another source says "about 10 px on Tahoe". The numbers conflict. **Measure on this Mac** before matching any inner radius to the window.

### 1.3 macOS 27 Golden Gate: what changed again

OBSERVED, MacRumors article plus Cult of Mac and 9to5Mac summaries, June 2026:

- **One corner radius** for all windows, "not as dramatically rounded" as Tahoe. It applies to third-party apps automatically, with no developer work.
- **Sidebars no longer float.** They are edge-to-edge with no sidebar shadow, and sidebar icons are coloured again.
- **Uniform toolbars** return.
- **A Liquid Glass slider** in System Settings → Appearance runs from clear to more opaque and tinted. Even the clearest setting is less clear than WWDC25's glass.
- **More depth cues:** "a darkened edge and brighter specular highlights". Active windows are easier to spot through sidebar design, opacity and **window shadow changes**.

**What this means for Kalima (INFERRED):**

- Keep the sidebar flat and full height, the same tint from top to bottom, running under the traffic lights.
- Don't float it, don't give it its own shadow, and don't inset it.
- Let the system draw the window corner and shadow. Then we inherit whatever 27.x does next.

### 1.4 Reduce Transparency and Increase Contrast

- **OBSERVED (Tom's Guide, Eclectic Light, Six Colors, TidBITS):**
  - Reduce Transparency removes the transparency and Liquid Glass effects.
  - Increase Contrast adds **solid borders** around controls, notifications, the Dock and so on.
  - On the Mac, turning on Increase Contrast **forces Reduce Transparency on** and locks it.
  - 26.1 added a separate "Tinted" appearance that raises material opacity.
- **OBSERVED (HIG Materials):** Both glass variants change their look under these settings.
- **OBSERVED (tauri#15512 and WebKit bug 175497):** WKWebView supports `prefers-reduced-motion` and `prefers-contrast`, but **not** `prefers-reduced-transparency`.
- **What Kalima does:**
  - Rust reads `NSWorkspace.accessibilityDisplayShouldReduceTransparency`, `…ShouldIncreaseContrast` and `…ShouldReduceMotion`, and listens for changes.
  - It sets `data-reduce-transparency`, `data-contrast="more"` and `data-reduce-motion` on `<html>` (INFERRED design; the API exists per docs.rs objc2-app-kit).
  - Under Increase Contrast:
    - Every `--line` goes to 22% ink.
    - Every elevated surface gets a 1 px solid ring at 35% ink.
    - Shadows stay; ink-3 is promoted to ink-2.
    - This mirrors the system's "solid borders" behaviour (INFERRED).

### 1.5 What makes web-based Mac apps feel wrong, and the fixes

OBSERVED unless marked. Sources: Raycast technical deep dive, Vadim Demedes, yetone native-feel skill, Kilian Valkhof.

| Tell                                             | Fix                                                                                                                                                                                                                                                                                                       |
| ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Pointer cursor on buttons and rows               | `cursor: default` everywhere. Use `text` only in editable fields, and `pointer` only for links that leave the app. Raycast uses no `cursor: pointer` on controls. **The drafts have 6 `cursor:pointer` rules (`app_css.txt` ×4, `ds_css.txt` ×2).**                                                       |
| Selectable UI chrome                             | `user-select: none` on chrome (labels, headings, buttons). Selection stays on in history text, transcripts and fields. Also `-webkit-touch-callout: none`, and `spellcheck="false"` on non-prose inputs.                                                                                                  |
| Web context menu (Reload, Inspect)               | Replace it with a native `Menu.popup()` from a `contextmenu` handler, or turn it off in release builds with `tauri-plugin-prevent-default`.                                                                                                                                                               |
| Hover highlight on everything                    | Raycast: "no hover highlights on most controls". Native sidebar rows have **no** hover. Buttons keep the design law's one hover fill. Rows reveal their action icons on hover but don't tint.                                                                                                             |
| Page fades and slides between routes             | Native apps cut. Fade the incoming content only (section 8.6).                                                                                                                                                                                                                                            |
| Smooth `scrollTo`                                | Use `behavior: 'auto'` (yetone).                                                                                                                                                                                                                                                                          |
| The whole window rubber-bands                    | Set `html, body { overflow: hidden; overscroll-behavior: none }`. Make the main pane the only scroller and let it keep WebKit's native elastic bounce, as an NSScrollView would. The sidebar never bounces (INFERRED: this reconciles yetone's two conflicting tips).                                     |
| Custom scrollbars                                | Leave WebKit's overlay scrollbars alone. They fade like native ones.                                                                                                                                                                                                                                      |
| Web fonts for body text                          | Use `-apple-system, BlinkMacSystemFont` (SF Pro, plus SF Arabic automatically for Arabic). Alexandria only for display moments.                                                                                                                                                                           |
| Focus ring on mouse click                        | Use `:focus-visible` only. One ring: 3 px in the system accent at about 40% alpha (section 8.4).                                                                                                                                                                                                          |
| Blue brand selection colour                      | Use the **user's accent colour**, passed from Rust as `--accent` from `NSColor.controlAccentColor`. CSS `AccentColor` may not follow the system setting in WebKit (OBSERVED, WebKit bug 254578, unclear if fixed). Then `::selection { background: color-mix(in srgb, var(--accent) 30%, transparent) }`. |
| Blank or white flash on show                     | Keep the window pre-created and ordered front at `alphaValue = 0`. Render, wait for the next presentation update, then show. Set the window background colour to match `--ground` in each theme. Raycast and yetone both use this.                                                                        |
| Startup font jank                                | Pre-warm the Arabic and emoji fallback fonts with a hidden span at launch (yetone A.9).                                                                                                                                                                                                                   |
| Drag only on a small handle                      | Make the whole top strip a `data-tauri-drag-region`. Double-click zooms (Tauri's drag.js does this). Buttons inside opt out automatically.                                                                                                                                                                |
| `-webkit-font-smoothing: antialiased` everywhere | macOS has no subpixel AA any more. It only thins light-on-dark text. Use it on the dark pill and in dark mode, not in light mode (INFERRED from MDN).                                                                                                                                                     |
| Animated window resize stutter                   | Animate resizes natively: `NSAnimationContext`, about 0.18 s, ease-out, implicit animation. Never animate a webview's layout to fake a window resize (yetone A.4).                                                                                                                                        |
| The window looks focused when it isn't           | On `blur`, dim the selection fill to 50% and the primary button's lip (Vadim Demedes: muted "unfocused" colours).                                                                                                                                                                                         |
| Esc, ⌘W, ⌘, and ⌘F do nothing                    | Wire them all. Esc closes sheets and popovers, then clears search.                                                                                                                                                                                                                                        |

---

## 2. What Tauri 2 can do on macOS

From a dedicated research pass (all OBSERVED with URLs in section 11 unless marked). Our fork: **tauri 2.11.5**, window-vibrancy **0.6.0** (pulled in by Tauri), **tauri-nspanel v2.1** for the pill. The current Tauri is 2.13.0. This Mac selects the **macOS 27.2 SDK**.

### 2.1 Vibrancy (NSVisualEffectView)

- `apply_vibrancy(window, material, state, radius)`. It must run on the main thread. `state` defaults to follow-window-active; `radius` defaults to 0.
- Materials: Titlebar, Selection, Menu, Popover, Sidebar, HeaderView, Sheet, WindowBackground, **HudWindow**, FullScreenUI, Tooltip, ContentBackground, **UnderWindowBackground**, UnderPageBackground. A material too new for the running OS falls back to AppearanceBased.
- Tauri config: `"transparent": true` plus `"windowEffects": { "effects": [...], "state": "active", "radius": 16 }`. `macOSPrivateApi` is a no-op since 2.12.1.
- Known open bugs:
  - Transparent windows lose their border and shadow after focus changes (#8255). The workaround is `shadow: false`.
  - Undecorated windows get a dark border (#4243).
  - Overlay windows lose the light inner border (#14394).
  - The webview doesn't clip to the effect radius (#14165, #9287).
  - **Two window-vibrancy versions in one binary fail to link** (#15478). Don't add window-vibrancy directly while on 2.11.

### 2.2 Liquid Glass

- **Built in since Tauri 2.12:** `"effects": ["liquidGlassRegular", "sidebar"]`. Glass on macOS 26+, the material as a fallback on older systems. The glass goes _below_ the WKWebView. window-vibrancy 0.8.1 adds `.interactive()` on macOS 27.
- **Apple API:** `NSGlassEffectView` (cornerRadius, tintColor, style regular/clear, contentView) and `NSGlassEffectContainerView`, public since macOS 26. objc2-app-kit 0.3.2 binds them.
- **Community crates:** `tauri-plugin-liquid-glass` 0.1.6, `liquid-glass` 0.1.0 (a week old, 1 star), `macos-liquid-glass` 1.0.0-beta.9. None is mature.
- **Blocking risks for us:**
  - Glass looks inactive and foggy in non-key windows and NSPanels (window-vibrancy#208). Our pill never takes focus.
  - SIGABRTs reported in packaged macOS 27 builds with WKWebView + NSGlassEffectView (window-vibrancy#229).
- **SDK look:** macOS picks the new design from the SDK the main executable links against. Cargo uses the `xcrun` SDK, 27.2 here, so a fresh build should get the new chrome (INFERRED). Verify with `vtool -show-build <binary>`. Never set `UIDesignRequiresCompatibility`.
- On macOS 26+, the standard title bar takes its colour from the page's `<html>` background (#15707). Keep `<html>` painted `--ground`.

### 2.3 Title bar, traffic lights, shadow and corners

- `titleBarStyle`: `Visible`, `Transparent` or `Overlay`. Overlay = full-size content view plus a transparent title bar, so we draw under it and must provide our own drag region.
- `hiddenTitle: true`. `trafficLightPosition` needs Overlay and `decorations: true` (since 2.4). **There is no runtime setter.**
- Two reset bugs were fixed in **2.12**: after `setTitle` (#13044) and after leaving fullscreen (#15451). Our 2.11.5 still has them (INFERRED).
- Tahoe bugs (open): the disabled zoom button turns black in light Overlay (#14253). The title bar height changes on a fullscreen round trip (#16434).
- `decorations: false` loses the traffic lights and system corners. Its shadow goes stale. **Keep decorations on** for the main window.
- Overlay windows can't be dragged while unfocused (#4316, open). It's minor for a settings window.

### 2.4 Menus

- App menu from Rust: `MenuBuilder`, `SubmenuBuilder`, `PredefinedMenuItem` (Edit, Window and Services behave natively), check and icon items. 2.13 adds `section_header`, `paste_and_match_style` and templated icons.
- Context menus from JS: `Menu.new({ items })`, then `menu.popup()` inside a `contextmenu` listener with `preventDefault()`. The promise resolves when the menu _shows_, not when an item is picked.

### 2.5 Haptics and sound

- `NSHapticFeedbackManager` works only on Force Touch trackpads, and only while the user is touching them. The system may ignore calls. A hotkey press is not a trackpad touch, so **haptics are useless for dictation** (INFERRED from Apple's doc).
  - They could help when dragging the pill to snap to an edge (alignment pattern), if the drag uses the trackpad.
- `tauri-plugin-haptics` is mobile only.
- Sound: `NSSound::soundNamed("Tink").play()` from Rust (objc2-app-kit feature `NSSound`). System sounds here: Basso, Blow, Bottle, Frog, Funk, Glass, Hero, Morse, Ping, Pop, Purr, Sosumi, Submarine, Tink.
  - Our own 80–150 ms cues should be bundled files played through NSSound (INFERRED), so they respect the system output device and don't need the webview awake.

### 2.6 Performance on Apple Silicon

- **Transparent windows:** the whole window re-composites every frame, even when static. About 620 mW GPU against about 75 mW opaque at 120 Hz on an M5 Pro. The cost drops to about zero when the window is covered (#15471, open, upstream). An M1 Pro should be proportionally worse (INFERRED).
- **Vibrancy:** no measurements found. It's WindowServer blur, so the cost scales with area and with how much changes behind the window (INFERRED).
- **CSS `backdrop-filter`:** GPU work inside the page that never reaches the desktop. Cheap for a few small elements, costly over large animated areas (INFERRED).
- **Throttling:** `backgroundThrottling` (`disabled` | `suspend` | `throttle`) maps to WebKit's `inactiveSchedulingPolicy` on macOS 14+. Raycast keeps hidden windows "warm" at alpha 0 and turns off occlusion detection. That trades power for instant show.
- **The Electron Tahoe lag** came from overriding the private `_cornerMask`. No `cornerMask` was found in tao, wry or window-vibrancy, so Tauri shouldn't hit it.

---

## 3. What premium Mac apps do (numbers where they exist)

Most apps publish no numbers. The best primary data is the live CSS of linear.app and raycast.com, which is marketing-site CSS that shares the apps' visual language (INFERRED).

### Linear (OBSERVED, linear.app CSS and blogs)

- **Motion:**
  - `--speed-quickTransition: .1s`, `--speed-regularTransition: .25s`.
  - **`--speed-highlightFadeIn: 0s`, `--speed-highlightFadeOut: .15s`.** Hover appears instantly and fades out over 150 ms.
  - Popovers animate from `scale(.96)` + opacity 0.
  - Dropdowns take `.1s` with ease-out-quad.
- **Easing:**
  - ease-out-quad `cubic-bezier(.25,.46,.45,.94)`
  - ease-out-quart `(.165,.84,.44,1)`
  - ease-out-quint `(.23,1,.32,1)`
  - ease-out-expo `(.19,1,.22,1)`
  - ease-in-out-quart `(.77,0,.175,1)`
- **Dark surfaces:** level-0 `#08090a`, -1 `#0f1011`, -2 `#141516`, -3 `#191a1b` (about +5 RGB a step). Borders are 5% and 8% white. The header is 80% alpha with a 20 px blur.
- **Shadows:**
  - Light: tiny `0 1px 1px /9%`, low `0 1px 4px -1px /9%`, medium `0 3px 12px /9%`, high `0 7px 24px /6%`.
  - Dark: low `0 2px 4px /10%`, medium `0 4px 24px /20%`, high `0 7px 32px /35%`.
- **Popover recipe:** 1 px border + radius 8 + shadow-high. Every floating layer pairs a hairline with a shadow.
- **Type:** odd variable weights 510, 590 and 680. Sizes 11–13–15–18–20–24–36. Radii 4, 6, 8, 12, 16, 24, 32.
- **Principles:** themes come from 3 LCH inputs (base, accent, contrast). The 2026 refresh: "Don't compete for attention you haven't earned"; "Structure should be felt, not seen". It dimmed the sidebar, cut separators and moved to warmer greys.

### Raycast (OBSERVED, raycast.com CSS and technical deep dive)

- **Greys:** 900 `#07080a`, 800 `#0c0d0f`, 700 `#111214`, 600 `#1b1c1e`, 500 `#2f3031`. Window background `#111217`.
- **Most-used shadow:** a top-edge highlight `inset 0 1px #ffffff1a` (24 uses).
- **Button:** `inset 0 1px #ffffff0d, 0 0 0 1px #ffffff40, inset 0 -1px #0003`. Top light, a 25% ring and a bottom inner shade.
- **Window:** `0 0 0 .5px #000c, 0 4px 40px 8px #0006`.
- **Spring:** `--spring-1` is a CSS `linear()` curve with about 4.3% overshoot. It is used as `opacity .1s ease-in-out, transform .5s spring`. Opacity is quick; movement springs.
- **App rules:** no `cursor: pointer`, no hover highlights on most controls, no flicker. Native popovers and tooltips. A HUD at the bottom of the screen confirms actions that close the window, such as Copy. Toasts come in three styles: Animated (until done), Success and Failure.

### Others

- **Things 3:** "our own, custom built animation toolkit". "Everything … nicely animated for pop." The tapped to-do pops into a card while the list fades back. Haptics pair with drag (OBSERVED, Cultured Code, MacStories). No timings published. 3P: checkmark spring response 0.3 / damping 0.5.
- **Superhuman:** 100 ms is the ceiling; they aim for **under 50 ms**. "Minimal animations." Keyboard first, with shortcuts taught inline. Inbox Zero shows calm photography: the emotion is "serenity", not confetti (OBSERVED).
- **Wispr Flow:** "prioritized responsiveness over visible feedback". "Magic isn't flashy, it's frictionless." The start ping plays only once the mic records (OBSERVED).
- **Spokenly:** Panel, Notch and Capsule display styles. In Capsule, the text replaces the waveform (OBSERVED).
- **CleanShot X:** added a "subtle animation" to Quick Access (4.7.5). ⌘C copies; holding ⌥ keeps the overlay (OBSERVED).
- **Craft:** its own layout and animation engine, no SwiftUI or Auto Layout (OBSERVED).
- **Ivory:** the floating button "playfully bounce[s] and dock[s] itself to the nearest corner" (OBSERVED, MacStories).
- **Bear 2:** a custom font (Bear Sans, from Clarika) with a bigger x-height, because Avenir tired readers at small sizes (OBSERVED).
- **Arc, Mercury Weather, Notion Calendar:** no usable numbers found.

**Pattern across all of them (INFERRED):**

- Speed is the main feel. Motion is short, starts at once, and is removed from things used hundreds of times a day.
- Depth in light mode comes from hairline + soft shadow. In dark mode it comes from lighter surfaces + a top highlight.
- Delight is rare, earned, and often sound or imagery rather than movement.

---

## 4. The motion language: sources

### 4.1 Apple (OBSERVED, developer docs and WWDC23 "Animate with springs")

- **SwiftUI springs:**
  - `spring` defaults: duration 0.5, bounce 0.
  - `.smooth` bounce 0, `.snappy` 0.15, `.bouncy` 0.3 (all with duration 0.5).
  - `interactiveSpring` response 0.15, damping 0.86.
- **Core Animation:** `CASpringAnimation` defaults to stiffness 100, damping 10. Implicit animations default to **0.25 s**.
- **WWDC23 bounce guide:** 0.15 feels "brisk". 0.3 is noticeably bouncy. Be careful above 0.4. **Default to bounce 0**; add bounce for playful moments or at the end of a gesture. Springs keep their velocity when interrupted.
- **Conversion:** mass 1, stiffness = (2π / duration)², damping = 4π(1 − bounce) / duration. So the damping ratio ζ = 1 − bounce. The stiffness formula is OBSERVED; the damping one is INFERRED from the slide, but it is consistent with the bounce definition.
- **HIG Motion:** avoid motion on frequent interactions. Keep feedback animations brief and precise. Let people cancel motion. Pair it with sound or haptics.

### 4.2 Practitioners

- **Emil Kowalski (OBSERVED):**
  - UI motion stays **under 300 ms**. Ease-out for enter and exit; **never ease-in for UI**; ease-in-out for moving on screen.
  - Press 100–160 ms at scale 0.97. Tooltips 125–200 ms. Dropdowns 150–250 ms. Modals and drawers 200–500 ms.
  - Never animate from `scale(0)`; start at 0.9–0.97.
  - Popovers grow from their trigger.
  - Stagger 30–80 ms.
  - Use `blur(2px)` to hide imperfect crossfades.
  - Use transitions, not keyframes, for anything that can be interrupted.
  - **Frequency rule:** used 100+ times a day means no animation; tens of times a day, reduce it; rare, delight is allowed.
  - Strong curves: ease-out `cubic-bezier(.23,1,.32,1)`, drawer `cubic-bezier(.32,.72,0,1)`.
- **Rauno Freiberg (OBSERVED):**
  - Interactions should feel immediate at **≤200 ms**.
  - Dialogs scale from about 0.8 or more, never from 0. Buttons press to about 0.96.
  - Context menus appear **with no motion** but fade out. The picked item flashes briefly.
  - Motion must be interruptible and start from its source.
  - Use tabular numbers where numbers change.
- **Sonner (OBSERVED, source):**
  - Toast lifetime 4000 ms.
  - Enter `scale(.8)→1` in 300 ms; exit swipe 200 ms ease-out.
  - Stacked toasts shrink 0.05 each, with 14 px gaps.

### 4.3 Building it in React inside a Tauri webview, cheaply

| Option                                                    | Size          | Good for                                                | Notes                                                                                                          |
| --------------------------------------------------------- | ------------- | ------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| CSS transitions + tokens                                  | 0 kB          | hover, press, toggles, popovers, sheets, toasts, expand | Interruptible by design. Runs on the compositor when you animate only `transform` and `opacity`.               |
| CSS `linear()` springs                                    | 0 kB          | spring feel without JS                                  | Precomputed curves (section 8.6). WebKit has supported it since Safari 17.2 (INFERRED from memory; check MDN). |
| `@starting-style` + `transition-behavior: allow-discrete` | 0 kB          | enter animations on mount; exit to `display:none`       | Supported in recent WebKit (INFERRED; check MDN BCD on the macOS 27 WebKit).                                   |
| Web Animations API (`el.animate`)                         | 0 kB          | FLIP list moves, success-check draw, one-shot sequences | Our own ~30-line `flip()` helper.                                                                              |
| `motion/react-mini` `useAnimate`                          | **3.3 kB**    | imperative WAAPI with a nicer API                       | OBSERVED, motion.dev.                                                                                          |
| Motion `m` + `LazyMotion` + `domAnimation`                | ~5 kB + 24 kB | `AnimatePresence` exit animations, gestures             | OBSERVED. No layout animations.                                                                                |
| Motion + `domMax`                                         | ~5 kB + 38 kB | `layout`, `layoutId`, `Reorder`, drag                   | OBSERVED. Only worth it if History gets drag-reorder.                                                          |
| Full `motion` component                                   | ~33 kB        | everything                                              | OBSERVED. Not needed.                                                                                          |

- **Reduced motion in Motion:** `<MotionConfig reducedMotion="user">` turns off transform and layout animations but keeps opacity and colour (OBSERVED).
- **Recommendation (INFERRED):** CSS first, WAAPI FLIP for the two list moves, no Motion dependency.
  - If exit animations get painful, add `useAnimate` mini (3.3 kB) and nothing else.
  - The View Transitions API stays off (yetone A.8). It snapshots the whole page and makes a route change feel web-like.

---

## 5. Dark mode craft

- **Why not #000:**
  - Shadows can't show on black, so depth must come from lighter surfaces, hairlines and top-edge highlights (INFERRED; Linear and Raycast both do this).
  - Pure white text on pure black halates and smears on OLED and mini-LED when scrolling (3P, lookup.design via search snippet).
  - The design law also bans "dark grey" and asks for a tinted near-black.
- **Material Design:** base `#121212`. Elevation is shown as a white overlay at α = (4.5·ln(dp+1) + 2)%: 1 dp 5%, 2 dp 7%, 4 dp 9%, 8 dp 12%, 24 dp 16%. Text is at 87%, 60% and 38% (OBSERVED, MDC source and codelab).
- **Apple:** in dark mode, _base_ backgrounds recede and _elevated_ backgrounds advance; popovers and sheets switch automatically. Aim for 7:1 for small text. On macOS, give neutral custom components a little transparency so desktop tinting shows through (OBSERVED, HIG Dark Mode). iOS: systemBackground `#000`, secondary `#1C1C1E`, tertiary `#2C2C2E` (3P cheat sheet).
- **Linear:** `#08090a` → `#0f1011` → `#141516` → `#191a1b`, with 5–8% white hairlines. **Raycast:** `#07080a` → `#0c0d0f` → `#111214` → `#1b1c1e`, with a 10% white top highlight (OBSERVED).
- **Kalima's draft** (`#0B0C10` ground, `#15161B` surface, `#1D1E24` sunken) is in the right band.
  - Its surface step is +10 RGB, bigger than Linear's +5. That's fine for a calm app with few layers (INFERRED).
  - Add a fourth step for floating layers (`#1C1D23`). Keep sunken fields lighter than surfaces in dark, which reads as "filled" (INFERRED).

---

## 6. Arabic and RTL polish

- **Mirror (OBSERVED, HIG Right to left; WWDC22 "Design for Arabic"):**
  - Navigation order and back and forward.
  - Sliders, progress bars and their end glyphs.
  - Toggles, segmented controls, pagination dots, carousels and time-based charts (early time on the right).
  - "Both, the interaction and the animation of this component are inverted to match the UI direction" (carousels).
  - So sheets or pages that slide "forward" slide right-to-left, and a progress fill grows from the right.
- **Don't mirror:** logos, the checkmark, clocks, media, photos, the magnifying glass, and controls that mean a physical direction ("to the right").
  - **INFERRED for Kalima:** the voice bars are a loudness shape, not a timeline, so they don't mirror.
  - The working-state light band is a "progress" cue, so it should sweep right-to-left in RTL.
  - Our ة logo never flips.
- **Numerals:**
  - Never reverse the digits of a number.
  - Reverse a sequence of numerals that shows progress.
  - Egypt and Saudi Arabia use both Western and Eastern digits. Follow the locale, and allow the user's choice (OBSERVED, HIG and WWDC22).
- **Size and line height:**
  - Arabic is "slightly taller, especially with … dots, vocalization, and diacritic marks". Give it more vertical room to avoid clipping (OBSERVED, WWDC22).
  - Next to uppercase Latin, increase the Arabic size by **about 2 pt** (HIG) or **about 10%** (WWDC22).
  - Material calls Arabic a "tall" script that needs extra line height (OBSERVED).
  - No source gives an exact ratio. We use **+15% line height** for `:lang(ar)` (INFERRED; check visually in both SF Arabic and Alexandria).
- **Tracking and opacity:**
  - Never track Arabic. Use 0 letter-spacing, or the system font, which handles kashida itself.
  - Apply opacity to whole words, not per glyph, or joints show (OBSERVED, WWDC22).
  - The draft already zeroes tracking for `.pagetitle` and `.num` in RTL.
  - Watch for per-letter animations or gradients on Arabic text: never do them.
- **SF Arabic vs Alexandria:**
  - SF Arabic is "consistent with the Latin SF family" and switches optical sizes automatically (OBSERVED). It is the body voice and needs no size bump next to SF Pro in sentence case (INFERRED).
  - Alexandria is a Google Font with Arabic and Latin in one family. The weight and size match between its scripts is not verified here.
  - Test the 26 px page title in both scripts and adjust with `:lang(ar) { font-size-adjust }` or a 1–2 px bump only if the Arabic looks smaller (INFERRED).
- **Mixed bidi strings:**
  - Wrap user content (transcripts, app names, dictionary pairs) in `<bdi>`, or use `dir="auto"`, so an English app name inside an Arabic sentence doesn't scramble punctuation.
  - Align paragraphs of three or more lines by **their own language**, not the UI direction (OBSERVED, HIG). History rows that hold English transcripts in an Arabic UI stay left-aligned inside a right-aligned list column.
  - Use logical CSS properties everywhere (`inset-inline-start`, `margin-inline`, `text-align: start`). The draft mostly does this already.

---

## 7. Review of the current drafts (`../design-drafts/`)

1. **Fake traffic lights** (`span.tl` ×3 in `app_markup.html` and `onb_markup.html`). Replace them with real ones through Overlay + `trafficLightPosition`. In the mock-ups, keep them only as an illustration.
2. **`cursor:pointer`** in `.navbtn`, `.hrow`, `.erow`, `.select`, `.btn` and `.link`. Remove them all, except external links.
3. **`.navbtn:hover` tint on sidebar rows.** Native sidebars don't hover-tint. Remove it. Keep the `aria-current` fill.
4. **`.chip` glass with `backdrop-filter`.** It won't blur the desktop in a transparent overlay window. Make chips solid (`#131315` with the pill ring) or put them inside the pill's own surface.
5. **Panel radius 20 inside a window whose system radius is about 16–20 pt on macOS 27** looks bubblier than the frame. Use 16 for panels and 12 for cards (section 8.3).
6. **The dark `--raised` already has a top highlight.** The light `--raised` has no hairline; white on #F5F6F8 is very low contrast. Add a 0.5 px 6% ring (section 8.4).
7. **The working light band** loops "until the text is ready". That's acceptable as a bounded progress cue, but cap it: stop after 8 s and show quiet text instead. Under reduced motion, show no sweep. In RTL, sweep right-to-left.
8. **The bar's rAF loop** in `onb_script.js` already gates on `isAnimating`, which is good. In the real pill, stop rAF entirely when the panel is ordered out. The transparent window composites every frame it is visible.
9. **Fixed px line heights** (17 px for 12 px text) will clip Arabic diacritics. Add `:lang(ar)` overrides.

---

## 8. What Kalima should do (the spec)

### 8.1 Window material

- **Main window: opaque.** Use `decorations: true`, `titleBarStyle: "Overlay"`, `hiddenTitle: true` and `trafficLightPosition: { x: 18, y: 22 }`. The position is INFERRED: tune it so the lights centre on the sidebar's first 52 pt strip.
- Ground `#F5F6F8` / `#0B0C10`. Set the native window background to the same colour per theme so there is never a flash or a mismatched title bar (#15707).
- The system draws the corners and shadow. We draw **no** window radius or shadow in CSS.
- **No vibrancy and no Liquid Glass in the main window for v1.** The reasons:
  - transparency costs about 8× GPU (#15471);
  - macOS 27 moved away from floating glass sidebars;
  - the design law says no glass everywhere.
- Revisit `["liquidGlassRegular", "sidebar"]` behind a setting only after upgrading to Tauri 2.13 and measuring with `powermetrics`.
- **Onboarding window:** the same chrome, opaque. The "stage" gradient is content, so it's fine.
- **Pill (NSPanel):** transparent, `shadow: false` on the window, shape and shadow drawn in CSS. Make the panel only as big as the pill plus the shadow bleed: 16 px on the sides, 24 px at the bottom.
  - Order it out when idle, so it costs nothing.
  - **No vibrancy:** the pill is solid `#131315` in both themes.
- **Never use `backdrop-filter`** in the pill window. It can't reach the desktop.
- **Upgrade to Tauri 2.13 first:** this fixes the traffic-light resets and lets us use window-vibrancy without the link clash.

### 8.2 Sidebar

- Full height, edge-to-edge, flat tint: `--side` `#ECEEF1` / `#101116`. No inset, no float, no shadow of its own (macOS 27 style).
- The boundary with the content is a tone change only: no hairline and no shadow. The design law bans stacked hairlines, and Linear says "structure should be felt, not seen".
- Rows 32 pt tall with 16 px icons, 13 px medium labels and an 8 px radius, inset 12 px from the sidebar edge.
- Selection: ink 6% / white 8% fill. **It moves instantly**, as in native macOS and Raycast. No hover tint.
- When the window is inactive, the selection fill drops to 4% / 5% and icons go to ink-3.
- Icons are monochrome ink-2. The selected icon is ink (INFERRED). macOS 27 brings back coloured sidebar icons, but our calm black-and-white brief wins. Revisit if it looks dead next to Finder.
- The top 52 pt strip (traffic lights) is a drag region.

### 8.3 Corner radii (concentric)

- **Rule:** inner radius = outer radius − gap between them, whenever two rounded shapes are nested within about 12 px. Further apart, they're independent (INFERRED from Apple's concentric language in WWDC25-310 and SwiftUI `ConcentricRectangle`).
- The window radius is system-drawn and not readable from JS. Keep content 16 px or more from the window corners so nothing fights it.

| Token         | px  | Use                                                              | Concentric check                |
| ------------- | --- | ---------------------------------------------------------------- | ------------------------------- |
| `--r-key`     | 6   | keycaps                                                          | —                               |
| `--r-control` | 8   | buttons (32 pt), fields, selects, sidebar rows, popover items    | —                               |
| `--r-thumb`   | 6   | segmented thumb inside a 2 px-padded 8 px track                  | 8 − 2 = 6 ✔                    |
| `--r-card`    | 12  | history rows group, list cards, toasts, popovers, menus (custom) | a 4 px-inset item inside → 8 ✔ |
| `--r-panel`   | 16  | settings panels, onboarding cards, sheets                        | a 4 px-inset card → 12 ✔       |
| `--r-large`   | 12  | 40 pt onboarding buttons (radius 12 at height 40)                | —                               |
| `--r-pill`    | 999 | the dictation pill, chips, toggles                               | —                               |

This changes the draft from controls 9 / cards 14 / panels 20 to 8 / 12 / 16. The draft's segmented control (9/7) becomes 8/6.

### 8.4 Elevation tokens

Light uses hairline + soft two-stage shadow. Dark uses lighter surfaces + top highlight + deeper shadow. Exact values below, built from the draft plus the Linear and Raycast recipes (INFERRED values).

| Level           | Surface L / D                | Light `box-shadow`                                                                                                                        | Dark `box-shadow`                                                                                                                         | Use                                                   |
| --------------- | ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| **e0 flat**     | ground `#F5F6F8` / `#0B0C10` | none                                                                                                                                      | none                                                                                                                                      | page, sidebar `#ECEEF1` / `#101116`                   |
| **e-1 sunken**  | `#ECEEF2` / `#1D1E24`        | `inset 0 0 0 0.5px rgba(16,18,26,0.04)`                                                                                                   | `inset 0 0 0 0.5px rgba(255,255,255,0.04)`                                                                                                | fields, tracks, segmented track, keycap wells         |
| **e1 raised**   | `#FFFFFF` / `#15161B`        | `0 0 0 0.5px rgba(16,18,26,0.06), 0 1px 2px rgba(16,18,26,0.05), 0 12px 32px -8px rgba(16,18,26,0.08)`                                    | `inset 0 1px 0 rgba(255,255,255,0.05), 0 0 0 0.5px rgba(255,255,255,0.06), 0 1px 2px rgba(0,0,0,0.40), 0 14px 34px -6px rgba(0,0,0,0.45)` | panels, cards, the sidebar's hotkey card              |
| **e2 floating** | `#FFFFFF` / `#1C1D23`        | `0 0 0 0.5px rgba(0,0,0,0.10), 0 4px 12px rgba(16,18,26,0.08), 0 16px 40px rgba(16,18,26,0.14)`                                           | `inset 0 1px 0 rgba(255,255,255,0.07), 0 0 0 0.5px rgba(255,255,255,0.10), 0 4px 12px rgba(0,0,0,0.35), 0 18px 44px rgba(0,0,0,0.55)`     | custom popovers, toasts, the in-window HUD, dropdowns |
| **e3 overlay**  | pill `#131315` (both)        | `inset 0 0 0 1px rgba(255,255,255,0.08), inset 0 1px 0 rgba(255,255,255,0.10), 0 0 0 0.5px rgba(0,0,0,0.35), 0 6px 18px rgba(0,0,0,0.22)` | `inset 0 0 0 1px rgba(255,255,255,0.10), inset 0 1px 0 rgba(255,255,255,0.12), 0 0 0 0.5px rgba(0,0,0,0.60), 0 8px 22px rgba(0,0,0,0.45)` | the pill and its chips over other apps                |
| **modal scrim** | —                            | `rgba(16,18,26,0.18)`                                                                                                                     | `rgba(0,0,0,0.45)`                                                                                                                        | behind sheets                                         |

**Button lips** (keep the draft's design-law lip):

- Light primary: `inset 0 1px 0 rgba(255,255,255,0.14), 0 1.5px 0 #5C5C63, 0 2px 6px rgba(0,0,0,0.12)`.
- Dark primary (light button): `inset 0 1px 0 #FFF, inset 0 -1px 0 rgba(0,0,0,0.12), 0 1px 2px rgba(0,0,0,0.5), 0 6px 16px rgba(0,0,0,0.35)`.

**Increase Contrast** (`data-contrast="more"`): add `0 0 0 1px rgba(ink,0.35)` to e1–e3, set `--line` to 22%, and remove the 0.5 px rings (they're replaced).

**Hairlines:** only inset row dividers inside a card: 0.5 px, `--line` (ink 8% / white 8%), inset to the text start. Never a hairline plus a ring on the same edge.

### 8.4a Depth hierarchy of the main window, layer by layer

**The principle.** Depth comes from **material and light**: a change of tone, a soft shadow, a top-edge highlight. It never comes from extra borders, boxes, labels or helper text.

Each layer sits one step "closer" than its parent:

- In light mode, closer means **whiter, with a shadow underneath**.
- In dark mode, closer means **lighter, with a highlight on top and a deeper shadow underneath**. Shadows barely read on near-black, so the lightness step carries most of it.

This is how Linear and Raycast build depth (OBSERVED, site CSS, section 3). It is how Material defines dark elevation (OBSERVED). It also matches Apple's base and elevated backgrounds (OBSERVED, HIG Dark Mode).

**The eight layers.** All values are INFERRED from the recipes above unless marked.

| #   | Layer                                                       | Background L / D                                                                                                                                             | Edge treatment (exact)                                                                                                                                                                                                                                                                                                                                                                                                                | Radius (concentric)                                                                                    | Spacing to neighbours                                                                                                                                                                    |
| --- | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | **Window ground** (canvas behind everything)                | `#F5F6F8` / `#0B0C10`. Native window background set to the same value                                                                                        | **System** window shadow and corner (Rust, decorations on). No CSS edge.                                                                                                                                                                                                                                                                                                                                                              | System (~16–20 pt on 27; measure)                                                                      | —                                                                                                                                                                                        |
| 2   | **Sidebar**                                                 | `#ECEEF1` / `#101116`. In light it sits _below_ the content (darker = further away); in dark it sits _slightly above_ the ground, like a native dark sidebar | **None.** A tone change only; no divider line, no shadow. This is macOS 27's edge-to-edge sidebar "with no sidebar shadowing" (OBSERVED, MacRumors).                                                                                                                                                                                                                                                                                  | Square inside the window; the window corner clips it                                                   | Width 212. Rows inset 12 from the sidebar edges. 52 pt top strip for the traffic lights.                                                                                                 |
| 3   | **Page content area** (the scroller on the ground)          | Same as the ground; **no box**                                                                                                                               | **Soft top edge:** when content scrolls under the title strip, a 24 px fade mask `mask-image: linear-gradient(to bottom, transparent 0, #000 24px)` on the scroller. No sticky slab, no hairline. This is the web version of Tahoe's soft scroll edge effect (OBSERVED, WWDC25-310) and follows the design law's "fade it into the page".                                                                                             | —                                                                                                      | Padding 32 top / 36 sides / 40 bottom. Title block to first card: 24. Max content width 760, centred.                                                                                    |
| 4   | **Section cards** (grouped settings, history list, stats)   | `#FFFFFF` / `#15161B`                                                                                                                                        | **e1:** light `0 0 0 0.5px rgba(16,18,26,0.06), 0 1px 2px rgba(16,18,26,0.05), 0 12px 32px -8px rgba(16,18,26,0.08)`; dark `inset 0 1px 0 rgba(255,255,255,0.05), 0 0 0 0.5px rgba(255,255,255,0.06), 0 1px 2px rgba(0,0,0,0.40), 0 14px 34px -6px rgba(0,0,0,0.45)`                                                                                                                                                                  | **12** (grouped rows) or **16** (feature panels with ≥16 padding)                                      | 24 between cards. Inner padding **4** for row groups (so rows can carry their own fill); 20 for prose panels. A section heading sits _on the ground_ 8 above its card, not inside a box. |
| 5   | **Rows inside a card**                                      | Transparent (they're the card)                                                                                                                               | **Inset divider only between rows:** 0.5 px `--line`, starting at the text edge (after the icon). No row borders, no row shadows.                                                                                                                                                                                                                                                                                                     | **8** = 12 − 4 ✔                                                                                      | Height 44 (settings) / 58 (history). Horizontal padding 12. Icon 16 with a 12 gap.                                                                                                       |
| 6a  | **Selected row**                                            | ink 6% / white 8% fill                                                                                                                                       | None. The fill alone, and the dividers on both sides of a selected row hide (they'd stack on the fill).                                                                                                                                                                                                                                                                                                                               | 8                                                                                                      | Same as a row.                                                                                                                                                                           |
| 6b  | **Expanded row** (history item opened in place)             | `#FFFFFF` / `#1C1D23`; lifts to the _next_ layer                                                                                                             | **e1.5:** light `0 0 0 0.5px rgba(16,18,26,0.08), 0 2px 4px rgba(16,18,26,0.04), 0 10px 28px -6px rgba(16,18,26,0.16)`; dark `inset 0 1px 0 rgba(255,255,255,0.07), 0 0 0 0.5px rgba(255,255,255,0.08), 0 10px 28px -6px rgba(0,0,0,0.55)`. Sibling rows' text dims to 60%, so the open one comes forward the way Things' to-do "pops out into a card … while the rest of the list fades into the background" (OBSERVED, MacStories). | **12**: the expanded row grows 4 px outward with `margin-inline: -4px`, matching the card's own radius | 8 gap above and below. The dividers next to it hide.                                                                                                                                     |
| 7   | **Popovers, custom menus, sheets**                          | `#FFFFFF` / `#1C1D23`                                                                                                                                        | **e2** (section 8.4). Sheets also get the scrim (`rgba(16,18,26,0.18)` / `rgba(0,0,0,0.45)`). Native menus and context menus use the system material. Linear pairs a hairline with shadow-high on every popover (OBSERVED).                                                                                                                                                                                                           | Popover / menu **12**, with items 8 at a 4 inset ✔. Sheet **16**.                                     | Popover 6 from its trigger. Sheet: centred, max width 520, padding 24, at least 48 from the window edges.                                                                                |
| 8   | **Floating dictation bar** (its own panel above other apps) | `#131315` in both themes                                                                                                                                     | **e3** (section 8.4): a 10% white inner ring, a top highlight, and a 0.5 px black outer ring for light wallpapers, plus a soft drop. Wispr uses a solid near-black capsule; Spokenly a frosted card with a thin coloured rim (OBSERVED, frame notes). We take Wispr's solid material plus Raycast's top highlight.                                                                                                                    | 999 (capsule)                                                                                          | 16 above the Dock or screen bottom. Chips 8 above the pill.                                                                                                                              |

**How depth changes with interaction** (INFERRED values; Raycast, Linear and Things for the principles):

- **Hover.** No layer changes depth on hover. Buttons tint (section 8.5). Cards never lift, glow or zoom (design law bans it). Rows don't tint.
- **Press.** The pressed element scales 0.97 and its shadow tightens, as if pushed closer to its parent:
  - The primary lip goes `0 1.5px 0` → `0 0.5px 0`.
  - The drop shadow's blur halves.
  - The element moves 0.5 px down.
  - All of this takes 80 ms; release takes 160 ms.
- **Expand** (row 5 → 6b), in this order:
  - The fill and shadow fade in.
  - The row grows 4 px outward.
  - Its siblings dim.
  - Collapse reverses the order.
- **Drag** (only if we add drag-to-reorder for snippets or dictionary):
  - The picked item rises to layer 7: e2 shadow plus `scale(1.02)`, 120 ms.
  - The others move by FLIP.
  - On drop, the item settles back to layer 4/5 on a critically damped spring (response 0.30, dampingFraction 1.0).
  - Things pairs drag with a lift and haptics (OBSERVED, MacStories).
- **Page enter.** The whole content area (layer 3 and everything in it) fades in as **one unit**: opacity 0 → 1 over 120 ms.
  - Cards don't stagger in one by one, which avoids the banned "everything fading in on load".
  - The sidebar (layer 2) never moves.

**Where System Settings fits (INFERRED, from recollection of macOS 26; not measured).** System Settings groups its rows into rounded boxes on a flat ground, with inset dividers and no headers inside the box. Our layers 4–5 follow the same grammar. We add a real (soft) shadow in light mode, because the design law wants depth, where System Settings uses a tone step only. Craft builds cards on its own engine; no numbers were found.

### 8.5 Hover, press, focus and selection (one component, everywhere)

- **Hover** (buttons, icon buttons and links only; never list or sidebar rows):
  - The fill moves toward ink by 6% (light) or white by 8% (dark).
  - **In: 0 ms. Out: 150 ms ease-out** (Linear's highlight recipe).
  - The primary button gets brightness ×1.08 instead.
- **Rows:** no hover fill. Action icons fade in at 0 ms and out over 120 ms on hover or focus-within.
- **Press:** `scale(0.97)`, **in 80 ms** `cubic-bezier(.25,.46,.45,.94)`, **release 160 ms** with the same curve.
  - Applies to buttons, chips, cards that act as buttons, and the pill when clicked.
  - Rows don't scale; they flash the selection fill for 1 frame (Rauno's "picked item flashes").
- **Focus:** `:focus-visible` only. `box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 40%, transparent)`, with `--accent` from Rust (the user's system accent). No transition in; 120 ms out.
- **Selection:**
  - Sidebar and lists: ink 6% / white 8%, radius 8, instant.
  - Segmented controls: a sliding thumb (240 ms move token).
  - Text: `::selection` is the accent at 30%.
- **Disabled:** 40% opacity, no hover, no press, `cursor: default`.
- **Inactive window:** selection 4% / 5%, the primary lip flattened, focus ring hidden.

### 8.6 Motion tokens

Durations are in ms. Curves:

```css
--ease-out: cubic-bezier(0.23, 1, 0.32, 1); /* quint: enters, reveals */
--ease-out-soft: cubic-bezier(
  0.25,
  0.46,
  0.45,
  0.94
); /* quad: press, colour, opacity */
--ease-move: cubic-bezier(
  0.2,
  0.8,
  0.2,
  1
); /* on-screen movement (existing "Move") */
--ease-inout: cubic-bezier(
  0.77,
  0,
  0.175,
  1
); /* rare: things travelling a long way */
/* Springs as CSS linear(): Apple model, mass 1, ζ = 1 − bounce; CSS duration = settle time (±0.1%) */
--spring-snap: linear(
  0,
  0.062,
  0.192,
  0.338,
  0.476,
  0.595,
  0.692,
  0.77,
  0.829,
  0.875,
  0.909,
  0.934,
  0.953,
  0.966,
  0.976,
  0.983,
  0.988,
  0.991,
  0.994,
  0.996,
  0.997,
  0.998,
  0.999,
  1
); /* d .30 b 0   → 440ms */
--spring-brisk: linear(
  0,
  0.058,
  0.188,
  0.341,
  0.491,
  0.623,
  0.731,
  0.817,
  0.881,
  0.927,
  0.959,
  0.98,
  0.993,
  1,
  1.004,
  1.006,
  1.006,
  1.006,
  1.005,
  1.004,
  1.003,
  1.002,
  1.002,
  1
); /* d .35 b .15 → 490ms */
--spring-lively: linear(
  0,
  0.056,
  0.182,
  0.335,
  0.487,
  0.624,
  0.737,
  0.827,
  0.894,
  0.943,
  0.975,
  0.996,
  1.007,
  1.013,
  1.015,
  1.015,
  1.013,
  1.011,
  1.008,
  1.006,
  1.004,
  1.003,
  1.002,
  1
); /* d .40 b .20 → 540ms */
```

The five named springs in section 8.6a (`pill`, `pop`, `glide`, `surface`, `step`) are the ones the signature moments use. The three above stay as general-purpose tokens: `--spring-snap` for switch knobs and drops, `--spring-brisk` for toasts. Keep both sets in `tokens.css`.

These were generated from the WWDC23 formulas (stiffness = (2π/d)², ζ = 1 − bounce) with a scratch script. A spring's CSS duration is longer than it looks, because the tail is invisible: about 90% of the movement happens within the first half.

| Change                                | Duration                                                                                   | Curve                                                                      | What moves                                                                                        | Reduced motion                                               |
| ------------------------------------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| Hover in / out                        | 0 / 150                                                                                    | `--ease-out-soft`                                                          | background only                                                                                   | same (colour is fine)                                        |
| Press / release                       | 80 / 160                                                                                   | `--ease-out-soft`                                                          | scale 0.97                                                                                        | no scale; fill darkens 4%                                    |
| Focus ring                            | 0 in / 120 out                                                                             | linear                                                                     | box-shadow                                                                                        | same                                                         |
| Toggle (switch)                       | knob 440, track 120                                                                        | `--spring-snap` knob; track `--ease-out-soft`                              | knob translateX, track colour                                                                     | 120 colour fade, knob jumps                                  |
| Segmented / tab thumb                 | 240                                                                                        | `--ease-move`                                                              | translateX + width                                                                                | instant                                                      |
| Sidebar selection                     | 0                                                                                          | —                                                                          | fill jumps                                                                                        | same                                                         |
| Page change (sidebar nav)             | old page: 0; new page 120                                                                  | `--ease-out`                                                               | new content opacity 0→1 only. **No slide, no scale.** Scroll resets to top.                       | same, or 0                                                   |
| Popover / dropdown (custom)           | in 140, out 100                                                                            | in `--ease-out`; out `--ease-out-soft`                                     | in: opacity + scale .96→1 from the trigger edge (`transform-origin` = trigger); out: opacity only | opacity only                                                 |
| Native menus / context menus          | system                                                                                     | —                                                                          | —                                                                                                 | system                                                       |
| Sheet / modal                         | in 220, out 140; scrim 180 / 140                                                           | in `--ease-out`; out `--ease-out-soft`                                     | in: opacity + translateY 8px + scale .98→1; out: opacity + scale .99                              | opacity only, 120                                            |
| List insert (history row arrives)     | height 200, then opacity 150 at +60                                                        | `--ease-out`                                                               | grid-rows 0fr→1fr; row fades in; others move by FLIP                                              | instant height, 120 fade                                     |
| List delete                           | opacity 120, then collapse 180                                                             | `--ease-out-soft`, then `--ease-out`                                       | fade, then grid-rows 1fr→0fr                                                                      | instant collapse                                             |
| List reorder / filter                 | 220                                                                                        | `--ease-move` (or `--spring-snap`)                                         | WAAPI FLIP on `transform`                                                                         | instant                                                      |
| Expand / collapse ("More detail")     | 200 open, 160 close                                                                        | `--ease-out`                                                               | grid-rows 0fr↔1fr + content opacity; chevron rotate 150                                          | instant + 120 opacity                                        |
| Toast / in-window HUD                 | in 490 (`--spring-brisk`, rises 6px), hold 1800 (no action) or 4000 (with Undo), out 140   | `--spring-brisk` / `--ease-out-soft`                                       | translateY + opacity; hover pauses the timer                                                      | opacity only                                                 |
| Determinate progress (model download) | 240 per update                                                                             | `--ease-out-soft`                                                          | `transform: scaleX` on the fill (origin `inline-start`)                                           | same                                                         |
| Indeterminate progress                | shows only after 300 ms; band period 900; **stops when done or at 8 s** (then static text) | linear                                                                     | one light band                                                                                    | no band; static "Working…" text                              |
| Success check                         | ring 160 (scale .9→1, opacity) + stroke draw 240 at +60; hold 1200; out 150                | `--ease-out`                                                               | SVG `stroke-dashoffset`                                                                           | check appears, no draw                                       |
| Copy to clipboard                     | icon swap 120 (crossfade with blur 2px→0); label "Copied" 1500 → back 150                  | `--ease-out-soft`                                                          | copy icon → check in place; button width doesn't change                                           | swap without blur                                            |
| Pill enter                            | ~100 to 90%, settles 277                                                                   | `pill` spring (response 0.22, ζ 0.78; replaces the draft's back-1.3 cubic) | clip-path from the handle, rise 6pt, opacity by 80 (section 8.6b, moment 1)                       | 120 fade                                                     |
| Pill stop → working                   | bars 90; shrink 96×28→64×10 in 200 ease-out cubic; band every 620 (capped 8 s)             | existing                                                                   | as drafted                                                                                        | no shrink animation, no band                                 |
| Pill exit / paste                     | 120–130, no bounce                                                                         | `--ease-out-soft`                                                          | as drafted                                                                                        | 120 fade                                                     |
| Bar levels                            | rise τ 70, fall τ 140                                                                      | exponential                                                                | per-bar height                                                                                    | **keep** (it's live data, not decoration), but cap at 30 fps |

**Global rules**

- Animate only `transform`, `opacity`, `background-color` and `box-shadow` (shadows sparingly). Never `width`, `height`, `top` or `left`. Grid-rows tricks are the one exception, used on small subtrees only.
- **Frequency rule:**
  - Hotkey start and stop, sidebar navigation and row selection are near-instant.
  - Toasts, sheets and onboarding get the full curves.
  - The "first dictation done" moment in onboarding may delight (one success check, one soft sound).
- Every animation is interruptible (transitions, not keyframes), starts from its source, and **ends**. Nothing loops without an end condition.
- Reduced motion comes from `prefers-reduced-motion` (WebKit honours it) plus `data-reduce-motion` from Rust. Every movement becomes a 120 ms fade.

**Implementation sketch (INFERRED)**

- `tokens.css` holds the curves and durations as custom properties.
- A `.motion-*` set of utility classes is used through Tailwind's arbitrary values.
- `flip.ts` uses `getBoundingClientRect` before and after, then `el.animate([{transform: 'translate(dx,dy)'}, {transform: 'none'}], {duration: 220, easing: 'cubic-bezier(.2,.8,.2,1)'})`.
- Exit animations use a `useExit` hook that waits for `transitionend` (with a timeout fallback) before unmounting.
- No new dependency.

### 8.6a What separates premium motion from cheap motion

1. **Physics, not fades.** Movement uses springs, which settle naturally. Fades only carry opacity.
   - WWDC18 "Designing Fluid Interfaces" describes springs by **damping** ("from 100% damping … no overshoot") and **response** ("how quickly the value will try and get to the target"). It avoids "duration" because "the spring is always moving, and it's ready to move somewhere else" (OBSERVED).
   - WWDC23 "Animate with springs" turns this into duration + bounce, and says to **default to bounce 0** (OBSERVED).
   - Raycast's site splits the two: opacity `.1s`, transform `.5s` spring (OBSERVED).
2. **Retargeting.** A new input redirects the motion from where it is, with its current velocity. It never jumps to the start and never queues.
   - "We built a fully redirectable interface" (OBSERVED, WWDC18).
   - Springs keep their velocity when interrupted (OBSERVED, WWDC23).
   - In CSS, transitions retarget from the current value but drop velocity. The pill's own JS integrator keeps velocity, so it gets the true version (INFERRED).
3. **Bounce only where momentum earned it, and never on large surfaces.**
   - Apple's Music app: tap-to-open uses 100% damping; the swipe-dismiss, which has momentum, gets 80% (OBSERVED, WWDC18).
   - Rule for Kalima:
     - Sheets, cards, pages and expanded rows: dampingFraction 1.0.
     - Small objects (the pill, a check, a switch knob): 0.7–0.86.
     - Nothing below 0.7.
4. **Matched enter and exit.** "If something disappears one way, we expect it to emerge from where it came" (OBSERVED, WWDC18).
   - Exits are shorter (about 60–70% of the enter) and never bounce.
   - Exits go back toward the source: the pill returns into its handle, and a popover back into its trigger.
5. **Start at once, from the source.**
   - "Everything needs to respond instantly" (OBSERVED, WWDC18).
   - Superhuman aims for under 50 ms (OBSERVED).
   - Popovers grow from their trigger (OBSERVED, Emil Kowalski; Rauno).
   - Nothing starts from `scale(0)`.
6. **Only `transform` and `opacity` move. No layout properties.**
   - On macOS, WebKit hands accelerated `transform` and `opacity` transitions and animations to the compositor. That keeps them smooth even while JS is busy (INFERRED: long-standing WebKit behaviour, not re-verified for macOS 27).
   - **`requestAnimationFrame` in WKWebView is capped at 60 fps.** The 120 Hz unlock is a Safari feature flag ("Prefer Page Rendering Updates near 60fps") that WKWebView apps can't set. A request to expose it is open (OBSERVED, WebKit bugs 294338 and 272226).
   - Raycast lifts the cap with a private WebKit flag (OBSERVED, from the technical deep dive via our research pass). That's private API, so we don't rely on it.
   - **So: anything that must look 120 Hz-smooth on the M1 Pro's ProMotion screen is a CSS transition or WAAPI animation on `transform` or `opacity`.** JS-driven motion (the bar levels, the pill shape) accepts 60 fps. It's small, and it's live data.
   - Use `will-change: transform` only _during_ an animation (set it on start, clear it on end). Permanent `will-change` holds GPU layers forever (INFERRED, standard WebKit advice).
   - Pill shape changes use `clip-path: inset(… round 999px)` instead of width and height, so the capsule ends stay round with no layout. Clip-path may not run on the compositor. It's fine for a 96×28 element alone in its own window (INFERRED; measure).
7. **One idea per moment, and a budget.** Things: "Everything you do in Things is nicely animated for pop", on its "own, custom built animation toolkit" (OBSERVED). Linear: hover in 0 ms, fade out 150 ms, popovers 100 ms (OBSERVED). Arc's springs are reported at response 0.3 / damping 0.7 (3P only).
   - Premium apps spend motion on a few moments and keep the rest near-instant.
   - Kalima's budget goes to the four signature moments below. The other three listed moments are deliberately quiet.
8. **Nothing ambient, nothing forever.** No idle breathing, no shimmer, no looping glow. Every animation has an end state. The only open-ended motion is the bars, and they follow the voice: silence leaves them still.

**Spring table** (Apple's response/dampingFraction with mass 1, stiffness = (2π/response)², damping = 4π·ζ/response; curves generated by script):

| Name                                   | response / dampingFraction | stiffness / damping | 90% reached | Settles (CSS duration) | CSS `linear()`                                                                                                                   |
| -------------------------------------- | -------------------------- | ------------------- | ----------- | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `pill`                                 | 0.22 / 0.78                | 816 / 44.6          | 102 ms      | 277 ms (peak 1.020)    | `linear(0, .07, .223, .401, .569, .711, .821, .902, .956, .99, 1.009, 1.018, 1.02, 1.019, 1.016, 1.012, 1.009, 1.006, 1.004, 1)` |
| `pop` (small marks: check, knob)       | 0.25 / 0.70                | 632 / 35.2          | 105 ms      | 364 ms (peak 1.046)    | `linear(0, .092, .289, .507, .7, .848, .948, 1.008, 1.037, 1.046, 1.043, 1.034, 1.024, 1.015, 1.008, 1.003, 1, .998, .998, 1)`   |
| `glide` (medium, no bounce)            | 0.30 / 0.86                | 439 / 36.0          | 155 ms      | 382 ms (peak 1.005)    | `linear(0, .07, .219, .389, .547, .68, .784, .861, .916, .953, .977, .991, .999, 1.003, 1.005, 1.005, 1.004, 1.004, 1.003, 1)`   |
| `surface` (large: rows, sheets, cards) | 0.32 / 1.0                 | 386 / 39.3          | 199 ms      | 430 ms (no overshoot)  | `linear(0, .074, .223, .385, .53, .651, .745, .817, .87, .908, .936, .956, .969, .979, .986, .99, .993, .996, .997, 1)`          |
| `step` (onboarding content)            | 0.38 / 0.90                | 273 / 29.8          | 206 ms      | 350 ms                 | `linear(0, .039, .129, .243, .363, .477, .58, .669, .744, .806, .855, .894, .924, .947, .963, .976, .985, .991, .995, 1)`        |

### 8.6b The signature moments

The first four are where Kalima **spends** its motion budget. The last three are **quiet by design**. Every timing is INFERRED for Kalima, built on the sources above. In the timelines, t is measured from the trigger.

**1. The bar appears and listens (signature, used every dictation)**

- **Trigger:** the hotkey goes down _and_ the mic is live. Truth before beauty (00-design-study).
- **t = 0:** the panel is already ordered front at alpha 0 (prewarmed), so it is visible on the next frame.
  - The capsule grows out of the 40×6 handle (or out of nothing at the dock position) to 96×28. It uses `clip-path` on the `pill` spring (response 0.22, ζ 0.78), so it reaches 90% by about 100 ms with a 2% overshoot.
  - At the same time it rises 6 pt (`translateY`) on the same spring.
  - Opacity 0 → 1 runs linear over 80 ms.
  - The e3 shadow fades in with the opacity.
- **t = 40 ms:** the bars wake **from the centre outward**, pair by pair, 12 ms apart (5 pairs = 48 ms). Each goes from a 3 px dot to its live level through the rise τ 70 ms smoothing.
  - Centre-out has no reading direction, so it is right in both LTR and RTL. It also avoids copying Wispr's left-side ripple.
- **t = 60 ms:** the start sound plays. The sound is timed to the visual landing, not to the key-down.
- **Listening:** the bars follow the voice (rise τ 70, fall τ 140). In silence they settle to dots and **stop**: no idle motion.
- **Interrupt:** if the key is released before the enter finishes, the shape retargets from where it is straight to the working state (64×10). The JS integrator keeps its velocity, so there is never a snap back to the full size first.
- **Exit (cancel):** the reverse path into the handle, 120 ms, no bounce, and a softer cancel sound.
- **Reduced motion:**
  - The capsule appears at full size with a 120 ms opacity fade.
  - The bars still follow the voice (live data), but jump straight from dots to levels without the centre-out stagger.

**2. Text lands after the paste (signature, used every dictation)**

- The text lands in _another_ app; we can't animate it there. The craft is in making the bar's exit _be_ the landing (Spokenly: "gone in 1 frame, pasted at the same instant"; Wispr: the paste is the success state; both OBSERVED, frame notes).
- **t = 0** (the transcript is ready):
  - The working light band stops wherever it is and fades out over 60 ms. It doesn't finish its sweep.
  - The app and style chips fade out over 90 ms.
- **t = 0 + one frame:** the paste is sent.
- **t = 16 ms:** the capsule collapses into the handle: `clip-path` back to 40×6 over 130 ms, `--ease-out-soft`, **no bounce** (exits never bounce). It finishes with a 60 ms opacity drop, then the panel orders out.
- **If the History window is open:** the new row arrives at the top as a list insert, using the `surface` spring:
  - The height opens 0fr → 1fr.
  - The row's opacity fades 0 → 1 over 150 ms, starting at +60 ms.
  - The rows below move by FLIP on `glide`.
  - It happens once per dictation, and never while the pointer is over the list (design law: "lists that move under the pointer"). If the pointer is there, the insert waits until it leaves.
- **Interrupt:** a new hotkey press during the collapse retargets the capsule back to listening from its current size.
- **Reduced motion:** the band and chips vanish, and the pill fades out over 100 ms. A History insert appears with a 120 ms fade and no height animation.

**3. The model download finishes (signature, rare)**

- **t = 0:** the progress fill eases to 100% (`transform: scaleX`, 240 ms, `--ease-out-soft`).
- **t = 240:** the fill holds full for 120 ms. That beat is what makes the finish feel finished.
- **t = 360:**
  - The progress track flattens away (`scaleY` 1 → 0, 160 ms, `--ease-out-soft`).
  - The label crossfades "Downloading 84%" → "Ready" over 160 ms with the `blur(2px)` → 0 trick (Emil Kowalski, OBSERVED).
- **t = 420:** a check draws in the row's leading slot.
  - Its scale goes 0.6 → 1 on `pop` (response 0.25, ζ 0.70).
  - Its stroke draws over 220 ms with `--ease-out`, starting at +40 ms.
- **t = 700:** the model's card takes its "ready" state. That's the button change from "Downloading…" to "Use this model", a simple crossfade. Nothing else moves.
- **No confetti and no sound** in the window. If the window is hidden, a native notification goes out instead.
- **Interrupt:** if the user cancels during the finish, everything reverses from where it is. The check is dropped, not played backward.
- **Reduced motion:** the fill jumps to full, the label swaps, and the check appears without the draw. 120 ms fades only.

**4. An onboarding step changes (signature, once per user)**

- **Shared element:** the hero bar (and the progress dashes) **don't re-enter**. They stay put and morph, which carries continuity across steps (WWDC18's "emerge from where it came").
  - The active dash slides and resizes to the next step with FLIP on `surface` (no bounce).
- **Outgoing content** (title, body, controls): opacity 1 → 0 over 120 ms plus `translateX(-8px)`, `--ease-out-soft`, all together with no stagger.
- **Incoming content**, starting at t = 80 ms:
  - The title, then the body, then the primary button, **40 ms apart**.
  - Each element: opacity 0 → 1 over 160 ms, plus `translateX(16px → 0)` on `step` (response 0.38, ζ 0.90).
- **Back** runs the exact mirror: outgoing +8, incoming −16 (symmetric path, OBSERVED, WWDC18).
- **RTL:** every x value flips sign (OBSERVED, HIG: ordered navigation follows reading direction). The bar inside the hero doesn't flip.
- **Interrupt:** a fast Next-Next jumps the target. The in-flight outgoing content is removed at once and the newest step animates in. Steps never queue.
- **Reduced motion:** a 150 ms crossfade of the content. The dashes jump.

**5. A page change in the main window (quiet)**

- Native apps cut, and the sidebar is used dozens of times a day (Emil Kowalski's frequency rule, OBSERVED).
- **t = 0:** the selection fill jumps to the new row. The old page unmounts in the same frame.
- **t = 0 to 120:** the new content area fades 0 → 1 as one unit (`--ease-out`). No slide, no per-card stagger.
- The scroll position resets to the top, or restores if the user returns to a page within the session.
- **Interrupt:** clicking another row mid-fade restarts the fade from the current opacity, never from 0.
- **Reduced motion:** the same 120 ms fade, which carries no movement. It may drop to 0 ms.

**6. A history row opens (quiet but tactile)**

- **t = 0:** the click registers as a 1-frame selection flash. The row's surface rises to layer 6b: background and e1.5 shadow fade in over 160 ms, `--ease-out-soft`.
- **t = 0:** the body opens (`grid-template-rows: 0fr → 1fr`) on `surface` (response 0.32, ζ 1.0: a large surface, so no bounce). The rows below shift with it.
- **t = 60:** the full transcript fades in over 120 ms.
- **t = 90:** the action buttons (Copy, Retry, Undo polish) fade in **30 ms apart**.
- **t = 0 to 160:** the sibling rows' text dims to 60%.
- **Collapse** (Esc, or a click on the header):
  - The content fades out over 80 ms.
  - The height closes in 180 ms, `--ease-out`.
  - The shadow fades out over 120 ms.
  - Siblings return to full over 120 ms.
- **Interrupt:** a click during the open retargets to closed from the current height (a CSS transition does this).
- **Reduced motion:** instant height, with a 120 ms fade on the content and shadow.

**7. Copy confirmed (quiet, frequent)**

- **t = 0:** press, 80 ms to scale 0.97.
- **t = 0** (the clipboard write succeeds, usually within a frame):
  - The copy glyph goes to scale 0.6 and opacity 0 over 80 ms.
  - The check glyph comes in on `pop` (response 0.25, ζ 0.70: a small mark, so a little life is allowed), scale 0.6 → 1, with its stroke drawing over 160 ms.
  - The tooltip text, if shown, changes to "Copied".
- **t = 160:** the press releases (160 ms back to scale 1).
- **t = 1500:** the check crossfades back to the copy glyph over 150 ms, opacity only (exits are plain).
- No sound and no toast. The button's width never changes.
- **Interrupt:** copying again during the hold resets the 1.5 s timer. The check doesn't replay.
- **Reduced motion:** the glyph swap is instant. The revert is a 120 ms fade.

### 8.7 Page transitions

- Sidebar navigation **cuts**. The old page unmounts at once; the new page's content fades in over 120 ms. Nothing slides, so the window feels like a native app, not a website (yetone; Raycast; native macOS).
- Onboarding steps are a sequence, so forward motion is allowed. Outgoing: opacity 1→0 in 120 ms. Incoming: opacity 0→1 plus translateX 12 px → 0 in 220 ms `--ease-out`, starting at +60 ms.
  - **In RTL the translate flips** (incoming from −12 px), per the HIG rule that navigation in a fixed order follows reading direction.
  - Reduced motion: crossfade only.
- Settings sub-pages (if any) push the same way as onboarding and pop in reverse. Esc pops.

### 8.8 Copy and success feedback

- **After dictation:** the pasted text is the success state (00-design-study). No toast.
  - If paste failed and we fell back to the clipboard, the pill shows a one-line notice in its own footprint: "Copied, press ⌘V", 2 s, plus Retry in History.
- **In-window copy** (History row, transcript):
  - The icon button morphs copy → check in place (120 ms).
  - The tooltip text changes to "Copied".
  - Nothing else moves. Revert after 1.5 s.
  - No sound (frequent action).
- **Saved settings:** autosave with no toast. A field that saves shows nothing unless it fails; then an inline message appears under it with a recovery action (Raycast style).
- **Destructive with Undo** (delete history item): an in-window toast at e2 with "Undo ⌘Z" for 4 s. Hovering pauses it.
- **Window closed when something finishes** (model download done): a native notification, not a custom HUD.
- **Sounds:** start (only when the mic is live), stop (only if start played), softer cancel. 80–150 ms, played from Rust through NSSound and bundled files, one toggle. **No haptics** (trackpad-contact only).

### 8.9 Native (Rust) vs web (CSS)

| Native in Rust                                                                                                                              | Web (React + CSS)                                                |
| ------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| Window chrome: Overlay title bar, traffic lights, corners, window shadow, background colour per theme                                       | Everything inside the window: surfaces, elevation, radii, motion |
| The pill panel: show and hide (alpha-0 prewarm, order out when idle), position memory, follows Spaces, ignores the mouse except on the pill | The pill's drawing: shape, bars, band, chips                     |
| Window resize animation (`NSAnimationContext`, 0.18 s ease-out)                                                                             | —                                                                |
| App menu bar (PredefinedMenuItem Edit/Window), context menus (`Menu.popup`)                                                                 | Building the item list in JS and calling popup                   |
| Accent colour, Reduce Transparency / Motion, Increase Contrast, appearance changes → `<html>` data attributes and CSS vars                  | Reacting to those attributes                                     |
| Sounds (NSSound)                                                                                                                            | —                                                                |
| Notifications, Dock and menu-bar extra                                                                                                      | —                                                                |
| (Later, measured) vibrancy or glass via `windowEffects`                                                                                     | —                                                                |

### 8.10 Avoid

- Glass or `backdrop-filter` in the main window or the pill. A transparent main window. Any `decorations: false` window that needs corners.
- Fake traffic lights in the shipping app. A floating inset sidebar (Tahoe-only, already reverted).
- `cursor: pointer` and hover tints on rows. Page slides between sidebar pages. The View Transitions API.
- Pure `#000` in dark mode. Hairline plus ring stacking. Coloured status dots (design law).
- Scale from 0. Ease-in on anything entering. Animations over 300 ms in the main window, except springs' invisible tails.
- Loops without an end. Shimmer skeletons. rAF loops when the pill is hidden.
- Per-letter effects, tracking or partial-glyph opacity on Arabic. Mirroring the logo, checkmarks or voice bars.
- Haptics for the hotkey. Sounds on frequent in-window actions.
- Adding window-vibrancy as a direct dependency on Tauri 2.11 (link clash).

---

## 9. Not verified / next checks

- Window corner radius on this Mac's macOS 27.2 (26, 20, 16 and 10 pt are all claimed). Screenshot a native titlebar-only window and measure it.
- The GPU cost of a transparent pill on the M1 Pro. Run `powermetrics --samplers gpu_power` with the pill visible and idle, and compare.
- `linear()`, `@starting-style` and `allow-discrete` support in the macOS 27 WKWebView. Check with `CSS.supports` in the dev build.
- Whether CSS `AccentColor` follows the system accent in this WebKit (WebKit bug 254578).
- Alexandria's Arabic vs Latin optical size at 26 px and 600 weight.
- Whether Tauri 2.13 built against the 27.2 SDK gets the macOS 27 chrome (`vtool -show-build`).
- No reference app (Things, Linear desktop, Arc and so on) was run or measured. Their in-app timings are mostly unpublished.

---

## 10. Where this departs from the design law

- **"Fancy charm … glow or frost where it suits."** We drop frost entirely for v1, because the platform reverted it, it costs GPU power in Tauri, and it can't blur the desktop from CSS. Depth comes from the e1–e3 shadows, top highlights and button lips instead.
- **"Spring indicator" (portfolio nav pill benchmark).** The sidebar selection is instant, because it is used dozens of times a day and native sidebars don't animate. The spring lives in the switch knob, the toast and the pill.
- **"Respect reduced motion."** The voice bars keep moving under Reduce Motion, because they are live data, not decoration. Other motion becomes fades.

---

## 11. Sources

**Apple**

- https://developer.apple.com/design/human-interface-guidelines/materials
- https://developer.apple.com/design/human-interface-guidelines/sidebars
- https://developer.apple.com/design/human-interface-guidelines/right-to-left
- https://developer.apple.com/design/human-interface-guidelines/dark-mode
- https://developer.apple.com/design/human-interface-guidelines/motion
- https://developer.apple.com/videos/play/wwdc2025/310/ (Build an AppKit app with the new design)
- https://developer.apple.com/videos/play/wwdc2023/10158/ (Animate with springs)
- https://developer.apple.com/videos/play/wwdc2018/803/ (Designing Fluid Interfaces)
- https://bugs.webkit.org/show_bug.cgi?id=294338 and https://bugs.webkit.org/show_bug.cgi?id=272226 (WKWebView rAF capped at 60 fps), https://developer.apple.com/forums/thread/773222
- https://developer.apple.com/videos/play/wwdc2022/10034/ (Design for Arabic)
- https://developer.apple.com/documentation/swiftui/animation/snappy(duration:extrabounce:) (plus the smooth, bouncy, spring and interactiveSpring pages)
- https://developer.apple.com/documentation/quartzcore/caspringanimation/stiffness and /damping
- https://developer.apple.com/library/content/documentation/Cocoa/Conceptual/CoreAnimation_guide/AnimatableProperties/AnimatableProperties.html
- https://developer.apple.com/documentation/appkit/nsglasseffectview
- https://developer.apple.com/documentation/appkit/nsglasseffectcontainerview
- https://developer.apple.com/documentation/appkit/nshapticfeedbackmanager

**macOS 26 and 27 coverage**

- https://www.macrumors.com/2026/06/09/macos-golden-gate-liquid-glass/
- https://forums.macrumors.com/threads/all-the-liquid-glass-changes-in-macos-golden-gate.2483664/
- https://forums.macrumors.com/threads/want-the-bigger-window-corner-radius-back-come-inside.2484898/
- https://www.cultofmac.com/news/liquid-glass-changes-ios-27-macos-27
- https://9to5mac.com/2026/06/08/apple-announces-macos-golden-gate-27/
- https://www.macworld.com/article/3296283/macos-tahoes-enormous-window-corner-radii-make-so-much-sense-now.html
- https://mjtsai.com/blog/2025/10/16/tahoe-window-corners
- https://www.tomsguide.com/computing/macos/you-can-reduce-liquid-glass-transparency-on-macos-tahoe-heres-how
- https://eclecticlight.co/2025/11/05/appearance-revisited-get-tahoe-26-1-looking-in-better-shape/
- https://sixcolors.com/post/2025/11/soaping-up-liquid-glass-less-transparency-more-contrast/
- https://tidbits.com/2025/10/09/how-to-turn-liquid-glass-into-a-solid-interface/
- https://www.theregister.com/2025/10/02/macos_26_electron_slowdown/

**Tauri and WebKit**

- https://crates.io/crates/window-vibrancy, https://github.com/tauri-apps/window-vibrancy (CHANGELOG; issues 112, 208, 229, 230), Context7 /tauri-apps/window-vibrancy
- https://github.com/tauri-apps/tauri/pull/14454 (Liquid Glass), https://github.com/tauri-apps/tauri/pull/16166
- https://github.com/tauri-apps/tauri/issues/15471 (transparent GPU cost), /15512 (backdrop-filter), /15707 (title bar colour), /4243, /8255, /9287, /14165, /14394, /14253, /16434, /15451, /13044, /4316, /15478
- https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/src/window/scripts/drag.js
- https://tauri.app/learn/window-customization/, https://tauri.app/learn/window-menu/, https://tauri.app/reference/javascript/api/namespacemenu/
- https://github.com/hkandala/tauri-plugin-liquid-glass, https://github.com/edsonayllon/liquid-glass, https://crates.io/crates/macos-liquid-glass
- https://github.com/ferreira-tb/tauri-plugin-prevent-default
- https://docs.rs/objc2-app-kit
- https://bugs.webkit.org/show_bug.cgi?id=175497 (prefers-reduced-transparency), https://bugs.webkit.org/show_bug.cgi?id=254578 (AccentColor)
- https://caniuse.com/mdn-css_types_color_system-color_accentcolor_accentcolortext
- https://github.com/mdn/browser-compat-data

**Native feel in web apps**

- https://www.raycast.com/blog/a-technical-deep-dive-into-the-new-raycast.md
- https://dev.to/vadimdemedes/making-electron-apps-feel-native-on-mac-52e8
- https://raw.githubusercontent.com/yetone/native-feel-skill/master/references/06-native-conventions.md
- https://raw.githubusercontent.com/yetone/native-feel-skill/master/references/03-webview-survival.md
- https://kilianvalkhof.com/talks/qconsf-2019-electron.pdf

**App craft**

- https://linear.app (site CSS), https://linear.app/now/how-we-redesigned-the-linear-ui, https://linear.app/now/behind-the-latest-design-refresh, https://linear.app/changelog/2026-03-12-ui-refresh
- https://www.raycast.com (site CSS), https://developers.raycast.com/api-reference/feedback/hud, https://developers.raycast.com/api-reference/feedback/toast
- https://culturedcode.com/things/features/, https://www.macstories.net/reviews/things-3-beauty-and-delight-in-a-task-manager/
- https://blog.superhuman.com/superhuman-is-built-for-speed/, https://a16z.com/game-design-not-gamification-for-great-products
- https://wisprflow.ai/research/designing-a-natural-and-useful-voice-interface, https://docs.wisprflow.ai/articles/6409258247-starting-your-first-dictation
- https://spokenly.app/docs/macos/recording-styles
- https://cleanshot.com/changelog
- https://www.macstories.net/reviews/ivory-for-mastodon-review-tapbots-reborn/
- https://blog.bear.app/2023/08/learn-about-our-new-custom-font-bear-sans/
- https://newsletter.pragmaticengineer.com/p/design-first-software-engineering
- https://blakecrosley.com/guides/design/things (3P)

**Motion and dark mode**

- https://emilkowal.ski/ui/7-practical-animation-tips, https://emilkowal.ski/ui/great-animations, https://raw.githubusercontent.com/emilkowalski/skills/main/skills/review-animations/STANDARDS.md
- https://github.com/emilkowalski/sonner
- https://raw.githubusercontent.com/raunofreiberg/interfaces/main/README.md, https://rauno.me/craft/interaction-design
- https://motion.dev/docs/react-reduce-bundle-size, https://motion.dev/docs/react-lazy-motion, https://motion.dev/docs/react-accessibility, https://motion.dev/docs/react-transitions
- https://codelabs.developers.google.com/codelabs/design-material-darktheme/
- https://github.com/material-components/material-components-android (ElevationOverlayProvider)
- https://sarunw.com/posts/dark-color-cheat-sheet/
- https://medium.com/lookup-design/designing-a-dark-theme-for-oled-iphones-e13cdfea7ffe (search snippet only)

**Arabic**

- https://m2.material.io/design/typography/language-support.html
- https://www.w3.org/TR/2021/WD-alreq-20211026/
