# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/).
Development tags are pre-release tags `v0.1.0-dev.N`.

## Unreleased

### Changed

- Terminal: a label takes the free columns of its row, no more always 8 (5 beside a knob); rows one below the other stay
  in line if they can. A horizontal slider in a narrow slot has a longer bar and no value: it is in the title of the
  slot when it is in focus. `render_row`, `render_value`, `render_multi_select`, `render_ordered_select` and
  `render_pitch` take the width of the label.
- Terminal: a modulation patch (`role = "Modulation"` with `enable`) has no square, its colors tell whether it is on
  (`TuiStyle::modulation`, `modulation_off`). A `DoubleSwitch` between Off and On has no texts: `[□  ]`, `[  ■]`; one
  between two other values shows only the current one where both do not fit. Horizontal sliders are longer in narrow slots.
- `srui::ui::edit::edit` takes the view and the `Focus`, no more the `FocusItem`; `FocusItem` has `parts`; `Edit` has
  `Earlier` and `Later`. `srui::tui::widget`: `render_multi_select`, `render_ordered_select` and `render_pitch` take
  where the focus is (`RowFocus`).
- A custom slot that fills its height no longer scrolls by the 2 points of its margin (`srui::egui::view`).
- Knobs: a value wider than the cell stays inside the slot, it was cut at the edge.
- The repository is public. README: the current development tag, no instructions for a private repository;
  new description of `srui`.
- Compact rows of `render_text_number`: the `−` and `+` buttons are in line with the value.
- Sliders drag with the left button only: the right one is for the enable parameter. The drag is in one place for every
  widget; `srui::egui::slider::drag_travel` is no longer public.
