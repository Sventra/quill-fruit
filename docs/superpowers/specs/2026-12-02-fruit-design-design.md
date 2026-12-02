# Fruit design: design

Status: draft for approval, 2026-12-02. Built in a fork of shinycake/quill,
with the intent to send it upstream as a series of pull requests.

The interactive mockup this design was agreed on (browser sketch, not
Quill code) is kept beside this file as
`2026-12-02-fruit-design-mockup.html`.

## Why

With Settings › Appearance › Glass effects on and the Floating layout,
Quill has real liquid glass, but on a flat dark backdrop the glass has
nothing to show and the window reads as dark boxes in a black void. The
chrome also looks generic: small type, crowded controls, a narrow column
floating in empty space.

Fruit design is one switch that gives Quill an Apple-style look in the
Liquid Glass manner: glass controls and panes over a living background, a
grainy "solar flare" gradient that moves slowly, in colours the person
picks. It must be cheap enough to leave on all day on a Windows laptop,
always readable, and with the switch off Quill must be exactly what it is
today, so the work can be merged upstream piece by piece.

## Goals

- One switch, **Fruit design**, in Settings › Appearance, with its own
  options (below). Off by default.
- An animated, grainy flare background behind the whole window, after the
  "Base + Glow + Grain" reference: bands bowed along an arc (pale sky,
  blush, a hot flare colour, a blue pulse, night), softened into a glow,
  then scattered by grain into flame-like streaks, with bursts that swell
  and fall back.
- Colours the person chooses: presets plus five custom colours.
- Apple-style chrome for the main window first, then the rest of the app.
- Readable text everywhere, in every palette.
- Low CPU and GPU cost; nothing animates when nobody is looking.

## Non-goals

- Using Apple's own assets: no SF Pro on Windows or Linux, no SF Symbols,
  no Apple or "Liquid Glass" names in the UI.
