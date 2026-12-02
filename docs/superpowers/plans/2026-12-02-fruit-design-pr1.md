# Fruit design PR 1: switch, settings and still flare — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the Fruit design switch in Settings › Appearance, with its palette, flare strength, grain and glow direction. When it's on, the window draws a still grainy flare behind it, uses Floating's card chrome with glass and a dark theme, and every stored choice comes back when it's turned off.

**Architecture:** The core crate gains `quill::fruit`, which holds the prefs, one pure `resolve`, and the flare formula with its CPU raster. The UI side doesn't check whether Fruit is on in feature code. Instead, four existing places ask `fruit::resolve`:
- `QuillApp::look()` for the layout
- `apply_appearance` for glass and the dark theme
- `chat_look` for the wallpaper
- the Appearance page for the new section and the "managed" captions

The still flare is a new `Wallpaper::Flare` variant, rendered on the existing wallpaper thread and cache. So it is fitted to the whole window and costs nothing per frame.

**Tech Stack:** Rust 1.100, GPUI (vendored gpui-pre / gpui-kit), serde, Quill's `.strings` localisation, screenshot demos (`register_demos!`).

**Spec:** `docs/superpowers/specs/2026-12-02-fruit-design-design.md` (PR 1 of "The PR series").

## Global Constraints

- Fruit off changes no pixel or timing of today's Quill. Every branch keyed on Fruit returns today's value when it resolves `Off`.
- Run before every commit's push: the nine checks in AGENTS.md (`check-implicit-state.py`, `check-stage-enums.py`, `check-request-match.py`, `check-owned-timers.py`, `check-refcell-borrows.py`, `check-screen-state.py`, `check-window-scope.py`, `check-layout-style.py`, `check-file-size.sh`). Files stay under 1,000 lines. Tests go in `*_tests.rs` files via `#[path]`, as `layout_style_tests.rs` does.
- No `unwrap`/`expect`/`panic!` in non-test code, no unchecked indexing (`#![deny(clippy::indexing_slicing)]` at the top of every new file), no new `RefCell` borrows.
- Never name `LayoutStyle::` outside `src/ui/chrome/` and `quill::layout_style`, tests excepted.
- No Apple or "Liquid Glass" in UI strings. The feature's name is "Fruit design".
- Preset colours exactly:
  - Solar `#efe6ff #ffb8cf #ff2a6d #4b4bd8 #110d22`
  - Aurora `#d9fff2 #7af5c8 #20c997 #3a5bd9 #07121c`
  - Ember `#fff1d6 #ffc46b #ff5a1f #8a1c3c #140a0a`
  - Lagoon `#e3f6ff #8fd8ff #2f9bff #6a3df0 #070c1d`
  - Mono `#f2f2f7 #c7c7cc #8e8e93 #3a3a3c #0a0a0c`
- Defaults: Fruit off, palette Solar, flare strength 100%, grain 100%, glow from Top.
- While Fruit is on, the dark theme is the person's `night_theme`, or `ThemeId::default_night()` (Quill Dark) if that palette is light. High Contrast still wins over Fruit.
- **Deviation from the spec, on purpose:** the spec puts the brightness map in PR 1, but nothing reads it until PR 4, so it moves there. This keeps unused code out of PR 1. The flare formula is still made periodic now (`FLARE_PERIOD_S`), so the map can be built on it later.

## Review Focus

1. **A large window.** At 3840x2160 @2x, the flare raster must stay quick enough on the wallpaper thread that the window doesn't sit on its plain fill for seconds. The field is computed at a quarter of the size. Test: `raster_at_4k_has_the_full_size_and_finite_pixels` (Task 2).
2. **A hand-edited prefs file.** Colours above `0xFFFFFF`, percentages above 200 or an unknown palette name must load: clamped or defaulted, with the rest of the file intact. Tests in Task 1.
3. **High Contrast with Fruit on.** High Contrast keeps its own palette. Fruit must not swap it for the night theme. Test: `high_contrast_wins_over_fruit` (Task 3).
4. **Off brings everything back.** After on then off, the layout, the glass material, the theme and the wallpaper match what they were before, and the prefs file still holds them. Test: `turning_fruit_off_restores_the_window` (Task 4).
5. **A window 600 px wide or narrower.** It draws Classic's chrome (Floating's rule) with the flare still behind it, without falling back to the plain backdrop. Test: `a_narrow_window_keeps_the_flare` (Task 4).

