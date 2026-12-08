# Kalima icons: app icon, menu bar, in-app set, app icons, state icons

Researched 8 Dec 2026 on macOS 27.2 with Xcode 27.2 (build 27B52). I used web search and fetch, Apple's docs, the Tauri and tray-icon source, Context7, and local renders made with Apple's own tools (`ictool`, AppKit). I installed and downloaded nothing. I edited no project file except this one.

**Labels**

- **OBSERVED**: I read it in a named source (URL or file path given) or measured or rendered it myself on this Mac.
- **INFERRED**: my own reading or recollection. Check it before relying on it.

---

## Summary (one screen)

1. **App icon.** Ship an Icon Composer `.icon` file. Tauri can bundle it: `bundle.icon` accepts a `.icon`, and the bundler compiles it with `actool` into `Assets.car`. **But Kalima's CLI (2.11.4) fails on Xcode 27.** It needs `@tauri-apps/cli` 2.12.6 or later (bundler 2.10.6). OBSERVED.
2. **The ة mark as Liquid Glass works.** I built a test `.icon` (near-black background, a bars group and a nuqtas group, both glass) and rendered all six looks with Apple's `ictool`. It reads cleanly in Default, Dark, Clear and Tinted. At 16 px it needs the mark to fill about **60 % of the canvas width**, not 52 %. OBSERVED.
3. **Old-style icons get "squircle jail".** Tahoe masks every icon to the rounded square. Odd shapes are shrunk onto a grey tile. macOS 27 did not undo this. OBSERVED.
4. **Menu bar.** Handy's tray library (tray-icon 0.24.1) forces every tray image to **18 pt tall**. Draw the mark on an 18 × 18 pt canvas: a 36 × 36 px template PNG, black on clear. Handy's light and dark PNG pairs are wasted on macOS, because template mode ignores colour. OBSERVED.
5. **Menu bar states.** Use shape changes, never colour dots: idle = the mark; recording = bars stand tall, no nuqtas; working = the pill outline; downloading = bars fill in four steps; needs attention = "!" replaces the last bar. Nothing animates. I prototyped all five at 16 pt.
6. **SF Symbols in the webview: don't.** Apple licenses them "solely for the purpose of developing Applications for Apple-branded products". The Design Resources licence says "You may not embed the Apple Design Resources in any software programs". Exported SVGs inside a webview that will also ship on Windows fall outside both. OBSERVED (exact text in §3.2).
7. **In-app set.** Draw a small custom Kalima set: 16 px grid, **1.25 px round stroke**, outline at rest, a filled form when selected. Seed the shapes from Phosphor (MIT; it has outline and fill pairs), then redraw them to match the mark's round terminals. Drop `lucide-react` once the set lands.
8. **Weight match, measured.** At 13 pt Regular, an SF Symbol stroke is **1.03 pt** and the SF Pro stem is **1.18 pt**. The draft's 1.5 px is closer to Semibold (1.32 / 1.65). 1.25 px sits on the text weight. OBSERVED (rendered on this Mac).
9. **Row actions.** In a collapsed row, show one icon-only Copy button with a tooltip. It appears on hover **and on keyboard focus**, and stays visible on the open row. In an open row, the main actions are icon + label. Delete stays a red text link.
10. **Real app icons, not coloured plates.** Get them from `NSWorkspace` through the `objc2-app-kit` 0.3 that Handy already depends on. Cache them as 64 px PNGs keyed by bundle ID and version, and serve them to the webview. A cold lookup took 93 ms, a warm one 5 ms. OBSERVED.
11. **Menus get no icons.** macOS 27 removed most of Tahoe's menu-item icons. The HIG now says "Use menu item icons sparingly and with purpose." OBSERVED.

---

## 1. The macOS app icon in 2026

### 1.1 The format since macOS 26 Tahoe (OBSERVED)

