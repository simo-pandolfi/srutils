# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/).
Development tags are pre-release tags `v0.1.0-dev.N`.

## Unreleased

### Changed

- `srui` follows the structure of srsynth's GUI (plan 03, D23-A): `Theme` → `SlotColors`, `SlotLayout`,
  `SlotMetrics` → `SlotStyle` → one `SliderStyle` and `SwitchStyle` per `ThemeRole`. Replaces `WidgetStyles`,
  `metrics` and `style`. Colors and sizes of the slider and of the switch are unchanged.
- The theme has two color roles, `Main` and `Modulation` (D24-B, srsynth's audio and mod patch palettes), the slot
  frame, sub-section and header colors, and the disabled colors of the slider.
- Widgets renamed as in srsynth and drawing their own label: `render_slider_horizontal` (with
  `render_slider_horizontal_core` for the slider alone), `render_switch_double`; `render_bool_switch` for a plain
  `bool`. `RenderableLabelMode::Hidden` leaves the label to the caller. A double-click on the switch now only resets
  it to the default (before, it also toggled it).
- `srui::ui`: `RenderableLabelMode` and `WidgetDimension`, independent of egui.

### Added

- `srparams` (plan 03, step 3): `ParamKey` (module, index, name) and its id convention (D27-C): `module.name` for a
  single-instance module (index 0), `module[i].name` with `i` from 1 otherwise; `ParamKey::array_position` (index
  minus one). `convention::check_ids` (convention, duplicates, 31-bit hash collisions, with a copy of nice-plug's
  `hash_param_id`). `ParamTable` with dense `ParamRef`s. `ParamReader` and `ParamWriter` (D29-A: `begin`,
  `set_normalized`, `end`, plus `set_once`). `nice::NiceParamTable`, the adapter over nice-plug's `param_map()` and
  `ParamSetter`.
- `srui`, moved without changes from the workspace of DIY 1978 Drums (srdrums, end of its plan 02): Oklch themes,
  light and dark, derived from one accent hue (`srui::egui::{color, theme}`); widget metrics and styles
  (`metrics`, `style`); horizontal slider and two-state switch for any nice-plug parameter (`slider`, `switch`),
  adapted from srsynth, with every value written inside a `begin_set_parameter` / `end_set_parameter` pair; gesture
  tests with egui driven by simulated input (`srui/tests/gestures.rs`); example `dump_colors`.