---

### Task 1: Fruit prefs and palettes (core)

**Files:**
- Create: `src/fruit/mod.rs` (module doc, `pub mod prefs; pub mod flare; pub mod resolve;`, re-exports)
- Create: `src/fruit/prefs.rs`
- Create: `src/fruit/prefs_tests.rs`
- Modify: `src/lib.rs` (add `pub mod fruit;` in alphabetical position)
- Modify: `src/settings/appearance.rs` (field on `AppearancePrefs` and in its `Default`)

**Interfaces:**
- Produces:
  - `pub struct FruitPrefs { pub enabled: bool, pub palette: FruitPalette, pub custom: [u32; 5], pub flare_pct: u16, pub grain_pct: u16, pub glow_from: GlowFrom }`, with `#[serde(default)]` and derives `Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize`. `Default` gives off, Solar, `custom` = Solar's colours, 100, 100, Top.
  - `pub enum FruitPalette { Solar, Aurora, Ember, Lagoon, Mono, Custom }`, serialised lowercase. An unknown string loads as `Solar` through `FruitPalette::deserialize_or_solar`, modelled on `LayoutStyle::deserialize_or_classic`.
  - `pub enum GlowFrom { Top, Bottom }`, serialised lowercase. An unknown string loads as `Top`.
  - `pub const PRESETS: [(FruitPalette, [u32; 5]); 5]`
  - `impl FruitPrefs { pub fn colors(&self) -> [u32; 5]; pub fn flare(&self) -> f32; pub fn grain(&self) -> f32; pub fn with_color(self, index: usize, rgb: u32) -> Self; pub fn with_palette(self, palette: FruitPalette) -> Self }`
    - `flare()` and `grain()` return the clamped percentage `/ 100.0`, in 0.0..=2.0.
    - `colors()` masks each colour to `0xFFFFFF`.
    - `with_color` makes the palette `Custom`, copying the current colours into `custom` first; an index above 4 changes nothing.
  - `AppearancePrefs::fruit: crate::fruit::FruitPrefs` (`#[serde(default)]`, with the doc comment "Appearance › Fruit design (`crate::fruit`). Off by default.")

- [ ] **Step 1: Write the failing tests** in `src/fruit/prefs_tests.rs`:
  - `defaults_are_off_solar_full_strength`: `FruitPrefs::default()` has `enabled == false`, `palette == Solar`, `colors() == [0xefe6ff, 0xffb8cf, 0xff2a6d, 0x4b4bd8, 0x110d22]`, `flare() == 1.0`, `grain() == 1.0`, `glow_from == Top`.
  - `every_preset_has_its_colours`: each `PRESETS` entry equals the five values in Global Constraints, and `with_palette(p).colors()` returns them.
  - `editing_a_colour_makes_the_palette_custom`: `FruitPrefs::default().with_palette(Aurora).with_color(2, 0x123456)` has palette `Custom` and colours `[0xd9fff2, 0x7af5c8, 0x123456, 0x3a5bd9, 0x07121c]`. `with_color(5, ..)` changes nothing.
  - `a_file_without_fruit_loads_fruit_off`: `serde_json::from_str::<AppearancePrefs>` of a JSON object holding only `"layout":"floating"` gives `fruit == FruitPrefs::default()` and layout Floating.
  - `hand_edited_values_are_clamped_or_defaulted`: JSON `{"fruit":{"enabled":true,"palette":"banana","flare_pct":900,"grain_pct":201,"glow_from":"sideways","custom":[4294967295,0,0,0,0]}}` loads with `enabled`, palette Solar, `flare() == 2.0`, `grain() == 2.0`, glow Top. With palette set to `Custom`, `colors()[0] == 0xFFFFFF`.
  - `prefs_round_trip`: serialise a non-default `FruitPrefs` and read it back equal.