- Changing Classic or Floating when Fruit is off.
- New Telegram features. This is look and feel only.
- A light Fruit variant. Fruit is dark-only (see "Theme" below).
- Asking upstream first. There's no proposal issue before the first PR
  (the person's call); the PRs and their decision records make the case.

## Anti-goals (a failure even if it works)

- Fruit off changes any pixel or timing of today's Quill.
- It lags on Windows. (Issue 1507: Floating glass already felt laggy on
  DirectX 11.)
- Text that's hard to read, or text that flickers between dark and light
  as a flare passes behind it.
- It drains battery: frames drawn while the window is hidden, unfocused,
  or the system asks to save power.
- Code that breaks the repository's rules, so it can't be merged.

## Constraints

From the repository (AGENTS.md and docs/contributing):

- Every PR passes the nine local checks AGENTS.md lists (implicit state,
  stage enums, request match, owned timers, RefCell borrows, screen state,
  window scope, layout style, file size).
- Stages are enums, never bool flags. No `unwrap`/`expect`/`panic!`. Tests are
  deterministic: manual clocks, no sleeps.
- New features live in their own modules, and shared files only get their
  `mod` line (docs/contributing/structure.md).
- Anything that looks different per layout goes through the helpers in
  `src/ui/chrome/`, never by naming `LayoutStyle::` (check-layout-style.py).
- Glass surfaces are a closed list with roles (docs/decisions/glass-effects.md).
  A new surface needs a role and a line in that table. Message bubbles never get
  glass upstream; Fruit's frosted bubbles are an exception that has to be
  argued for (below).
- Every change is recorded in `docs/decisions/<topic>.md`, in the house
  style (what it adds, decisions, verification, not done), and proven with a
  screenshot demo (`register_demos!`, `.claude/skills/verify`).
- The maintainer merges focused PRs, usually 200 to 1,500 lines.

From the platform:

- GPUI redraws the whole window on every animation frame
  (`src/ui/agent_takeover_glow.rs` caps its sweep at 15 fps for that
  reason). The flare's frame rate is its main CPU cost.
- Today wallpapers are drawn on the CPU (`wallpaper_raster`, on the wallpaper thread),
  once per size, then painted as one image. A moving background can't use
  that path for its frames.
- Glass reuses its copied and blurred backdrop when nothing under it changed
  (`LensReuse`). Under a moving flare, every lens copies and blurs again on
  every frame. That re-copying is the cost that makes animated glass expensive.
- Glass runs on Metal, wgpu (Vulkan/GL) and DirectX 11. It has only been
  checked on a real GPU on macOS. The fork author's Windows machine is the
  first real Windows GPU it will meet.
- Labels inked per glyph from the glass under them (`with_lens_ink`) exist
  on Metal only.

## Approaches considered

1. **Fruit on top of Floating (chosen).** Fruit is its own saved choice.
   When on, the window uses Floating's card chrome with glass, plus new
   parts that each live in their own module and land as their own PR.
   Reuses the maintainer's machinery, fits their PR size, and any prefix of
   the series ships something useful. Cost: it inherits Floating's
   structure (breakpoints, centred column).
2. **Fruit as a third look** beside Classic and Floating. The most
   freedom, but every chrome helper must answer three looks forever. That's
   a large, permanent cost for the maintainer, and less likely to be merged.
3. **A theme pack** (background, colours and glass settings only, no
   chrome changes). The easiest to merge, but it leaves the chrome as it
   is, which was half of the complaint. Dropped.

## What the person decided

- A **Fruit design** switch in Settings › Appearance, with its own options.
- The background as above: animated, grainy, flare-like bursts, colours
  customisable.
- **Layout is the person's choice: Open or Paned.**
  - Open: chat list in a glass pane, messages directly on the background,
    the header and composer as floating glass capsules.
  - Paned: the conversation also sits in its own glass pane, with the
    header and composer inside it.
- **Match sidebar glass** (Paned only): on, the conversation pane uses the
  same Clear or Tinted glass as the sidebar. Off, it keeps its own darker
  glass, independent of the sidebar.
- **Glass: Clear or Tinted.** Tinted read well. Clear is only acceptable if its
  text stays readable.
- **Text on glass: Auto, Light or Dark.** Auto turns text dark where the
  background behind the glass is light. Light and Dark fix the colour and
  never change it (the cheap option).
- **Message bubbles always have white text**: they are dark (incoming) or
  accent (outgoing) fills.
- **Bubble opacity is the person's choice**, and bubbles may be clearer
  than they are today.
- It must not be heavy on CPU or GPU. On an integrated GPU, Motion
  defaults to Off (see "Pacing").
- Fruit is dark-only. In a light theme it switches the app to a dark
  theme while it's on (see "Theme").
- Fork first, pull requests upstream later, with no proposal issue first.

## The settings

Settings › Appearance gains a Fruit design section. Rows below the switch
show only while it is on. Defaults are my calls.

| Setting | Values | Default |
| --- | --- | --- |
| Fruit design | on / off | off |
| Conversation | Open / Paned | Open |
| Match sidebar glass (Paned only) | on / off | off |
| Glass | Clear / Tinted | Tinted |
| Text on glass | Auto / Light / Dark | Auto |
| Bubble opacity | 15% to 100% | 70% |
| Frost behind bubbles | 0 to 40 px | 20 px |
| Keep text readable | on / off | on |
| Palette | Solar, Aurora, Ember, Lagoon, Mono, or custom | Solar |
| Sky, Blush, Flare, Pulse, Night | five colours | Solar's |
| Motion | Off / Calm / Lively | Calm |
| Flare strength | 0 to 2 | 1 |
| Grain | 0 to 2 | 1 |
| Glow from | Top / Bottom | Top |

Preset colours (from the mockup): Solar `#efe6ff #ffb8cf #ff2a6d #4b4bd8
#110d22`, Aurora `#d9fff2 #7af5c8 #20c997 #3a5bd9 #07121c`, Ember
`#fff1d6 #ffc46b #ff5a1f #8a1c3c #140a0a`, Lagoon `#e3f6ff #8fd8ff #2f9bff
#6a3df0 #070c1d`, Mono `#f2f2f7 #c7c7cc #8e8e93 #3a3a3c #0a0a0c`.

While Fruit is on, the Layout (Classic/Floating) and Glass effects rows
show as managed by Fruit design. Their stored values are kept and come back
when Fruit is turned off. *(my call)*

## How it works

### State and the one resolve

- `AppearancePrefs.fruit: FruitPrefs` in `src/settings/appearance.rs`, one
  struct holding every setting above, saved in appearance_prefs.json. A
  file without the key, or with values this build doesn't know, reads as
  Fruit off and the rest of the file still loads (as `layout` and
  `material` already do).
- A pure `quill::fruit::resolve(prefs, readings, override) -> FruitLook`
  in the core crate, built like `glass::resolve` and
  `layout_style::resolve`: a table where the first matching row wins,
  unit-tested row by row. `QUILL_FRUIT=off|on` overrides it for demos and
  CI.
- When Fruit resolves on, it implies the Cards look (Floating's breakpoints
  apply: 600 px and under is one column with Classic's chrome, still over
  the flare) and the glass material.
- The chrome helpers read Fruit as data on `Chrome`, e.g. a
  `fruit: Option<FruitChrome>` holding the layout, glass style and metrics.
  They never name `LayoutStyle::`. Apple-style numbers (title size, row
  height, capsule heights, radii) are a `ChromeMetrics` constant used while
  Fruit is on.

### Theme

Fruit is dark-only (the person's decision). While Fruit is on:

- The app uses a dark theme. It takes the person's night theme
  (`AppearancePrefs::night_theme`), or Quill Dark if that one is light too.
  Their stored theme choice, auto-night schedule and day theme are kept,
  and they come back when Fruit is turned off.
- Auto night mode has nothing to switch while Fruit is on. Its settings
  row shows it's managed by Fruit design, like Layout and Glass effects.
- High Contrast (a `ThemeChoice`) still wins. Fruit then draws its
  high-contrast row from the readings table below, over High Contrast's
  own colours.
- Per-theme accents follow the dark theme in use.
- Like everything else, the override goes through one place: `fruit::resolve`
  picks the theme, and the theme code asks it. Feature code never checks
  whether Fruit is on to choose colours.

The readings, first match wins *(my call; it follows the existing glass
table)*:

| Reading | Flare | Glass | Bubbles |
| --- | --- | --- | --- |
| Fruit off | not drawn (today's wallpaper) | as today | as today |
| Reduce Transparency | still frame | solid Fruit fills | opaque |
| High contrast | still frame | solid, hairline edges | opaque |
| Battery saver or hot system | still frame | as glass resolves today (solid) | as set |
| Software graphics adapter | still frame (CPU) | solid (existing rule) | as set |
| Reduce Motion | still frame | glass, still | as set |
| Motion: Off | still frame | glass | as set |
| Window hidden, minimised or not focused | paused | glass | as set |
| Otherwise | moving | glass | as set |

### The flare

- **One formula, two implementations.**
  - The reference is a pure Rust function in the core crate,
    `fruit::flare::color(uv, t, &FlareParams)`, ported from the mockup's
    shader: arc, domain-warped fbm streaks, two travelling bursts, a
    five-stop smooth ramp, and grain that scatters the bands plus fine
    film grain.
  - The moving background is a new GPUI scene primitive, e.g.
    `Window::paint_flare(bounds, &FlareStyle, time)`, in the vendored
    gpui-pre crates, with ports of the same function in MSL, WGSL and HLSL.
    This follows the backdrop-lens precedent (docs/decisions/backdrop-glass.md),
    including failing safe: a shader that doesn't build draws the still frame.
- **The still frame** is rendered by the Rust function on the wallpaper
  thread, once per window size and palette, and painted as an image like
  any wallpaper today. It serves Motion Off, Reduce Motion, power saving,
  software adapters, a failed shader and the settings preview thumbnails.
  When the flare is still, glass reuse works again and Fruit costs about
  what Floating with glass costs now.
- **Pacing.** The flare asks for frames at a capped rate: Calm 15 fps,
  Lively 30 fps *(my call, the agent glow's precedent)*. It uses an owned
  timer and stops when the window is hidden, minimised or unfocused.
  Resuming continues from where it paused, with no jump.
- **Integrated GPUs default to Motion Off** (the person's decision, for
  when the GPU can't keep up). On a machine whose adapter is integrated,
  Motion starts as Off. The person can still turn on Calm or Lively, and
  their choice is kept from then on. A discrete GPU starts at Calm. The
  stored value says whether Motion is still the default or was chosen, so
  the default can follow a GPU change. How "integrated" is detected
  (adapter type from wgpu and DXGI, unified memory on Apple GPUs) is the
  builder's call. Apple Silicon is integrated by that rule, so it gets the
  same default.
- **Cost budget** *(my call)*: the flare pass at most 0.5 ms of GPU time
  per frame on an M-series Mac at 1200x800 @2x, measured the way
  backdrop-glass.md measured. The whole Fruit window, moving, stays below
  the budget the fork author sets after the first measurement on their Windows GPU.
  If it's over, the builder may draw the flare at reduced resolution (it is
  soft) with the grain at full resolution.

### Text on glass (Auto)

- No reading back from the GPU and no per-frame work. Because the flare is
  our own formula, a low-resolution **brightness map** (about 64x40) is
  computed on the wallpaper thread whenever the palette, settings or window
  size change. Each cell holds the brightest the flare gets there across
  its whole animation, sampled over a loop of `t`.
- Each glass surface (a sidebar row, the header capsules, the composer,
  the date pills, the tabs) looks up the cells under its rect,
  composes them with the glass tint above it (Clear or Tinted, and the
  conversation pane's own glass in Paned), and picks dark or light text by
  contrast, with a bias towards white. The mockup's thresholds: dark only
  when it wins by 1.45x, back to light below 1.1x.
- *(my call)* Each cell holds both the brightest and the darkest the flare
  gets there, so the ink is chosen by its worst case in both directions:
  dark text is never left on a moment of Night colour. The target is 4.5:1
  for primary labels and 3:1 for secondary text and icons, held by the
  contrast tests. Where neither ink reaches the target, white wins and the
  glass's tint under that surface thickens just enough to reach it.
- *(my call)* The ink is decided per row, so a tall sidebar card can be dark
  at the top and white below it, as in the mockup. While the list scrolls,
  each row keeps its ink, and it is decided again once scrolling stops, so
  rows never flip mid-scroll. It needs recomputing only when rows come to
  rest or settings change.
- Because it uses the extremes over the whole animation, text never flickers
  as flares pass. It works the same on all three backends, so the
  Metal-only glyph ink isn't needed.
- Light and Dark skip all of this, and the person's fixed choice wins even
  where it reads poorly *(my call: it is what they asked for)*.

### Message bubbles

- In Fruit, incoming bubbles are a dark neutral fill and outgoing bubbles
  the theme's accent *(my call; the mockup's `#0a84ff` was a stand-in)*,
  both at the person's opacity, with white text always.
- **Keep text readable** (on by default, my call): per bubble, the
  bubble's opacity is raised just enough that white text holds 4.5:1
  against the brightest the flare gets behind it, using the same
  brightness map. Elsewhere the person's opacity is used as set.
- **Frost behind bubbles** is drawn, not a backdrop lens *(my call)*.
  Behind a bubble there is only the flare (and the pane's tint in Paned), so
  each bubble paints the same flare formula under itself, softened by the
  Frost amount and without grain, then its fill on top. This uses no lenses,
  stays inside the lens and band budget that `src/ui/glass/scene_tests.rs`
  asserts, and isn't glass on bubbles, so no upstream exception is needed.
  Frost costs one extra small flare pass per visible bubble.

### Layout and glass

- **Open** is Floating's chrome restyled: the sidebar card, header pills and
  composer pill, with the flare instead of the wallpaper.
- **Paned** adds a conversation card (role Card) holding the header,
  history and composer, with the header pills drawn flat inside it. With
  Match sidebar glass on, it takes the sidebar's Clear or Tinted recipe; off,
  a darker frost of its own (mockup: tint `#100c1a` at 0.55).
- Fruit glass recipes live in `src/ui/glass/recipes.rs` as Tinted and Clear
  variants of the existing roles, scaled by the existing tuning dials. The
  surfaces table in glass-effects.md gets the Paned card and the bubble
  frost.
- The flare replaces the chat wallpaper behind the whole window while Fruit
  is on, including chats with their own Telegram wallpaper *(my call; see
  Open questions)*.
- *(my call)* Fruit applies to every Quill window: the main window, chat
  windows and the Settings window each draw their own flare, and only the
  focused one moves. The setting is app-wide like `layout` and `material`,
  and each window keeps its own flare clock and brightness map with its
  window state, as `check-window-scope.py` expects. Until PR 8, menus,
  toasts, the media viewer and dialogs keep the glass recipes they use in
  Floating today.

### Apple-style chrome

These come from the mockup and Apple's Liquid Glass conventions:

- a large bold title ("Chats") at the top of the sidebar
- a segmented Chats / Contacts / Calls control
- a capsule search field and capsule folder chips
- rows without separators, the open row a soft lighter capsule
- 46 px avatars
- the header as a glass capsule (avatar, title, subtitle) and a capsule
  group of icon buttons
- the composer as a capsule between round glass buttons
- date pills on glass
- bubbles with 20 px radius and a tighter corner toward their side
- text in the platform's system font (SF on macOS, Segoe UI Variable on
  Windows, the desktop's UI font on Linux) at Apple-like sizes and weights
- icons redrawn in a line style; Quill's own icons are kept where a redraw
  isn't needed

## The PR series

Each PR is mergeable on its own, carries its decision record and demos,
and passes the nine checks. Order:

1. **Flare core, switch and settings** *(my call: one PR, since a core
   with no UI is unused code a maintainer won't merge)*. `fruit::flare`
   (the Rust function, periodic in `t` so the brightness map can bound
   it), `FlareParams`, presets, the still-frame raster on the wallpaper
   thread, the brightness map, `FruitPrefs`, `fruit::resolve` with its
   table tests, the settings section with a live still preview, and the
   still flare behind the whole window in the Open layout. Tests:
   determinism, the ramp, the map really bounding the samples. Demo
   `ready-fruit`.
2. *(merged into 1)*
3. **The moving flare.** The scene primitive on Metal, wgpu and DirectX,
   pacing and pausing, the fail-safe to the still frame. Verification on
   macOS and on the fork author's Windows machine (GPU time with and
   without motion), plus CI captures on lavapipe and WARP like stage 2 and 3
   of backdrop-glass.md.
4. **Fruit glass and text on glass.** Tinted and Clear recipes and the Auto,
   Light and Dark modes via the brightness map.
5. **Bubbles.** Opacity, Keep text readable, Frost (with its exception
   argued in the record).
6. **Paned and Match sidebar glass.**
7. **Apple-style main window.** Metrics, type, the controls above.
8. **The rest of the app**, scoped when 1 to 7 have landed: menus, the
   settings window, the media viewer, dialogs, profiles.

Fork workflow: fork shinycake/quill on GitHub, add it as a remote of this
clone (`C:\Users\andre\IdeaProjects\quill`), one branch per PR off
upstream `main`, rebased before each PR opens, and deleted after merge
(AGENTS.md).

## Verification

- Pure tests for every resolve table, the prefs' defaults and unknown
  values, the brightness map, and the readability guard's 4.5:1.
- Parity between the Rust flare and each shader, as backdrop-glass.md did:
  a capture against the CPU render, with a small mean-difference threshold.
- Screenshot demos for each PR in light and dark, Open and Paned, Clear and
  Tinted, and still. The verify skill is written for the maintainer's Mac;
  running demo captures on Windows is part of PR 2's work.
- Frame cost measured with and without Fruit, moving and still, on macOS
  and on the fork author's Windows GPU, recorded in the decision record.

## Left to the builder

The noise functions and shader structure, the exact metrics and font
sizes, the brightness map's resolution and time samples, the names of
modules, demos and types, the fps within the caps, reduced-resolution
drawing if needed, and how the settings section previews the flare.

## Open questions

- **Per-chat wallpapers.** Should a chat with its own Telegram wallpaper
  show it instead of the flare while Fruit is on? For now the flare
  replaces it (my call). A "Use chat wallpapers" option can come later if
  people miss them.
