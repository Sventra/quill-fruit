# Fruit design: the switch, the still flare (step 1)

Settings › Appearance › **Fruit design** (off by default) gives Quill an
Apple-style look in the Liquid Glass manner: Floating's glass cards over a
grainy "solar flare" gradient in colours the person picks, in a dark theme.
With the switch off Quill draws exactly what it drew before. The design and
the steps after this one are in
docs/superpowers/specs/2026-12-02-fruit-design-design.md.

This record grows with the work; each section names the step that landed it.

## One choice, everything else derived (step 1)

- `AppearancePrefs.fruit: FruitPrefs` (`quill::fruit::prefs`) is the only
  new persisted state: the switch, a palette (Solar, Aurora, Ember, Lagoon,
  Mono or Custom), the five custom colours, flare strength and grain
  (0 to 200%), and the edge the glow comes from. A file without the key
  reads as Fruit off. An unknown palette or edge reads as Solar or Top, and
  out-of-range numbers are clamped when read. The rest of the file always
  loads.
- `quill::fruit::resolve(prefs, override) -> FruitLook` is pure:
  `Off`, or `On(FlareSpec)`. `QUILL_FRUIT=off|on` wins over the switch,
  for demos and captures.
- Four places ask it, and each returns its old value when Fruit is `Off`:

  | Place | While Fruit is on |
  | --- | --- |
  | `QuillApp::look` (the layout) | Floating (`layout_style::with_fruit`); Floating's breakpoints still apply, so 600 px and under is Classic's chrome |
  | `apply_appearance` (glass) | the Glass material. The system's readings (Reduce Transparency, contrast, power, software adapter) still turn it solid, as in glass-effects.md |
  | `apply_appearance` and `resolve_app_theme` (the theme) | night mode, with the person's night theme, or Quill Dark if that one is light. High Contrast still wins, and the theme editor's preview still shows as edited |
  | `chat_look` (the wallpaper) | the flare, behind every chat, its own Telegram wallpaper included |

- The stored layout, glass, theme and schedule are never written by Fruit.
  They come back when it goes off. While it is on, the Layout, Glass
  effects and Auto-night rows are disabled and say "Managed by Fruit
  design".

## The flare (step 1)

- `quill::fruit::flare` is the formula, after the reference image's "Base +
  Glow + Grain":
  - five colours bowed along an arc and mixed in sRGB
  - a domain-warped noise field for the flame-like streaks
  - two travelling bursts
  - grain that scatters the bands, plus fine film grain
- Time enters only through a phase that turns once every
  `FLARE_PERIOD_S` (60 s), so the flare repeats exactly. Step 3 animates
  it, and step 4 bounds what any spot can show over one period.
- **Still, it is a wallpaper.** `Wallpaper::Flare(FlareSpec)` renders on
  the wallpaper thread through the existing cache, once per window size and
  palette, fitted to the whole window. Nothing is drawn per frame, and glass
  over it reuses its backdrop like glass over any picture.
- The field is worked out on a grid four pixels apart and interpolated: it
  is soft. Grain is added per pixel, at full resolution.
- Cost: a 7680x4320 frame (a 4K display at 2x) takes about 2.1 s in a
  release build and about 20 s in a debug build, on the wallpaper thread
  (Windows 11, x64). The window shows the Night colour until it lands.

## The title strip (step 1)

Floating leaves the title strip transparent, so the flare runs under it, and
every preset's Sky is pale. With the glow from the top, the strip's white
menu labels and window buttons would sit on it at about 1.1:1.

- **Dark ink, no scrim.** Over the cards the strip carries no labels, so
  the flare runs to the window's top edge unshaded; where the sky is too
  pale for white, the window buttons turn dark instead (`fruit_strip_ink`).
  An earlier step laid a band of black over the strip; it went when the
  large title took the strip's labels away.
- **How pale.** `flare::strip_scrim_alpha` still decides it: the least
  black alpha, in steps of 0.05, that would give white text 4.5:1 over the brightest colour that can sit there: Sky and Blush
  with the glow from the top, Night with it from the bottom. It leaves room
  for the film grain.
- **Where the strip is already dark** (Solar glowing from the bottom, or a
  dark custom sky) the buttons keep the theme's ink.
- A window of 600 px or less draws Classic's solid strip, so it needs none.

## The section (step 1)

- Settings › Appearance has a Fruit design card above the scale, layout and
  glass card. While Fruit is on it shows:
  - six palette tiles, each a still flare in that palette
  - the five colours, with Edit colours
  - Flare strength and Grain
  - Glow from