- [ ] **Step 2: Run them and watch them fail.**
  Run: `cargo test --lib fruit::prefs`
  Expected: FAIL to compile (`fruit` not found).
- [ ] **Step 3: Implement `src/fruit/prefs.rs`, `src/fruit/mod.rs`, the `lib.rs` line and the `AppearancePrefs` field.** Wire the tests with `#[cfg(test)] #[path = "prefs_tests.rs"] mod tests;`.
- [ ] **Step 4: Run them and watch them pass.**
  Run: `cargo test --lib fruit::prefs` then `cargo test --lib settings::appearance`
  Expected: PASS, with the existing appearance tests still passing.
- [ ] **Step 5: Commit.** `git add src/fruit src/lib.rs src/settings/appearance.rs && git commit -m "Fruit design: prefs and palettes"`

### Task 2: The flare formula and its still raster (core)

**Files:**
- Create: `src/fruit/flare.rs`
- Create: `src/fruit/flare_tests.rs`

**Interfaces:**
- Consumes: `FruitPrefs::{colors, flare, grain}` and `GlowFrom` (Task 1), and `crate::wallpaper_raster::Raster { width, height, bgra }`. The raster is BGRA, 8 bits per channel, rows top to bottom, as `compose_fill` writes it.
- Produces:
  - `pub struct FlareSpec { pub colors: [u32; 5], pub flare_pct: u16, pub grain_pct: u16, pub glow_from: GlowFrom }`, deriving `Debug, Clone, Copy, PartialEq, Eq, Hash`, with `impl From<&FruitPrefs> for FlareSpec`.
  - `pub const FLARE_PERIOD_S: f32 = 60.0;`
  - `pub const STILL_T: f32 = 3.0;`
  - `pub const FIELD_DOWNSCALE: u32 = 4;`
  - `pub fn field(spec: &FlareSpec, uv: (f32, f32), aspect: f32, t: f32) -> Field` and `pub struct Field { pub d: f32, pub reach: f32 }`. `uv.1` is 0 at the edge the glow comes from.
  - `pub fn shade(spec: &FlareSpec, field: Field, scatter: f32, film: f32) -> [f32; 3]` takes two grain noises in 0..1 and returns sRGB in 0..1.
  - `pub fn raster(spec: &FlareSpec, width: u32, height: u32, t: f32) -> Raster`
  - `pub fn night(spec: &FlareSpec) -> u32` returns `colors[4]`.

The formula is the mockup's shader (`docs/superpowers/specs/2026-12-02-fruit-design-mockup.html`, the `fs` string), made periodic in `t`. Mix colours in sRGB, as the mockup does. `hash`, `noise` and `fbm` are the mockup's, ported to `f32`. `φ = 2π·t / FLARE_PERIOD_S`, `c(r) = (r·cos φ, r·sin φ)` and `x = uv.0`:

```text
arc    = 0.16 + 0.10·(1 − (2x − 1)²)
q      = (x·aspect·2.2, uv.1·0.8) + c(0.6)
warp   = fbm(q + (fbm(q·1.6 + c(0.4)), fbm(q·1.3 − c(0.3))))
streak = fbm((x·aspect·7.0 + warp·2.2, uv.1·1.1) + (0.25·cos φ, 1.15·sin φ))
b1     = (0.5 + 0.5·sin(5φ + 4x + 3·warp))⁶
b2     = (0.5 + 0.5·sin(3φ − 6.5x + 1.3 + 2·warp))⁹
reach  = flare · (0.06 + 0.30·streak² + 0.35·(b1 + b2)·streak²)
d      = (uv.1 − arc) / (0.55 + reach)
shade: s = d + (scatter − 0.5)·0.07·grain − reach·0.25
       colour = ramp(s) + (film − 0.5)·0.06·grain, clamped to 0..1
ramp(s): c0 → c1 over smoothstep(−0.10, 0.05) → c2 (0.04, 0.20) → c3 (0.20, 0.42) → c4 (0.42, 0.85)
```