Source: Apple, _Creating your app icon using Icon Composer_ (https://developer.apple.com/documentation/xcode/creating-your-app-icon-using-icon-composer.md). The page already mentions macOS 27.

- **One file for everything.** "a single multilayer file … to represent your Liquid Glass app icon everywhere your app icon appears across iOS, iPadOS, macOS, watchOS, and the App Store."
- **Canvas.** "1024 x 1024 pixels for iPhone, iPad, and Mac".
- **Layers and groups.** Layers are SVG (preferred) or PNG. Up to **four groups**: "organize the layers … into a maximum of four groups". "The groups become the layers in the app icon image the platform renders to give the icon its depth."
- **Leave effects to the system.** "Remove blurs and shadows, and specular, opacity, and translucency settings. Remove background colors and gradients." Also: "Don't export the canvas mask because the system applies that automatically".
- **Group glass settings.** Mode is Individual or Combined. Specular is Off, Automatic, Inside or Outside. Then Blur, Refraction, Translucency and Shadow. Fill is Automatic, None, Solid or Gradient. Opacity can be varied per appearance.
- **macOS 27 changes in the tool.** "To compare the app icon rendering on a previous with the current design generation … click 26 and then 27." And: "In … macOS … versions earlier than 27, specular highlights appear on when you choose Inside or Outside, and Refraction settings have no visible effect." So **refraction is new in 27**.
- **Appearances.** The canvas previews Default, Dark and Mono. Mono has options for Light or Dark and Tinted on or off. The HIG lists the macOS set as "Default, dark, clear light, clear dark, tinted light, tinted dark" (https://developer.apple.com/tutorials/data/design/human-interface-guidelines/app-icons.json).
- **Older systems.** Xcode "automatically generates app icon images at build time for those releases". But: "If you add an Icon Composer file … it replaces any existing icon asset catalog".

HIG rules that matter for a glyph-style mark (OBSERVED, HIG app-icons page above):

- "provide square layers so the system can apply rounded corners … Providing layers with pre-defined masking negatively impacts specular highlight effects and makes edges look jagged."
- "Keep primary content centered to avoid truncation".
- "avoid extremely thin line weights and sharp corners, because they tend to lose detail and crispness in smaller icon sizes".
- "Let the system handle blurring and other visual effects."
- "keep your icon's core visual features the same in the default, dark, clear, and tinted appearances."
- If you ship a flat bitmap instead, "the system attempts to segment your icon, isolating the foreground elements from the background to create an icon with two layers."

WWDC25 "Say hello to the new look of app icons" (https://developer.apple.com/videos/play/wwdc2025/220), OBSERVED:

- "At its very simplest, icons have a background and one foreground layer".
- "it helps to use bolder line weights as it will preserve details at a smaller scale."
- "using rounder corners makes it easier for the light to seamlessly travel on the edges of an element."

### 1.2 What happens to old icons (OBSERVED)

- From WWDC25 220: "the canvas shape now acts as a mask to designs." Icons already shaped like the rounded rectangle "automatically get masked or extended to fit into the template". Icons with a unique shape: "the system removes any drop shadows and then auto-scales the artwork into our rounded rectangle canvas."
- In practice, off-shape icons sit shrunk on a grey tile. The press calls it "squircle jail" (https://9to5mac.com/2025/08/08/macos-tahoe-fix-gray-box-icons/, https://heise.de/-11075561).
- **macOS 27 kept the forced shape.** TidBITS: Apple "did not back down on forcing all icons into the same squircle shape" (https://tidbits.com/2026/06/22/macos-27-golden-gate-sharpens-tahoes-blurry-icons/). Rogue Amoeba is still asking Apple to restore distinct shapes (https://weblog.rogueamoeba.com/2026/06/26/free-the-icons/).
- On this Mac, Handy's plain `.icns` (a pink square with a hand) is masked into the squircle without a grey tile, because it is already square. OBSERVED (rendered via `NSWorkspace`).

### 1.3 macOS 27 changes (OBSERVED)

- Apple redrew its own icons by "integrating additional layers of liquid glass directly into the icon artwork itself", which "makes icons appear sharper and more defined" (https://www.macstories.net/linked/wwdc-2026-macos-27-icon-refinements/, TidBITS above).
- The developer-facing changes are refraction (above) and a "design generation" switch, 26 or 27, in Icon Composer and `ictool`.

### 1.4 How a Tauri 2 app ships it (OBSERVED)

- **Support landed.** tauri-apps/tauri PR #14671 "feat(bundler): support Liquid Glass icons" merged 26 Mar 2026. In its words: "the `icon` config now supports loading an Assets.car directly or a `.icon` (Icon Composer asset) that gets compiled into an Assets.car file" (https://github.com/tauri-apps/tauri/pull/14671).
- **What the bundler does** (read from the PR diff):
  - It runs `actool <Icon.icon> --compile … --app-icon Icon --include-all-app-icons --target-device mac --minimum-deployment-target 26.0 --platform macosx`.
  - It requires actool 26 or later.
  - It copies `Assets.car` into Resources and sets `CFBundleIconName`.
  - It still writes the `.icns` from your PNGs as `CFBundleIconFile`, the fallback for older macOS. "only set CFBundleIconName for the Assets.car, CFBundleIconFile is the fallback icns file".
  - It filters `.icon` paths out of the other icon outputs.
- **Xcode 27 broke it, and the fix is recent.**
  - With Xcode 27, `tauri build` failed with "Failed to create app Assets.car: failed to run actool". The causes were "Bad file descriptor", an `NSPlaceholderArray` crash, and a broken `ibtoold` daemon (issues #16538, #15315, #16386).
  - A reporter wrote that a failed run "leaves an orphaned `ibtoold --sending-client-environment` behind. Later actool calls reuse that orphan and keep failing".
  - Fixed in tauri-bundler 2.10.6 by "running `actool` with a null stdin" (PR #16564). Upgrade notes: https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/CHANGELOG.md.
  - Shipped in `@tauri-apps/cli` **2.12.6** (18 Nov 2026). The latest is 2.13.0 (28 Nov 2026).
- **Kalima today.**
  - `bun.lock` pins `@tauri-apps/cli@2.11.4`, and `tauri` is 2.11.5.
  - `bundle.icon` lists only PNG, `.icns` and `.ico`.
  - `macOS.minimumSystemVersion` is `10.15`.
  - So Kalima has no Liquid Glass icon yet, and it would hit the actool bug on this Mac's Xcode 27.2.
- **A useful tool on this Mac.** `Icon Composer.app/Contents/Executables/ictool` renders any `.icon` to PNG by platform, rendition, size and design generation (`--design-generation 26|27`). Use it in CI to make the fallback PNGs and `.icns`, and to check small sizes. OBSERVED (ran it).
- Raycast 2.15.1 on this Mac ships an `Assets.car` plus `production-appicon.icns`. But its catalog holds plain "Icon Image" assets, not the "IconImageStack" and "IconGroup" assets that Apple's Notes and Notion ship. So Raycast is not on Icon Composer layers yet. OBSERVED (`assetutil --info`).

### 1.5 Peer icons, and which read best small (OBSERVED)

I rendered each at 88, 32 and 16 px on #F5F6F8 and #0B0C10. Sources: the App Store artwork API (`itunes.apple.com/lookup`), each site's apple-touch-icon, and the VoiceInk repo.

| App            | What it is                                                             | At 16–32 px                                          |
| -------------- | ---------------------------------------------------------------------- | ---------------------------------------------------- |
| Wispr Flow     | Five white rounded bars (a W and a waveform) on flat #1A1A1A           | Very good. Thick bars with big gaps survive.         |
| Spokenly       | One continuous white wave stroke on black, with a glassy bevelled edge | Good. A single bold stroke.                          |
| Superwhisper   | A grey 3D rounded triangle (torus-like) on black                       | Poor. Grey on black turns to mud.                    |
| MacWhisper     | A blue skeuomorphic studio microphone                                  | Poor. Detail blurs, and it looks like every mic app. |
| VoiceInk       | A light-blue mic on black                                              | Fair. Readable but generic.                          |
| Things 3       | A white checkbox with a tick on a blue rounded square                  | Excellent. One bold shape, strong colour.            |
| Linear         | A white sphere cut by diagonal stripes on dark                         | Very good.                                           |
| Arc            | Overlapping red and blue strokes forming an "A", no squircle           | Fair. The site is now titled "A farewell to Arc".    |
| Raycast 2.15.1 | A dark keycap with a red glowing edge and "raycast" text               | Text is illegible small.                             |

Patterns:

- The icons that read best are **one bold white figure on a near-black or saturated field, with no text** (Wispr, Spokenly, Linear, Things).
- Microphones are the most common and least ownable choice.
- Wispr and Spokenly, Kalima's closest peers, are both black and white. A near-black Kalima icon sits in their family. The ة shape is what makes it ownable. INFERRED.

### 1.6 Prototype: the ة mark as a Liquid Glass icon (OBSERVED, rendered)

I built `Kalima.icon` in the scratchpad and rendered it with `ictool` (macOS, generations 26 and 27):

- Background: solid `srgb 0.0745, 0.0745, 0.0824` (#131315).
- Group 1, `nuqtas`: two diamonds from the design-system SVG, glass on.
- Group 2, `bars`: four rounded bars, glass on.
- Specular on, neutral shadow at 0.5, translucency off.

What I saw:

- **Default and Dark.** Warm-white bars with a soft glass edge and a small contact shadow. Calm and premium, with no added effects. Generation 26 and 27 look almost the same for this flat design.
- **Clear light.** A grey glass tile with white glyphs. **Clear dark:** a dark glass tile.
- **Tinted light.** The tile takes the tint (purple in Apple's preview) and the glyphs stay white. **Tinted dark:** a dark tile with tinted glyphs.
- All six keep the same silhouette, as the HIG asks.
- **Size.** At a mark width of 527/1024 (51 %), the 16 px render shows the nuqtas as a smudge. At 620/1024 (about 60 %), the bars stay separate at 16 px and the diamonds still read at 32 px. Use about 60 %.

---

## 2. The menu bar icon

### 2.1 Rules and sizes (OBSERVED)

- HIG menu bar: "The menu bar's height is 24 pt." "Consider using a symbol to represent your menu bar extra." "Both interface icons and symbols use black and clear colors to define their shapes; the system can apply other colors to the black areas". "Display a menu — not a popover — when people click your menu bar extra." (https://developer.apple.com/tutorials/data/design/human-interface-guidelines/the-menu-bar.json)
- Bjango: items can't be taller than 22 pt, and "A good size for a circular item to feel the same weight as system menu bar items is 16×16pt". Assets can be one SVG or PDF, or a 1x and 2x PNG pair. Template images use only the alpha channel. (https://bjango.com/articles/designingmenubarextras/)
- **What Kalima's tray library actually does.**
  - Handy locks `tray-icon` 0.24.1. Its macOS code sets `let icon_height: f64 = 18.0;` and scales width to match (https://github.com/tauri-apps/tray-icon/blob/tray-icon-v0.24.1/src/platform_impl/macos/mod.rs). So **every tray PNG is shown 18 pt tall.**
  - The current `tray-icon` main branch instead caps height at `MAX_ICON_HEIGHT: f64 = 22.0` and honours the image's scale factor. Its comment says the HIG "suggest[s] artwork nearer 16pt".
  - **Re-check the tray size whenever Tauri is bumped.** A 64 px PNG read at scale 1 would hit the 22 pt cap and look too big. INFERRED from the code.
- Measured on this Mac: SF Symbol `mic` at 15 pt Regular is about 15 pt tall. A 16 pt-wide ة mark is only about 9 pt tall, because the mark is wide and short. So the tray mark should use the full 18 pt width. OBSERVED (rendered side by side).

### 2.2 What Handy does today (OBSERVED, `src-tauri/src/tray.rs`, `src-tauri/resources`)

- Three states (`Idle`, `Recording`, `Transcribing`) plus a warning badge on idle.
- The images are 64 × 64 PNGs: a cartoon hand (idle), an ear in a filled disc (recording), a brain in a filled disc (transcribing), and the hand with a "!" badge (warning).
- Each comes in a light and a dark copy, plus pink "Colored" copies for Linux.
- The tray is built with `.icon_as_template(true)`, and every update calls `set_icon_with_as_template(Some(image), true)`.
- **So on macOS the dark/light pairs do nothing.** Template mode drops colour and uses alpha only. `get_current_theme` picks a file by window theme, which only matters on Windows and Linux.
- Decoded icons are cached per path, and the icon is only swapped when it changes. That is good and should stay.

### 2.3 How dictation apps show state (OBSERVED unless noted)

- **Superwhisper:** a coloured status dot on the icon. Yellow is loading, red recording, blue processing, green done for "a few seconds" (https://superwhisper.com/docs/get-started/interface-menu-bar.md, via spokenly-and-peers.md).
- **VoiceInk:** one static `menuBarIcon` image scaled to 22 pt tall, with no state change (VoiceInk/App/VoiceInk.swift, `MenuBarExtra … label`, https://github.com/Beingpax/VoiceInk).
- **Spokenly:** "Tightened the menu bar icon for a cleaner, narrower appearance" (2.16.5). It is menu-bar-only by default.
- **Monologue:** "the menu bar recording indicator is easier to see at different display scales" (1.5.1).
- **Wispr Flow:** a tray icon with the tooltip "Wispr Flow". I found no state changes documented.
- **macOS itself** shows the orange microphone privacy indicator whenever any app records. So Kalima's icon never has to shout "recording". INFERRED.
- Kalima's design law bans coloured status dots. Superwhisper's scheme is exactly the pattern to avoid.

### 2.4 What the ة mark should do at 16–18 pt (prototyped, OBSERVED renders)

I drew five states at 16 pt wide on light and dark menu bars, next to SF `mic`:

| State                                               | Shape                                                              | Read at 16 pt                                                                                   |
| --------------------------------------------------- | ------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| Idle                                                | Full mark: four bars and two nuqtas                                | Clear. Lighter than `mic`, so draw at 18 pt wide.                                               |
| Recording                                           | Nuqtas gone, bars stand tall (middle bars 50 units, outer bars 38) | Clear and distinct. It reads as "listening".                                                    |
| Working (transcribing or tidying)                   | The logo's pill as a 5-unit outline, with four short bars inside   | The most distinct shape. It echoes the overlay's working state.                                 |
| Downloading a model                                 | The mark at 35 % alpha, with bars turning solid                    | A bottom-up fill was hard to read. Fill **whole bars left to right** in four steps (25 % each). |
| Needs attention (permission, Secure Input, failure) | The last bar replaced by "!"                                       | Readable. No colour needed.                                                                     |

---

## 3. In-app icons

### 3.1 Options

| Source                                                          | Licence                                | Style                                                                                                            | Fill pairs        | Fit                                                                                             |
| --------------------------------------------------------------- | -------------------------------------- | ---------------------------------------------------------------------------------------------------------------- | ----------------- | ----------------------------------------------------------------------------------------------- |
| SF Symbols 27 (7,000+)                                          | Apple system-provided images (see 3.2) | Matches SF Pro exactly                                                                                           | Yes               | Native only. Not for the webview.                                                               |
| Lucide (in Handy today: `lucide-react` ^0.542, about 30 glyphs) | ISC                                    | 24 grid, 2 px stroke ("Strokes **must** be 2 pixels wide")                                                       | No                | Stroke can be changed in CSS. It is the default look of countless web apps.                     |
| Phosphor (1,512 regular glyphs)                                 | MIT                                    | 256 grid. Regular is a 16-unit stroke (1.0 px at 16 px). Six weights: thin, light, regular, bold, fill, duotone. | **Yes**           | Shapes are pre-expanded fills (`fill="currentColor"`), so the stroke width is fixed per weight. |
| Hugeicons free (about 6,000)                                    | MIT for the free Stroke Rounded set    | Rounded stroke                                                                                                   | No (Solid is Pro) | Friendly but busy.                                                                              |
| Custom Kalima set                                               | Ours                                   | Anything                                                                                                         | We draw them      | What the design law asks for ("draw them").                                                     |

Sources: Lucide design rules (Context7 `/lucide-icons/lucide`, docs/contribute/icons/design-principles.md). Phosphor weights and grid (Context7 `/phosphor-icons/react`), the asset list and MIT licence (https://github.com/phosphor-icons/core). Hugeicons licence (https://hugeicons.com/license-agreement). SF Symbols count (https://developer.apple.com/sf-symbols/).

Precedent: Raycast 2.0 is a React UI in a system WebView (see raycast-and-mac-craft.md). Its glyphs are a **custom set** drawn with designer James McDonald, using "simple outlines with a slightly bolder stroke" and shared stroke and radius rules (https://www.raycast.com/blog/a-fresh-look-and-feel.md). OBSERVED.

### 3.2 The SF Symbols licence: exact terms (OBSERVED)

**Xcode and Apple SDKs Agreement, §2.10 "System-Provided Images".** Read from `/Applications/Xcode.app/Contents/Resources/en.lproj/License.rtf` (Xcode 27.2):

> "The system-provided assets (e.g., images, symbols) owned by Apple and documented as such in Apple's Human Interface Guidelines for iOS, watchOS, iPadOS, tvOS, macOS, or visionOS ("System-Provided Images") are licensed to You solely for the purpose of developing Applications for Apple-branded products that run on the system for which the image was provided. You agree that you shall not use or incorporate the System-Provided Images or any substantially or confusingly similar images into app icons, logos or make any other trademark use of the System-Provided Images. Your use of the System-Provided Images shall also be subject to any specific use restrictions with respect thereto as set forth in the Apple Software or Apple's Human Interface Guidelines."

The same agreement defines "Application" as software "developed by You hereunder … specifically for use on Apple-branded products running macOS, iOS, watchOS, iPadOS, tvOS, or visionOS".

**HIG, SF Symbols** (https://developer.apple.com/design/human-interface-guidelines/sf-symbols.md):

> "Be sure to understand the terms and conditions for using SF Symbols, including the prohibition against using symbols — or images that are confusingly similar — in app icons, logos, or any other trademarked use."

> "SF Symbols includes copyrighted symbols that depict Apple products and features. You can display these symbols in your app, but you can't customize them."

**Apple Design Resources licence** (https://developer.apple.com/support/downloads/terms/apple-design-resources/Apple-Design-Resources-License-20230621-English.pdf). This covers Apple's templates and design kits:

> "you are granted a limited, non-transferable, non-exclusive license to use the Apple Design Resources solely for creating mock-ups of user interfaces designed for use in software products that run only on Apple's macOS, iOS, watchOS, tvOS, and/or visionOS operating system software"

> "You may not embed the Apple Design Resources in any software programs or other products."

A forum post quotes the SF Symbols page as saying "All SF Symbols shall be considered to be system-provided images as defined in the Xcode and Apple SDKs license agreements". I could not reach that page text directly (forum rate-limited, and the current SF Symbols page has no licence text). Treat it as THIRD-PARTY. I did not read the SF Symbols app installer's own licence, because the app is not installed.

**Reading (INFERRED, not legal advice):**

- On macOS, drawing SF Symbols **natively** (`NSImage(systemSymbolName:)`) inside Kalima is plainly within §2.10.
- **Exporting** SVGs from the SF Symbols app and bundling them into the webview is a grey zone at best on macOS.
- It is clearly outside the terms for the Windows build, which shares the same webview code. Any glyph "confusingly similar" to a symbol also can't go in the logo or app icon. The ة mark is fine.
- Use SF Symbols only for native surfaces: tray menu items if ever needed, and native alerts. Use our own set in the webview.

### 3.3 Matching SF Pro at 13 pt (OBSERVED, measured on this Mac)

Stroke widths, measured by coverage on 8× renders:

| Weight   | SF Symbol `square` at 11 / 13 / 15 pt | SF Pro "l" stem at 11 / 13 / 15 pt |
| -------- | ------------------------------------- | ---------------------------------- |
| Light    | 0.66 / 0.78 / 0.90                    | 0.78 / 0.91 / 1.04                 |
| Regular  | 0.86 / **1.03** / 1.18                | 1.01 / **1.18** / 1.35             |
| Medium   | 1.13 / 1.16 / 1.43                    | 1.24 / 1.45 / 1.67                 |
| Semibold | 1.29 / 1.32 / 1.63                    | 1.41 / 1.65 / 1.90                 |

Symbol box sizes at 13 pt Regular:

- Scale S: `house` 13.0 × 10.5, `doc.on.doc` 11.2 × 12.5.
- Scale M: `house` 15.5 × 13.2, `doc.on.doc` 13.0 × 16.0.
- Scale L: `house` 19.2 × 17.2, `doc.on.doc` 17.0 × 20.5.

So:

- A 13 pt label pairs with a glyph about **13–16 pt** tall (scale M). That means a 16 px box.
- Its stroke is **1.0–1.2 pt**.
- The draft's 1.5 px matches Semibold symbols. The HIG says "In general, match the weights of interface icons and adjacent text." (https://developer.apple.com/tutorials/data/design/human-interface-guidelines/icons.json)

### 3.4 Sizes

- **Sidebar.** The HIG gives small, medium and large sidebar sizes, "set … programmatically" or by the user's General setting. It lists no numbers (sidebars HIG, OBSERVED). The 16, 20 and 24 pt glyphs per size are from older HIG versions (INFERRED). Kalima uses a 16 px glyph, 13 px label and 28 px row.
- **Toolbar or header buttons.** A 16 px glyph in a 28 px square hit area.
- **Inline row actions.** A 14 px glyph in a 28 px hit area.
- **Chips and field adornments.** A 12–14 px glyph.

### 3.5 Filled versus outline when selected

- HIG SF Symbols: "you could … use the fill variant to indicate selection". "The outline variant works well in toolbars, lists, and other places where you display a symbol alongside text." "an iOS tab bar prefers the fill variant, whereas a toolbar takes the outline variant." OBSERVED.
- HIG Icons: "Provide a selected-state version of an interface icon only if necessary." OBSERVED.
- HIG Sidebars: "By default, sidebar icons use your app's accent color." OBSERVED. Finder and Mail sidebars keep outline glyphs and tint them with the accent colour. INFERRED (from memory of the shipped OS).
- Kalima has no brand colour and keeps the accent for focus, caret and checks. So the accent tint is not available as a selection cue. Switching to the **fill** form is the one extra cue that stays monochrome. It is the "necessary" case.

### 3.6 How peers do sidebar and action icons

- **Linear** (linear.app hero, Dec 2026): about 14 px custom outline glyphs (Pulse, Inbox, My issues, Reviews, Initiatives, Projects) in the same grey as the label. No colour, no plates. OBSERVED.
- **Things 3** (Mac App Store screenshot, v3.25):
  - Small **filled, coloured** glyphs for fixed lists: a blue Inbox tray, yellow star for Today, red calendar for Upcoming, teal stack for Anytime, beige box for Someday, green Logbook.
  - Grey progress-pie outlines for projects.
  - The selected row gets a grey fill, and the icon keeps its colour.
  - OBSERVED.
- **Raycast:** a custom outline set with a slightly bolder stroke. Colour comes almost only from content (real app icons). OBSERVED (raycast-and-mac-craft.md §3, §6).
- **Spokenly:** its site uses real app icons for integrations (Claude, Codex, ChatGPT, Terminal, VS Code). OBSERVED (spokenly.app image list). I could not see its Mac sidebar glyphs; the App Store screenshots are iPhone ones. NOT VERIFIED.
- **Wispr Flow:** the sidebar has Home, Insights, Dictionary, Snippets, Style and Notes, with Settings and Help bottom-left (wispr-flow.md). Its usage list uses real app icons. I found no screenshot of its sidebar glyphs. NOT VERIFIED.
- **Craft:** not researched this pass. NOT VERIFIED.

### 3.7 Icon plus label, or icon only with a tooltip

- NN/g: icon labels "should be visible at all times". Hover-revealed labels increase "the interaction cost" (https://www.nngroup.com/articles/icon-usability/). A UserTesting study: 88 % predicted labelled icons correctly, 60 % without labels (via search summary, https://www.usertesting.com/blog/user-friendly-ui-icons/). OBSERVED.
- HIG toolbars: "Prefer simple, recognizable symbols for items instead of text, except for actions like _edit_ that aren't well-represented by symbols." "Don't make people guess". "Keep actions with text labels separate." (https://developer.apple.com/tutorials/data/design/human-interface-guidelines/toolbars.json) OBSERVED.
- KDE HIG: don't use on-demand (hover) controls "as the only means to execute an action; they are only shortcuts" (https://develop.kde.org/hig/patterns-command/ondemand). OBSERVED.

Rules for Kalima (INFERRED from the above):

- **Icon-only plus tooltip** only for universally known glyphs that repeat on every row: Copy, Play/Pause, Close. They need an `aria-label`. The tooltip shows the name and shortcut ("Copy ⌘C") after about 500 ms.
- **Icon plus label** for anything Kalima-specific or consequential: Paste again, Use what I said, Try again, Download.
- **Hover reveal** is only a shortcut layer:
  - It also reveals on keyboard focus within the row.
  - It is always visible on the open or selected row.
  - Every action also lives in the open row and the right-click menu.
  - The row height never changes when actions appear (no layout shift).

---

## 4. Real app icons in history rows

### 4.1 What peers do (OBSERVED)

- Spokenly's overlay shows "the target app's real icon and name" before you speak (frame-notes-spokenly-video.md).
- Wispr's Insights and Style screens use real app icons (frame-notes-wispr-app.md).
- Raycast: "Colour comes almost only from content: app icons" (raycast-and-mac-craft.md).
- Kalima's design law: "Use real app icons, never approximations." The draft's coloured plates with white glyphs break this.

### 4.2 Getting them in Tauri

- **The objc2 route.** Handy already depends on `objc2` 0.6, `objc2-foundation` 0.3 and `objc2-app-kit` 0.3. `NSWorkspace` exposes:
  - `URLForApplicationWithBundleIdentifier(&NSString) -> Option<Retained<NSURL>>`
  - `iconForFile(&NSString) -> Retained<NSImage>` (feature `NSImage`)
  - `NSBitmapImageRep::representationUsingType_properties` for PNG.
  - Source: Context7 `/websites/rs_objc2-app-kit`, docs.rs. OBSERVED.
- **The crate route.** `file_icon_provider` 1.0.3 (MIT, updated 4 Dec 2026, 27k recent downloads) gives "Cross-platform … file icons on Windows, MacOS and Linux". `get_file_icon(path, size)` returns RGBA pixels (https://github.com/IohannRabeson/file_icon_provider). It suits the later Windows build. OBSERVED.
- **Timing on this Mac** (`NSWorkspace.icon(forFile:)`, OBSERVED): Raycast 93 ms (cold), Notion 36 ms, Safari 30 ms, Handy, Notes and Mail about 5 ms. Each `NSImage` held 32 representations.
- **Pipeline** (INFERRED):
  1. At paste time, record the bundle ID and app name. Handy already reads the frontmost app for per-app styles.
  2. On a background thread, resolve the URL and the icon.
  3. Rasterise a 64 px PNG: 20 pt at 2× plus headroom.
  4. Write it to `appCacheDir/app-icons/<bundleId>-<CFBundleVersion>.png`.
  5. Serve it to React through the asset protocol (`convertFileSrc`) or a small custom URI scheme (`kalima-icon://<bundleId>`), and cache it in memory.
  6. Clear the cache when the app's version or path changes, and when the system icon style (dark, clear, tinted) changes. I did not test whether `iconForFile` follows the user's icon style; check it.
- **Fallback** when the app is gone: a neutral monogram tile in `sunken` with `ink-2` text, with the same radius as real icons. Never a coloured plate.

---

## 5. State icons

- **Downloading.**
  - A 16 px progress ring (1.5 px track at ink 12 %, arc in ink), with a download arrow inside before it starts.
  - Hovering the ring swaps the arrow for Pause. Always pair it with words ("Downloading · 410 of 1,400 MB").
  - Update the arc at most about every 250 ms, and stop when done. No spinner loops.
- **Failed.** A warning-circle in **ink**, not red, followed by the reason in words and a "Try again" button. Red stays reserved for Delete (design system).
- **Language.** No globe or translate icon in rows or the bar. Show the language as a short text chip in its own script ("EN", "ع"). Text is more specific than any icon. The design law prefers specific words to symbols.
- **Model.** A custom "model" glyph: four short bars inside a rounded square. It ties the engine to the bars that make your words. Use it only in the Models sidebar item and the model picker.
- **Mic.** A microphone outline for the input-device picker. Microphone-slash for "No microphone" or a denied permission.
- **The brand mark inside the bar.** It is already decided: the live bar shows bars only, never the nuqtas (01-design-system.md). The full mark appears only in the app icon, the sidebar header plate and the idle menu bar icon.

---

## What Kalima should do

### A. App icon

1. **Format.**
   - `src-tauri/icons/Kalima.icon`, made in Icon Composer: a 1024 canvas, layers as SVG, text converted to outlines (there is none).
   - Keep the PNG list and an `.icns` for macOS 10.15–15. Make that `.icns` from `ictool --rendition Default --width 1024 --design-generation 27`, then `tauri icon`.
   - Add the `.icon` path to `bundle.icon`.
2. **Upgrade first.** `@tauri-apps/cli` to at least 2.12.6 (latest 2.13.0) and the `tauri` crate to match, or `tauri build` fails at actool on Xcode 27. If a build fails once, check for an orphaned `ibtoold` before retrying.
3. **Layers.**
   - Background: a solid fill `#131315`. Optional: Icon Composer's automatic gradient from #1C1D22 at the top to #0E0E10.
   - Group 1, "bars": four rounded bars in #F7F6F2, glass on, Mode Individual, Specular Automatic, translucency off, neutral shadow at 0.5.
   - Group 2, "nuqtas": two diamonds in #F7F6F2, the same glass settings, sitting in front of the bars so light catches them separately.
   - Two groups is enough. The limit is four.
4. **Geometry.** Centre the mark. Make it about **60 % of the canvas width** (about 620 px). Keep bar ends round: radius = half the bar width, as in the mark. Keep the corner radius on the diamonds (2 units of 12).
5. **Appearances.**
   - Default and Dark: the same artwork. Optionally lift Dark's background to #1A1B20 so it separates from a dark Dock.
   - Clear and Tinted: let the system derive them, then check all six with `ictool` at 1024, 64, 32 and 16 px for generations 26 and 27 before each release.
6. **Don't** add gloss, bevels, glow or text. Don't pre-mask the corners.

### B. Menu bar

1. **Canvas.** 18 × 18 pt, shipped as a 36 × 36 px PNG with template on. Black on transparent, alpha only.
   - The mark spans the full 18 pt width (about 17 pt plus 0.5 pt optical padding), so it is about 10 pt tall.
   - Bars are about 3 pt wide with 1.5 pt gaps.
2. **States.** Idle, recording, working, downloading (four steps), and attention, as in §2.4. One static image each. Swap only on a state change, and never animate.
3. **Clean-up.** Delete the light/dark pairs and the Linux pink "Colored" set. On macOS, keep one template file per state.
   - Windows needs the light/dark pair, chosen by `SystemUsesLightTheme`; Handy already does this.
   - Linux uses the dark-bar variant.
4. **Menu.** No icons on menu items (macOS 27 guidance). Checkmarks for the chosen model and mic only. A menu, not a popover.
5. **Re-check the size after any Tauri bump.** tray-icon main caps at 22 pt and reads the scale factor, so the PNG may need a 2× scale flag.

### C. In-app icon set

1. **Source.** A custom Kalima set:
   - Drawn on a **16 px grid** with a 1 px safe edge.
   - **1.25 px stroke**, round caps and joins, 2 px corner radius on boxes. Round terminals echo the mark's bars.
   - Seed the shapes from Phosphor (MIT; credit it in `THIRD_PARTY`), then redraw them as stroke paths.
   - Keep an outline and a fill form for the five sidebar glyphs.
   - Ship it as one React component file (`<Icon name="copy" />`) with `stroke="currentColor"`, `vector-effect="non-scaling-stroke"` and `aria-hidden` (the label lives on the button).
   - Remove `lucide-react` when done.
2. **Why this and not the others.**
   - SF Symbols can't legally travel to Windows in the webview.
   - Lucide's 2 px on 24 (1.33 px at 16) is heavier than SF Regular, has no fills, and is the generic web look the design law bans.
   - Phosphor's weights are fixed outlines at 1.0 or 1.5 px, not 1.25.
   - A small owned set (about 35 glyphs) is a few days of work. It matches SF Pro weight, and it is Kalima's own.
3. **Weights.**
   - 16 px glyph with 13 px text: 1.25 px. That sits on SF Pro Regular's 1.18 stem.
   - 14 px inline: 1.25 px.
   - 20 px and up (empty states, onboarding): 1.5 px.
   - On a 1× external display, 1.25 px renders slightly soft. Accept that, or snap it to 1 px with `@media (max-resolution: 1dppx)`.
4. **Colour.**
   - At rest, `ink-2`. On hover, `ink`. Selected, `ink` plus the fill form.
   - Disabled, `ink-3`. Destructive actions are text, not icons.
   - The accent colour only on focus rings and checkmarks.
5. **RTL.** Mirror the directional glyphs under `dir="rtl"`: caret-right, arrow-u-up-left, arrow-square-out, arrow-clockwise and arrow-counter-clockwise. Never mirror play, copy, checks or the mark.

### D. The full icon list

The "SF reference" column is only for matching meaning and weight while drawing; it is never shipped in the webview.

| Kalima name       | Where                                                 | Size    | Seed (Phosphor)                        | SF reference               | Notes                                                            |
| ----------------- | ----------------------------------------------------- | ------- | -------------------------------------- | -------------------------- | ---------------------------------------------------------------- |
| `mark`            | App icon, sidebar header plate (28 px), idle tray     | various | custom (ة)                             | —                          | Brand. Never shown in the live bar.                              |
| `home`            | Sidebar                                               | 16      | `house-simple` (+ fill)                | `house`                    |                                                                  |
| `styles`          | Sidebar, Styles header                                | 16      | `text-aa` (+ fill)                     | `textformat`               | The draft's pencil means "edit". "Aa" means how text is written. |
| `dictionary`      | Sidebar                                               | 16      | `book-open-text` (+ fill)              | `character.book.closed`    |                                                                  |
| `model`           | Sidebar "Models", model picker                        | 16      | custom (four bars in a rounded square) | `waveform`                 | Ties to the mark.                                                |
| `settings`        | Sidebar footer                                        | 16      | `gear-six` (+ fill)                    | `gearshape`                |                                                                  |
| `search`          | Search field adornment                                | 14      | `magnifying-glass`                     | `magnifyingglass`          |                                                                  |
| `clear`           | Clear search, close sheet                             | 12–14   | `x`                                    | `xmark`                    |                                                                  |
| `file-audio`      | "Transcribe a file" button (icon + label)             | 14      | `file-audio`                           | `waveform.badge.plus`      |                                                                  |
| `copy`            | Row hover action (icon only), open row (icon + label) | 14      | `copy`                                 | `doc.on.doc`               | Tooltip "Copy ⌘C".                                               |
| `paste-again`     | Open row (icon + label)                               | 14      | custom: `clipboard` + down arrow       | `doc.on.clipboard`         |                                                                  |
| `use-raw`         | "Use what I said" (icon + label)                      | 14      | `arrow-u-up-left`                      | `arrow.uturn.backward`     | Reads as "undo the tidy". Mirrors in RTL.                        |
| `play` / `pause`  | Audio playback in open row (icon only)                | 14      | `play` / `pause` (fill weight)         | `play.fill` / `pause.fill` | Solid by media convention.                                       |
| `retry`           | "Try again" on failed rows (icon + label)             | 14      | `arrow-clockwise`                      | `arrow.clockwise`          |                                                                  |
| `download`        | Model "Download" (icon + label)                       | 14      | `download-simple`                      | `arrow.down.circle`        |                                                                  |
| `progress-ring`   | Downloading, inline                                   | 16      | custom ring                            | `progress.indicator`       | Arrow inside before start, Pause on hover.                       |
| `cancel`          | Cancel a download                                     | 14      | `x`                                    | `xmark`                    |                                                                  |
| `warning`         | Failed state, permission notices                      | 14–16   | `warning-circle`                       | `exclamationmark.circle`   | Ink, not red.                                                    |
| `mic` / `mic-off` | Input picker, "No microphone"                         | 14      | `microphone` / `microphone-slash`      | `mic` / `mic.slash`        |                                                                  |
| `cloud`           | Cloud engine option                                   | 14      | `cloud`                                | `cloud`                    | "What left your Mac" stays words.                                |
| `lock`            | Secure Input notice                                   | 14      | `lock-simple`                          | `lock`                     |                                                                  |
| `check`           | Selected option, done                                 | 12–14   | `check`                                | `checkmark`                | Accent colour.                                                   |
| `caret-down`      | Select menus                                          | 10      | `caret-down`                           | `chevron.down`             | The draft already draws this.                                    |
| `caret-right`     | "›" opens detail                                      | 10      | `caret-right`                          | `chevron.right`            | Mirrors in RTL.                                                  |
| `external`        | "↗" leaves the app (docs, provider site)             | 12      | `arrow-square-out`                     | `arrow.up.right.square`    |                                                                  |
| `more`            | Overflow menu on rows, if ever needed                 | 14      | `dots-three`                           | `ellipsis`                 |                                                                  |
| `info`            | "How grades work"                                     | 14      | `info`                                 | `info.circle`              |                                                                  |
| `plus`            | "Add" in Dictionary or per-app list (icon + label)    | 14      | `plus`                                 | `plus`                     |                                                                  |
| `import`          | Dictionary "Import" (icon + label)                    | 14      | `upload-simple`                        | `square.and.arrow.down`    |                                                                  |
| App icons         | History rows 20, per-app list 18, filter chips 14     | —       | real, via `NSWorkspace`                | —                          | Monogram fallback.                                               |

These have **no icon** on purpose: Delete (a red text link plus confirmation), language (a text chip), keyboard shortcuts (keycaps), tray menu items, and filter chips other than the app's real icon.

### E. Row behaviour (history)

- **Collapsed row.**
  - Real app icon (20 px), then text, then meta.
  - On the right, a `copy` button (28 px hit area, 14 px glyph). It appears on hover and on `:focus-within`, fading 120 ms with no movement. It stays visible on the selected row.
- **Open row.**
  - Icon + label buttons: Copy, Paste again, Use what I said.
  - An icon-only Play with a tooltip.
  - A spacer, then the red "Delete" text link.
  - Failed rows lead with "Try again" (icon + label, primary).
- **Right-click** shows the same actions as a native-style menu, text only.

---

## Gaps and not verified

- The SF Symbols app's own installer licence (the app is not installed). The forum-quoted "system-provided images" line.
- The Wispr Flow, Spokenly and Craft Mac sidebar glyph styles. I found no Mac screenshots.
- Whether `NSWorkspace.icon(forFile:)` returns the user's dark, clear or tinted icon style on macOS 26/27.
- The exact HIG sidebar glyph sizes (the current HIG gives none).
- My prototypes live in the session scratchpad, not the repo. Rebuild the `.icon` in Icon Composer for real.

## Sources

- Apple, Creating your app icon using Icon Composer: https://developer.apple.com/documentation/xcode/creating-your-app-icon-using-icon-composer.md
- Apple HIG, App icons: https://developer.apple.com/tutorials/data/design/human-interface-guidelines/app-icons.json
- Apple HIG, The menu bar: https://developer.apple.com/tutorials/data/design/human-interface-guidelines/the-menu-bar.json
- Apple HIG, Icons: https://developer.apple.com/tutorials/data/design/human-interface-guidelines/icons.json
- Apple HIG, Sidebars: https://developer.apple.com/tutorials/data/design/human-interface-guidelines/sidebars.json
- Apple HIG, Toolbars: https://developer.apple.com/tutorials/data/design/human-interface-guidelines/toolbars.json
- Apple HIG, Menus (June 2026 icon guidance): https://developer.apple.com/tutorials/data/design/human-interface-guidelines/menus.json
- Apple HIG, SF Symbols: https://developer.apple.com/design/human-interface-guidelines/sf-symbols.md
- SF Symbols download page: https://developer.apple.com/sf-symbols/
- Xcode and Apple SDKs Agreement §2.10, local copy: /Applications/Xcode.app/Contents/Resources/en.lproj/License.rtf
- Apple Design Resources licence: https://developer.apple.com/support/downloads/terms/apple-design-resources/Apple-Design-Resources-License-20230621-English.pdf
- WWDC25 "Say hello to the new look of app icons": https://developer.apple.com/videos/play/wwdc2025/220 ; "Create icons with Icon Composer": https://developer.apple.com/videos/play/wwdc2025/361
- macOS 27 icons: https://tidbits.com/2026/06/22/macos-27-golden-gate-sharpens-tahoes-blurry-icons/ , https://www.macstories.net/linked/wwdc-2026-macos-27-icon-refinements/ , https://weblog.rogueamoeba.com/2026/06/26/free-the-icons/
- Squircle jail: https://9to5mac.com/2025/08/08/macos-tahoe-fix-gray-box-icons/ , https://heise.de/-11075561
- Tahoe and macOS 27 menu icons: https://tonsky.me/blog/tahoe-icons/ , https://9to5mac.com/2026/06/11/apple-again-warns-developers-not-to-do-what-apple-did-in-macos-26-tahoe/ , https://macrumors.com/2026/06/11/macos-27-golden-gate-menu-items/
- Tauri Liquid Glass icons: https://github.com/tauri-apps/tauri/pull/14671 , https://github.com/tauri-apps/tauri/issues/14207
- Tauri actool on Xcode 27: https://github.com/tauri-apps/tauri/issues/16538 , https://github.com/tauri-apps/tauri/issues/15315 , https://github.com/tauri-apps/tauri/issues/16386 , https://github.com/tauri-apps/tauri/pull/16564
- tray-icon sizing: https://github.com/tauri-apps/tray-icon/blob/tray-icon-v0.24.1/src/platform_impl/macos/mod.rs and the main branch of the same file
- Bjango, Designing macOS menu bar extras: https://bjango.com/articles/designingmenubarextras/
- VoiceInk menu bar code: https://github.com/Beingpax/VoiceInk (VoiceInk/App/VoiceInk.swift)
- Superwhisper menu bar: https://superwhisper.com/docs/get-started/interface-menu-bar.md
- Peer icons: https://itunes.apple.com/lookup (bundle IDs app.spokenly, com.goodsnooze.MacWhisper, com.culturedcode.ThingsMac) ; https://wisprflow.ai ; https://superwhisper.com ; https://linear.app ; https://arc.net ; https://github.com/Beingpax/VoiceInk
- Things 3 Mac screenshot: https://is1-ssl.mzstatic.com/image/thumb/PurpleSource211/v4/d8/98/87/d89887d8-e25f-5be8-322a-2a8b33772922/Mac_-_1.png/1600x1000bb.jpg
- Raycast glyphs and icon: https://www.raycast.com/blog/a-fresh-look-and-feel.md
- Lucide design rules: https://github.com/lucide-icons/lucide/blob/main/docs/contribute/icons/design-principles.md
- Phosphor: https://github.com/phosphor-icons/core , https://github.com/phosphor-icons/react
- Hugeicons licence: https://hugeicons.com/license-agreement
- NN/g icon usability: https://www.nngroup.com/articles/icon-usability/ ; KDE on-demand controls: https://develop.kde.org/hig/patterns-command/ondemand
- objc2-app-kit NSWorkspace: https://docs.rs/objc2-app-kit/latest/objc2_app_kit/struct.NSWorkspace.html
- file_icon_provider: https://github.com/IohannRabeson/file_icon_provider
- Local: src-tauri/src/tray.rs, src-tauri/src/lib.rs, src-tauri/resources/, src-tauri/tauri.conf.json, bun.lock, docs/study/\*.md