- **Edit colours.** It switches to Custom from the colours shown and puts a
  picker in place of each swatch. The kit's `ColorPickerState` needs a
  window and the page body has none, so the pickers are built by that
  click. They are dropped when a preset replaces the colours they show.
- **The sliders save on release.** Each saved value draws the flare again
  on the wallpaper thread, so a value per drag step would queue renders
  for nothing.
- The section's controls are app-wide like the glass tuner's
  (`scripts/app-wide-fields.txt`).
- The search finds it by "fruit", "flare", "grain" and the other keywords
  in `settings_catalog/entries/appearance.rs`.

## Verification (step 1)

- **Tests:**
  - `src/fruit/*_tests.rs`: the prefs and their defaults, hand-edited
    values, the presets, the flare's period, its edges, Top against
    Bottom, grain off, a 4K raster and determinism, and the resolve table.
  - `src/ui/fruit/fruit_tests.rs`: cards, glass and dark with Fruit on and
    the stored choices untouched; a light night theme falling back to
    Quill Dark; High Contrast winning; every chat showing the flare;
    on-then-off restoring the window; a narrow window keeping the flare;
    and the section's switch, presets, colour edit and managed rows.
- **Captures** with the demo-capture build on Windows 11 at 1200x800:
  - `ready-fruit` with `QUILL_FRUIT=on` and `off`, and
    `ready-settings-fruit`.
  - With Fruit off, `ready-chats` and `ready-settings-appearance` are
    byte-identical to the commit before Fruit.