`raster` evaluates `field` on a grid at `ceil(width / FIELD_DOWNSCALE)` x `ceil(height / FIELD_DOWNSCALE)` and interpolates `d` and `reach` bilinearly per pixel. The grid is laid out in uv space measured from the glow's edge, so Top and Bottom are exact mirrors. Per pixel it draws `scatter = hash(px, py)` and `film = hash(py·1.3, px·1.3 + t)`, then calls `shade`. Pixels are sampled at their centres: for `GlowFrom::Top`, `uv.1 = (y + 0.5) / height`; for `Bottom`, `uv.1 = 1 − (y + 0.5) / height`. Likewise `uv.0 = (x + 0.5) / width`, and `aspect = width / height`.

- [ ] **Step 1: Write the failing tests** in `src/fruit/flare_tests.rs`, with `spec = FlareSpec::from(&FruitPrefs::default())`:
  - `the_flare_repeats_every_period`: for three uv points, `field(spec, uv, 1.6, 7.0)` equals `field(spec, uv, 1.6, 7.0 + FLARE_PERIOD_S)` within `1e-4` on `d` and `reach`.
  - `the_glow_edge_is_sky_and_the_far_edge_is_night`: with `flare_pct: 0, grain_pct: 0`, `shade` at `field(spec, (0.5, 0.0), 1.6, STILL_T)` is within 2/255 of Sky `#efe6ff`, and at `(0.5, 1.0)` within 2/255 of Night `#110d22`.
  - `glow_from_bottom_mirrors_top`: with grain 0 (grain is per pixel), a 64x40 raster with `glow_from: Bottom` has row 0 within 1/255 of row 39 of the Top raster, and row 39 within 1/255 of its row 0.
  - `no_grain_means_neighbours_match`: with `grain_pct: 0`, horizontally adjacent pixels in a 256x160 raster differ by at most 3 per channel.
  - `raster_at_4k_has_the_full_size_and_finite_pixels`: `raster(spec, 7680, 4320, STILL_T)` has that width and height, and `bgra.len() == 7680·4320·4`. Its alpha bytes are all 255.
  - `the_raster_is_deterministic`: two `raster(spec, 300, 200, STILL_T)` calls are byte-equal.
- [ ] **Step 2: Run them and watch them fail.**
  Run: `cargo test --lib fruit::flare`
  Expected: FAIL to compile.
- [ ] **Step 3: Implement `src/fruit/flare.rs`** to the formula above. Use `.get()` or iterators for every slice access, since `indexing_slicing` is denied.
- [ ] **Step 4: Run them and watch them pass.**
  Run: `cargo test --lib fruit::flare --release`, then without `--release`.
  Expected: PASS. The 4K test exists to check size, not time. Note in the commit message how long it takes in debug.
- [ ] **Step 5: Commit.** `git add src/fruit && git commit -m "Fruit design: the flare formula and its still raster"`

### Task 3: One resolve, and the layout, glass and theme that follow it

**Files:**
- Create: `src/fruit/resolve.rs`
- Create: `src/fruit/resolve_tests.rs`
- Modify: `src/ui/chrome/mod.rs:95-101` (`QuillApp::look`)
- Modify: `src/ui/appearance/mod.rs:119-160` (`apply_appearance`: `night` and the `glass::set_choice` material)
- Modify: `src/ui/app_theme/mod.rs:289-` (`resolve_app_theme`: dark fallback)
- Create: `src/ui/appearance/fruit_tests.rs` (UI tests, `#[cfg(feature = "demo-capture")]`, modelled on `layout_tests.rs`)

**Interfaces:**
- Consumes: `FruitPrefs`, `FlareSpec` (Tasks 1 and 2), `LayoutStyle`, `glass::Material`.
- Produces:
  - `pub enum FruitOverride { Off, On }`, with `pub fn parse(&str) -> Option<Self>` and `pub fn from_env() -> Option<Self>`. The latter reads `QUILL_FRUIT` once through a `OnceLock`, as `LayoutStyle::demo_override` does.
  - `pub enum FruitLook { Off, On(FlareSpec) }`, with `pub fn is_on(self) -> bool`.
  - `pub fn resolve(prefs: &FruitPrefs, overridden: Option<FruitOverride>) -> FruitLook`. The override wins, else `prefs.enabled`.
  - `pub fn layout(stored: LayoutStyle, look: FruitLook) -> LayoutStyle` returns `Floating` when on and `stored` when off.
  - `pub fn material(stored: Material, look: FruitLook) -> Material` returns `Glass` when on and `stored` when off.
  - `pub fn forces_night(look: FruitLook) -> bool`
  - `QuillApp::fruit_look(&self) -> quill::fruit::FruitLook` (in `src/ui/fruit/mod.rs`, created here with only this method and the module doc; add the `mod fruit;` line to `src/ui/mod.rs`).

