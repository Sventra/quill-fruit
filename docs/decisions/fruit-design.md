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

- **The scrim.** The window's backdrop lays a band of black over the flare
  under the strip, `flare::strip_scrim_alpha` strong, and fades it out over
  the 24 px below the strip.
- **How strong.** It is the least alpha, in steps of 0.05, that gives white
  text 4.5:1 over the brightest colour that can sit there: Sky and Blush
  with the glow from the top, Night with it from the bottom. It leaves room
  for the film grain.
- **Where the strip is already dark** (Solar glowing from the bottom, or a
  dark custom sky) there is no scrim.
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

## Not done here

- **Later steps of the design:**
  - the moving flare (a scene primitive on Metal, wgpu and DirectX), with
    its pacing and Motion setting
  - Clear and Tinted glass, and text on glass with its brightness map
  - bubble opacity, frost and the readability guard
  - Paned, with Match sidebar glass
  - the Apple-style chrome
  - the rest of the app
- Linux and macOS were not built or captured in this step.