- `render_param`: the fill starts at the default value for a float or an integer whose range goes from negative to
  positive values (srsynth's rule); before, always at the left end.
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

- `srmidi`: `[shift]` in the map, a pad or a pedal that is the Shift of the controllers: while it is held a knob moves
  its parameter by a tenth of its turn (`CcShift`).
- `Focus::next_part` and `prev_part`, and their keys `list_next` and `list_prev` (horizontal arrows): inside a list the
  choices are side by side. `list_earlier` and `list_later` are Alt with the same arrows, no more PageUp and PageDown.
- The keys (`srui::ui::edit`) skip the choices that are not shown (`ParamView::hidden_choices`), as the pointer does.
- `srui::tui::keys`: the keys of the commands from a TOML file, with one or more keys for each command. `KeyMap` has those
  that every project has (`Command`), a project adds its own, and the user's file changes them; what is wrong there is
  reported and the rest is used.
- Lists and frequencies from the keyboard: `MultiSelect`, `OrderedSelect` and `Pitch` are stops of the `Focus`. It goes
  inside with `Edit::Toggle`, moves among their buttons or fields, and comes back with `Focus::leave`. In an ordered list
  the cursor follows the choice; what was just written is shown before the host gives it back.
- Layout files: `choice_tables`, texts of choices with a name, shared by several parameters:
  `"vco.note" = "notes"` in `choice_labels` or `choice_hints` instead of a table. `Layout::choice_label` and
  `choice_hint` find the text of a choice, for what a project draws by itself. **Breaking**: the values of
  `ChoiceTexts` are `ChoiceSource`; the files written before do not change.
- `type = "MultiSelect"` in a layout file: several bools as adjacent buttons, each turned on and off by itself. With
  `value` the color of a button that is on says how much it is heard, `Reading::levels`. `render_multi_select` in egui;
  a terminal only shows it. `SegmentedSwitchTheme`: the colors of a level. `color::oklch_mix`.
- `type = "OrderedSelect"` in a layout file: choices in an order that the user changes, one parameter for each place. A
  click turns a choice off or on at the end, a drag moves it, `↺` gives the default order; the parameters are written on
  release. `value` as in `MultiSelect`. `render_ordered_select` in egui; a terminal only shows it. `srui::ui::order`:
  the rules, without a toolkit.
- `type = "Pitch"` in a layout file: a frequency as note, octave and cents, each part in a parameter of its own or all in
  a continuous one whose scale the project writes (`View::pitches_mut`, `PitchScale`). Note and octave are menus or
  segments. `render_pitch_view` in egui; a terminal only shows it. `srui::ui::pitch`: the same without a toolkit.
- `render_segment_button`: a button that looks like a segment, for what is not a parameter.
- Read-only values, computed by the program: `srui::ui::value::Reading`, a text, levels with their peak and a status
  (normal, warning, critical). In a layout file `type = "Value"`, drawn as `Text`, `Led` or `Meter`, also beside a knob,
  and `value` in a `SubSection`, a light in the title. `View::read` gives the readings before drawing, in egui and in a
  terminal. `srui::egui::value`: the same outside a slot. `Theme::status`: the three colors.
- `ParamView::hidden_choices`: choices that segments and lists do not show, written by the project, in egui and in a
  terminal. The host keeps them all. `View::params_mut`: the parameters of a view, to write this and `value_text`.
- `ParamView::value_text`: the text of a value written by the project, in egui and in a terminal. The host keeps the
  one of the parameter.
- Layout files (srsynth plan 04, D20): `choice_labels` and `choice_hints`, the texts of the choices of a parameter and
  what the pointer says of them, by its id, with or without the instance number; `role = "Modulation"` on a `Param`, its
  color role. `ParamView` has `choices` and `role`; `LayoutIssue` reports the texts of choices that do not exist.
  `ThemeRole` is in `srui::ui`; `srui::egui::theme::ThemeRole` still works.
- `srmidi::ports` (plan 03, D44, C1; feature `ports`, midir 0.11): all the MIDI inputs of the computer at once, each
  with its name; `srmidi::Message` reads their notes and control changes.
- `srmidi` (plan 03, D44-C): control changes to parameters by key, from a TOML file, with soft takeover. The source of
  the messages is up to the program; it does not depend on nice-plug.
- Views in a terminal (plan 03, step 8a; `srui::tui`, feature `tui`, with ratatui 0.30): slots, sections, knobs, sliders,
  switches, segments and text from the same layout files as egui, values read through `ParamReader`. The project draws
  its custom items with `CustomItems`.
- `srui::ui::edit`: what a key does to the parameter in focus (step, next choice, default), inside a host gesture;
  `srui::ui::short_value`, the rounding of the values, shared by egui and the terminal.
- Screenshots in the tests of `srui` with `egui_kittest` (plan 03, step 4c, D43-B): colors and margins by value, every
  widget against reference pictures in the two themes.
- Sub-sections side by side (plan 03, step 6): `beside = true` puts a `SubSection` of the layout at the right of the one
  before it, `width_units` gives its share of the row. `Item::SubSection` holds a `SubSection`; `Section` has `beside`
  and `width_units`.
- Segments on several rows (plan 03, step 6; `srui::egui::segmented::render_segment_grid`): the values given, such as
  only those with a name, as buttons of the same width, as many per row as the widest text allows.
- A whole view with egui (plan 03, step 5b; `srui::egui::view::render_view`), from srsynth: slots with title bar and
  scroll area, titled sections, rows of knobs and vertical sliders, smaller widgets stacked beside them; custom slots
  and items are drawn by the project. `srui::egui::param::render_param_view` draws a parameter of a view with its
  label.
- Slots on a grid (plan 03, step 5b; `srui::egui::grid::slot_rects`), from srsynth: rows with weights, slots of
  different rows on the same columns. `SlotMetrics` has the cells of knobs and vertical sliders, the metrics of the
  grid (`GridMetrics`), and gives `srui::ui::flow::pack` its measures in points.
- Rules of a slot common to every toolkit (plan 03, step 5a, D4-B), from srsynth. `srui::ui::flow`: `sections`, and
  `pack`, which puts the items on rows with the measures of the toolkit (`FlowMetrics`, points or terminal columns).
  `srui::ui::focus::Focus`: the parameter the keyboard acts on.
- Layout files (plan 03, step 5a, D4-B, D5-A, D38-A). `srui::ui::layout`: slots and views in TOML, parameters written
  with their id, custom slots and items drawn by the project; `Layout::load`, the default of the program with an
  optional file of the user, without globals or panics. `srui::ui::view`: `Layout::resolve`, a view tied to the
  parameters, which holds handles and not values; `Layout::check`, what a layout asks for and the plugin does not
  have, for the tests of the projects. srui depends on serde and toml.
- `srparams`: `ParamReader::find` and `ParamReader::kind` (`ParamKind`).
- Segmented switch (plan 03, step 4b; `srui::egui::segmented::render_switch_segmented`) and
  `ParamRenderType::Segmented`: the values of a stepped parameter, or a part of them, as adjacent buttons. Themes:
  `SegmentedSwitchTheme`.
- Knob (plan 03, step 4b; `srui::egui::knob`), in three sizes, with or without an enable parameter (the LED at its
  center), and `ParamRenderType::{KnobSmall, KnobMedium, KnobLarge}`. From srsynth, with the gesture opened before the
  first value of a drag. Themes: `KnobTheme`, one per role.
- Vertical slider (plan 03, step 4b; `srui::egui::slider_vertical`), with or without an enable parameter, and
  `ParamRenderType::SliderVertical`.
- Enable parameters (plan 03, step 4b): `render_slider_horizontal_with_bool`, switched by a right click and grey while
  off; `render_text_number_with_bool`, with the on/off button in the row; `render_param_with_bool`, by key.
  `srui-testkit`: `Driver::right_click`, `Driver::drag_with`.
- On/off button and LED switch (plan 03, step 4b; `srui::egui::switch::{render_switch_single, render_switch_led}`,
  `srui::egui::led::draw_led`), from srsynth; a double-click only resets. `ParamRenderType::SingleSwitch`, the LED as
  in srsynth. Themes: `LedTheme`, `SingleSwitchTheme`.
- Text widgets (plan 03, step 4b, D37-C; `srui::egui::text`): `render_text_number`, the value with `−` and `+`, wheel
  and double-click, for floats and integers; `render_choice_list`, a combo box for enums and bools, with the texts of
  `param_choices` or others. `ParamRenderType::Text`, now the default (D33-A), and `TextParamStyle`. From srsynth,
  with the wheel inside gestures and the double-click on the value working. `srui-testkit`: `Driver::double_click`,
  `Driver::scroll`, `Driver::modifiers`.
- `srui-testkit` (plan 03, D36-B): the bench of srui's gesture tests as a crate for `[dev-dependencies]`, usable by the
  projects too: `Driver` (egui with simulated time and mouse), `Recorder` (a `GuiContext` that applies the values and
  records the calls), `violations`, `click_then_drag`. The tests of srui use it instead of their two copies.
- `srui::egui::param::render_param` (plan 03, D32-A, D33-A): a parameter of a `NiceParamTable` drawn by key with
  the widget of its `ParamRenderType` (`DoubleSwitch`, `SliderHorizontal`: srsynth's names, `#[non_exhaustive]`, no
  default until `Text`), for any nice-plug type, without `unsafe` for the caller. `srui::ui::ParamItem`, a layout
  item written in the code (key and render type). srui depends on srparams.
- `srparams`: `ParamReader::is_hidden`; `NiceParamTable::param`, the parameter with its nice-plug type
  (`NiceParam`), borrowed from the table.
- `#[derive(SrParams)]` (crate `srparams-derive`, re-exported by `srparams` with the feature `derive`, on by
  default; plan 03, D34-C, D35-A): nice-plug parameters whose ids come from the code. A module struct (its fields are
  parameters) and a root struct with `#[srparams(root)]` (its fields are modules, `M` or `[M; N]`) give
  nice-plug's `Params` with ids `module.name` / `module[i].name` and groups from `group = "..."` /
  `groups = [...]`; `name = "..."` and `skip` on fields. Generated constants: `ParamName<M>` per parameter,
  `ModuleKey<M>` or `ModuleArray<M>` per module. `StaticKey`, a key of static parts checked in `const`; a wrong
  name, instance or module in a constant key is a compile error. `param_id`, the id of (module, index, name).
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