- [ ] **Step 1: Write the failing core tests** in `src/fruit/resolve_tests.rs`:
  - `the_switch_decides_unless_overridden`: rows for (enabled, override) → look: (false, None) → Off; (true, None) → On; (true, Some(Off)) → Off; (false, Some(On)) → On. The On spec equals `FlareSpec::from(&prefs)`.
  - `off_keeps_every_stored_choice`: `layout(Classic, Off) == Classic`, `layout(Floating, Off) == Floating`, `material(Solid, Off) == Solid`, `forces_night(Off) == false`.
  - `on_draws_floating_glass_at_night`: `layout(Classic, On(..)) == Floating`, `material(Solid, On(..)) == Glass`, `forces_night(On(..))`.
  - `override_parses_off_and_on_only`: `parse(" ON ") == Some(On)`, `parse("force") == None`.
- [ ] **Step 2: Run them and watch them fail.**
  Run: `cargo test --lib fruit::resolve`
  Expected: FAIL to compile.
- [ ] **Step 3: Implement `src/fruit/resolve.rs`.**
- [ ] **Step 4: Run them and watch them pass.**
  Run: `cargo test --lib fruit::resolve`
  Expected: PASS.
- [ ] **Step 5: Write the failing UI tests** in `src/ui/appearance/fruit_tests.rs`. Open the app like `layout_tests.rs::new_app`, with `quill::scratch::process_dir("quill-fruit-ui")`.
  - `fruit_on_draws_cards_glass_and_dark`: set `appearance.layout = Classic`, `material = Solid`, `theme = Light`, `auto_night = Off` through `set_appearance`, then set `fruit.enabled = true`. After `frames`:
    - the window's `Chrome` equals Floating's, as `layout_tests.rs::chrome` reads it, at width 1200
    - `crate::ui::glass::look(cx).is_glass()` holds, with `QUILL_GLASS` unset
    - `cx.theme().is_dark()` holds
    - the stored `appearance.layout`, `material` and `theme` are unchanged
  - `a_light_night_theme_falls_back_to_quill_dark`: with `night_theme` set to a light built-in theme and Fruit on, `cx.theme().is_dark()` holds, and `resolve_app_theme(true, cx).0 == ThemeId::default_night()`.
  - `high_contrast_wins_over_fruit`: with `theme = HighContrast` and Fruit on, `crate::ui::chat_theme::high_contrast()` stays true, and the third element (hc) of `preferences.appearance_applied` is `true`.
- [ ] **Step 6: Run them and watch them fail.**
  Run: `cargo test --features demo-capture --lib appearance::fruit_tests`
  Expected: FAIL. Chrome is Classic and the theme is light.
- [ ] **Step 7: Wire the three places:**
  - In `look()`, pass `quill::fruit::layout(self.appearance.layout, self.fruit_look())` instead of `self.appearance.layout`.
  - In `apply_appearance`, read `let look = self.fruit_look();` once at the top, then change `night` to `hc || quill::fruit::forces_night(look) || self.night_mode_now(cx)`, and pass `quill::fruit::material(self.appearance.material, look)` to `glass::set_choice`.
  - In `resolve_app_theme`, when `forces_night(self.fruit_look())` holds and the resolved palette isn't dark, return `ThemeId::default_night()`'s built-in palette with its accent. That happens after the editor and Omarchy branches, since the theme editor's preview still wins.
- [ ] **Step 8: Run all the tests and watch them pass.**
  Run: `cargo test --lib fruit` and `cargo test --features demo-capture --lib appearance`
  Expected: PASS, with `layout_tests` unchanged.