- **The repository's nine checks pass, with one caveat.**
  `check-screen-state.py` and `check-window-scope.py` fail on Windows on
  the commit before Fruit too: their allow-lists use `/` and Windows paths
  use `\`. Run with paths printed as `/`, screen-state passes, and
  window-scope prints exactly what it prints for the commit before Fruit.
  They need a Linux or macOS run before this merges.

## The moving flare (step 2)

- **A scene primitive.** `FlareQuad` (vendored gpui-pre,
  `scene/flare.rs`) is a procedural fill; `Window::paint_flare` inserts
  one. It batches like an underline and reads nothing under it. Each
  backend draws it with a line-by-line port of `quill::fruit::flare`:
  - `shaders_flare.hlsl` (DirectX)
  - `shaders_flare.wgsl` (wgpu)
  - `flare_vertex` / `flare_fragment` in `shaders.metal`

  The GPU works the field out per pixel; the CPU raster interpolates a
  4-pixel grid. Same formula, sharper.
- **Failing safe.** DirectX and wgpu build the pipeline on the first frame
  with a flare. One that fails is logged once and draws nothing, so the
  still flare under it shows. wgpu's texture instance transport (WebGL)
  and snapshot passes draw no flare.
- **Metal.** Its pipeline is optional: one that fails to build is logged
  and the flare is not drawn. The flare's MSL sits in the shared
  `shaders.metal`, so a compile error in it would still fail the whole
  library. That risk is accepted until the shader has been compiled on a
  Mac.
- **The clock.** It is worked out in f64 and wrapped to one period
  (`flare::clock`), so grain, which hashes the time, stays fine-grained
  over long sessions.
- **Glass over a moving flare** can't reuse its backdrop
  (`backdrop_frame.rs` counts a flare as unknown, like a surface), so it
  copies every frame the flare moves.
- **Pacing.** The window's backdrop paints the moving flare over the still
  one and asks the frame clock for the next tick: Calm at 15 frames a
  second, Lively at 30 (its clock runs 2.2 times as fast). The clock stops
  behind another app, in a hidden window and when nothing asks. Reduce
  Motion, battery saving and Motion Off draw the still flare alone.
- **Motion's default.** Off on an integrated GPU, Calm otherwise, until
  the person picks (`FruitPrefs::motion` is `None` until then). The GPU's
  kind comes from its device name (`is_integrated_gpu`).

## Glass, text and bubbles (step 3)

- **Glass.** Tinted (the default) is a deep violet-black frost: a frost of
  at least 0.6 and a 14 px blur. Clear keeps 35% of the shipped frost.
  Both are `recipes::fruit` over the existing roles; media glass keeps its
  own.
- **Text on glass.** Light and Dark are fixed. Auto over Tinted glass is
  the theme's light text. Auto over Clear glass is decided per chat row
  from `quill::fruit::brightness`:
  - The map holds, for a 24 x 40 grid, the darkest and brightest luminance
    over 24 moments of the flare's period, spread to the neighbouring
    cells, with a margin.
  - A row goes dark only where dark text holds 4.5:1 at the darkest moment.
  - Elsewhere it keeps light text, over just enough black shade that white
    holds 4.5:1 at the brightest moment (`row_tone`).
  - Rows record where they sat (a probe painted with them) and decide only
    from a place held for two frames, so nothing flips while the list
    scrolls.
- **Bubbles.**
  - The fill's alpha is the person's opacity (15 to 100%, default 70%).
    With Keep text readable, the alpha is raised just enough that white
    text holds 4.5:1 over the brightest colour a bubble can sit on, Blush
    to Night (`flare::bubble_alpha`).
  - Frost (0 to 100%, default 60%) draws, inside the bubble's rounded
    shape and under its fill, the same flare at the same moment with that
    much of the grain removed. It is one small flare quad per visible
    bubble: no backdrop is copied and no glass is drawn on bubbles.
  - Bubbles round to 18 px.

## Layout and chrome (step 4)

- **Open** keeps the conversation on the flare:
  - the chat list has a large title, the tab shown
  - the header is two glass capsules, the title and the actions, with the
    pinned message and other bars in a card under them
  - the composer is a round attach button, a capsule holding the field and
    what hangs over it, and a round send button

  `composer_block` is built from shared parts (`composer_panels`, the
  leading buttons, the field's row, the send button), so Classic and
  Floating draw what they drew before.
- **Paned** puts the conversation in a glass card inset by the gutter.
  With Match sidebar glass it takes the sidebar's glass; without it, a
  deeper frost (0.75) of its own. The header and composer stay inside it
  as Floating draws them.
- **Avatars and text sizes.** Floating's rows (72 px, 54 px avatars) are
  already at the mockup's scale, and message text keeps the person's size.

## Verification (steps 2 to 4)

- **Tests:**
  - `src/fruit`: prefs, flare, brightness map, row tones, bubble alpha,
    GPU kinds.
  - `src/ui/fruit/fruit_tests.rs`: 23 tests, each option's row and effect.
  - `backdrop_lens_tests.rs`: a flare batches on its own; a lens over it
    copies every frame.
  - `rounded_mask_tests.rs`: `FlareQuad`'s layout in all three shader
    languages.
  - `gpui-pre-windows`: `the_flare_shaders_build` (WARP).
- **DirectX** (Windows 11, debug and release, `fxc`): captured.
  `fruit::flare::tests::the_gpu_flare_matches_the_formula`, run with
  `--ignored` on a `ready-fruit` capture at `QUILL_FRUIT_CLOCK=3`, measures
  a mean difference of 2.2/255 against the CPU raster (worst 16/255, where
  the GPU is sharper than the CPU's grid).
- **wgpu:** the flare's WGSL validates with naga 30.0.2 (the crate's own
  test, and a scratch build on Windows), and the renderer compiles for
  `x86_64-unknown-linux-gnu` with stub C tools. Not run on Linux.
- **Metal:** the renderer compiles for `aarch64-apple-darwin`. The shader
  itself has not been compiled (no Mac here).
- **Demos:** `ready-fruit`, `ready-fruit-clear`, `ready-fruit-paned`,
  `ready-settings-fruit`.

## Not done here

- The Metal shader compiled and run on a Mac, and the wgpu path run on
  Linux.
- Menus, popovers, toasts and the media viewer take Fruit's glass through
  their existing roles. The Settings window, dialogs and profile pages keep
  Floating's layout over the flare, with no Apple-specific restyle of
  their own.
- The sidebar's header (large title, tabs, chips, search) takes the card's
  ink, not per-row ink.

## The rest of the app: Apple's system palette

Fruit restyles every kit component through the theme rather than screen by
screen (`fruit::theme_colors`, applied in `apply_appearance` after the
palette's own colours):

- Apple's dark-mode grounds (`#1C1C1E`, `#2C2C2E`), labels (secondary label
  at 68%), hairline separators (white 12%), grey fills
  (`rgba(120,120,128,.18–.36)`) and status colours (blue `#0A84FF`, green
  `#30D158`, red `#FF453A`, orange, yellow, pink, teal). The accent the
  person chose stays.
- White washes for hover (10%), press (16%) and selection (14%); round icon
  buttons (`Theme::round_icon_buttons`); a green switch with a white knob.
- Radii 10 / 14 (controls / large surfaces) and 20 px dialog padding
  (`Theme::dialog_padding`), restored to the kit's 6 / 8 / 16 when Fruit is
  off.
- Settings groups are filled inset-grouped cells, not outlined boxes.
- Day pills and service messages on the flare take a dark tint
  (`fruit::service_fill`, through `chat_palette::service_bg`).
- List rows in the chat-list column (contacts, communities, saved
  sublists, forum topic strip) rest on `list_row_fill`, clear over glass,
  instead of the opaque sidebar colour.