- [ ] **Step 9: Commit.** `git commit -am "Fruit design: one resolve; Floating, glass and dark follow it"`, after `git add` of the new files.

### Task 4: The flare as the window's wallpaper

**Files:**
- Modify: `src/ui/wallpaper.rs`:
  - add the `Wallpaper::Flare(quill::fruit::flare::FlareSpec)` variant
  - add its arms in `backdrop` (→ `flare::night(spec)`), in `rotates` (→ false) and in any other exhaustive `match`
  - in `chat_look`, when `self.fruit_look()` is `On(spec)`, return `ChatLook { wallpaper: Some(Wallpaper::Flare(spec)), dimming: 0, outgoing }` for every chat
- Modify: `src/ui/wallpaper_source.rs:206-282` (`Sources::render`): `Wallpaper::Flare(spec) => Some(whole(quill::fruit::flare::raster(spec, width, height, STILL_T)))`
- Modify: `src/ui/wallpaper_cache.rs:697` and `src/ui/appearance/layout_row.rs:144`, only where the compiler asks for an arm. A flare is colours alone: it is never incomplete, so `retry_time` treats it like `Fill`.
- Test: `src/ui/wallpaper.rs` (its `#[cfg(test)]` module) and `src/ui/appearance/fruit_tests.rs`

**Interfaces:**
- Consumes: `FlareSpec`, `flare::raster`, `flare::night`, `STILL_T` (Task 2), `QuillApp::fruit_look` (Task 3).
- Produces: `Wallpaper::Flare(FlareSpec)`, which later PRs replace with the moving flare (PR 3) and read for the brightness map (PR 4).

- [ ] **Step 1: Write the failing tests:**
  - In `wallpaper.rs`'s tests, `a_flare_is_colours_alone`: `Wallpaper::Flare(spec).backdrop() == 0x110d22` for Solar, and `with_stored_rotation` returns it unchanged.
  - In `wallpaper_source.rs`'s tests, `a_flare_renders_whole_at_the_area_size`: `Sources::default().render(&Wallpaper::Flare(spec), 320, 200)` is `Some(Rendered::Whole(..))`, with a 320x200 raster at x 0, y 0.
  - In `fruit_tests.rs`:
    - `fruit_replaces_every_chat_wallpaper`: with Fruit on, `app.chat_look(Some(id), cx).wallpaper` is `Some(Wallpaper::Flare(_))`, both for the demo's open chat and for `None`.
    - `turning_fruit_off_restores_the_window`: record `chrome`, `glass::look`, `cx.theme().is_dark()` and `chat_look(None).wallpaper`, then turn Fruit on, then off. All four equal the recorded values, and `own_appearance_prefs` equals the start apart from `fruit`.
    - `a_narrow_window_keeps_the_flare`: open at width 560 with Fruit on. Chrome is `CLASSIC` and `chat_look(None).wallpaper` is still a flare.
- [ ] **Step 2: Run them and watch them fail.**
  Run: `cargo test --features demo-capture --lib wallpaper` and `cargo test --features demo-capture --lib appearance::fruit_tests`
  Expected: FAIL to compile (no `Flare` variant).
- [ ] **Step 3: Implement the variant, the render arm and the `chat_look` branch.**
- [ ] **Step 4: Run them and watch them pass.**
  Run: same as step 2.
  Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -am "Fruit design: the still flare behind the whole window"`, after `git add` of anything new.

### Task 5: The Fruit design section in Settings › Appearance

**Files:**
- Create: `src/ui/fruit/settings_section.rs` (`appearance_fruit_section`)
- Create: `src/ui/fruit/sliders.rs` (`FruitSliders`, the two slider entities, built from and synced to prefs like `glass::tuner::TunerSliders`)
- Modify: `src/ui/fruit/mod.rs` (the `mod` lines)
- Modify: `src/ui/settings_state.rs:256,288` (field `fruit_sliders: super::fruit::sliders::FruitSliders`, `Default::default()`)
- Modify: `src/ui/settings_window/pages.rs:113`: a new `cards([self.appearance_fruit_section(cx)])` placed before the card that holds the scale, layout and glass rows
- Modify:
  - `src/ui/appearance/layout_row.rs`, `src/ui/glass/settings_row.rs` and the auto-night section: when `fruit_look().is_on()`, the control is disabled and the caption reads `Q_PREFS_FRUIT_MANAGES`
  - `src/settings_catalog/entries/appearance.rs`: `Entry::new("appearance.fruit_design", P, keys::Q_PREFS_FRUIT_DESIGN)` with keywords `["fruit", "flare", "gradient", "animated background", "glass", "grain"]`
- Modify: `lang/en/prefs.strings`, adding the strings below
- Test: `src/ui/appearance/fruit_tests.rs`

**Interfaces:**
- Consumes: `FruitPrefs::{with_palette, with_color}`, `PRESETS`, `GlowFrom` (Task 1), `Wallpaper::Flare` (Task 4) for the preview tiles, `QuillApp::set_appearance`, `QuillApp::setting_spot`.
- Produces: `QuillApp::appearance_fruit_section(&self, cx: &mut Context<Self>) -> AnyElement` and the debug selectors below, which the demos in Task 6 use.

Rows, top to bottom. The controls below the switch show only while `fruit.enabled` is on:

1. **Switch.** `Switch::new("appearance-fruit-design")`, labelled `Q_PREFS_FRUIT_DESIGN` with the caption `Q_PREFS_FRUIT_DESIGN_ABOUT`, like `appearance_glass_section`.
2. **Palette.** Five preset tiles, selector `fruit-palette-<name>` in lowercase, each a 44x44 still-flare thumbnail painted through the existing wallpaper preview path (`chat_look_preview` / `paint_wallpaper`) with that preset's `FlareSpec`. Below them, a sixth "Custom" tile shows the current custom colours. Choosing one goes through `with_palette`.
3. **Colours.** Five `ColorSelect` pickers (`gpui_kit::component::color_picker`, as `new_accent_picker.rs` uses), selectors `fruit-color-0` to `fruit-color-4`, labelled Sky, Blush, Flare, Pulse, Night. A change goes through `with_color`.
4. **Sliders.** Flare strength and Grain, 0 to 200 in steps of 5, shown as a percentage, selectors `fruit-flare` and `fruit-grain`.
5. **Glow from.** A two-option `RadioGroup` (as in `layout_row.rs`): Top, Bottom.

Strings, in `lang/en/prefs.strings`:

| Key | Text |
| --- | --- |
| `qll_prefs_fruit_design` | `Fruit design` |
| `qll_prefs_fruit_design_about` | `Glass over a living, grainy flare in colours you pick.` |
| `qll_prefs_fruit_palette` | `Palette` |
| `qll_prefs_fruit_custom` | `Custom` |
| `qll_prefs_fruit_sky` | `Sky` |
| `qll_prefs_fruit_blush` | `Blush` |
| `qll_prefs_fruit_flare_color` | `Flare` |
| `qll_prefs_fruit_pulse` | `Pulse` |
| `qll_prefs_fruit_night` | `Night` |
| `qll_prefs_fruit_strength` | `Flare strength` |
| `qll_prefs_fruit_grain` | `Grain` |
| `qll_prefs_fruit_glow_from` | `Glow from` |
| `qll_prefs_fruit_top` | `Top` |
| `qll_prefs_fruit_bottom` | `Bottom` |
| `qll_prefs_fruit_manages` | `Managed by Fruit design` |

Preset names (Solar, Aurora, Ember, Lagoon, Mono) get `qll_prefs_fruit_preset_<name>` keys with the names as text.

- [ ] **Step 1: Write the failing UI tests** in `fruit_tests.rs`, on the Appearance page (`Page::Appearance`, as `layout_tests.rs` opens it):
  - `the_switch_writes_the_pref`: clicking `appearance-fruit-design` makes `own_appearance_prefs().fruit.enabled` true and shows `fruit-palette-solar`. A second click hides it again.
  - `a_preset_sets_the_palette`: clicking `fruit-palette-ember` stores palette `Ember`.
  - `a_colour_edit_makes_it_custom`: setting `fruit-color-2` to `#123456` stores palette `Custom` with `colors()[2] == 0x123456`.
  - `layout_and_glass_say_fruit_manages_them`: with Fruit on, the layout tiles don't change the stored layout when clicked, and the glass caption (`appearance-glass-caption`) reads `Managed by Fruit design`.
  - `settings_search_finds_fruit`: the catalog search for "flare" returns `appearance.fruit_design`. Use the catalog's own test helper in `src/settings_catalog`.
- [ ] **Step 2: Run them and watch them fail.**
  Run: `cargo test --features demo-capture --lib appearance::fruit_tests`
  Expected: FAIL (selector not found).
- [ ] **Step 3: Implement the section, the sliders, the strings, the catalog entry and the managed captions.** Keep each new file under 400 lines, splitting the palette tiles into `src/ui/fruit/palette_tiles.rs` if the section grows past that.
- [ ] **Step 4: Run them and watch them pass.**
  Run: `cargo test --features demo-capture --lib appearance` and `cargo test --lib settings_catalog`
  Expected: PASS.
- [ ] **Step 5: Commit.** `git add src/ui/fruit lang/en/prefs.strings src/settings_catalog && git commit -am "Fruit design: the Settings section"`

### Task 6: Demos, the decision record and the checks

**Files:**
- Create: `src/ui/fruit/demo.rs` with `register_demos!` (pattern: `src/ui/glass_demo.rs:32`):
  - `ready-fruit`: the showcase chat (`sc::apply_ready_showcase`, `Scene::Hikers`) with `fruit.enabled = true` and Solar, at timing `(2500, 3500)`
  - `ready-fruit-settings`: the Appearance page scrolled to the Fruit section, with Fruit on
  - Both honour `QUILL_FRUIT=off` (Fruit off, for side-by-side captures).
- Create: `docs/decisions/fruit-design.md`, in the house style of `docs/decisions/glass-effects.md`:
  - what PR 1 adds
  - the one resolve and its rows
  - the theme override
  - the still flare as a wallpaper
  - the deviation (the brightness map moved to PR 4)
  - verification
  - not done (PRs 2 to 7 of the spec)
- Modify: `docs/decisions/floating-layout.md`, one line under "One choice, everything else derived": Fruit resolves the layout to Floating while it's on (link to fruit-design.md).

- [ ] **Step 1: Build the demo binary.**
  Run: `cargo build --features demo-capture --bin quill`
  Expected: builds. Offline demos need no TDLib.
- [ ] **Step 2: Capture each demo with Fruit on and off,** at 1200x800 in PowerShell:
  - `$env:QUILL_DEMO_CAPTURE="$PWD\target\fruit\ready-fruit.png"; $env:QUILL_DEMO_WINDOW_SIZE="1200x800"; .\target\debug\quill.exe --screenshot-demo ready-fruit "$PWD\target\fruit"`
  - then the same with `$env:QUILL_FRUIT="off"`, then `ready-fruit-settings`
  - Expected: the PNG and the `.quill-ready-<kind>` marker exist. The Fruit-on shot shows the flare behind the cards with a dark theme, and the Fruit-off shot matches a capture made on `main`.
  - If in-process capture doesn't work on Windows, write down what failed in the record's "Not done" and capture the window by hand instead.
- [ ] **Step 3: Compare the Fruit-off capture with one made on `main`.** Build `main` in a second worktree and capture the same demo there. Expected: no differing pixels except the clocks.
- [ ] **Step 4: Run the full test suite and the nine checks.**
  Run: `cargo test --lib` and `cargo test --features demo-capture --lib`, then each command in AGENTS.md's list (use `python` on Windows if `python3` is not on `PATH`).
  Expected: all pass, and `check-layout-style.py` reports nothing new.
- [ ] **Step 5: Write `docs/decisions/fruit-design.md`** with the captures' paths, the debug and release time of the 4K raster from Task 2, and what was and wasn't run, such as macOS and Linux.
- [ ] **Step 6: Commit.** `git add src/ui/fruit/demo.rs docs/decisions && git commit -m "Fruit design: demos and the decision record"`
