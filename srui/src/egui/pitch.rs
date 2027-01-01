// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! `[label] [note] [octave] [cents]`: a frequency as it is written, "G 4 +12 c"
//! (srsynth `gui/pitch_row.rs`, there for one parameter only).

use ::egui::{
    Align, Align2, ComboBox, CornerRadius, CursorIcon, FontId, RichText, Sense, TextStyle, Ui,
    Vec2, vec2,
};
use nice_plug::prelude::{FloatParam, Param, ParamSetter};
use srparams::ParamReader;
use srparams::nice::{NiceParam, NiceParamTable};

use super::gesture;
use super::label::{render_label_margin, render_label_with_margin};
use super::ordered_select::draw_reset_arrow;
use super::segmented::segment_grid;
use super::slot_style::CategoryWidgetStyles;
use crate::ui::pitch::{Pitch, PitchField, PitchScale, cents_text};
use crate::ui::view::{PitchPart, PitchView};
use crate::ui::{ParamRenderType, RenderableLabelMode, WidgetDimension};

/// Cents for a point of drag.
const DRAG_CENTS: f32 = 0.5;
/// The same with Shift held.
const DRAG_CENTS_FINE: f32 = 0.1;
/// Cents for a point of wheel: 2 for a notch of a common mouse.
const WHEEL_CENTS: f32 = 0.05;
/// Between the fields.
const GAP: f32 = 3.0;
/// Shares of the width: note, octave, cents.
const SHARES: [f32; 3] = [0.37, 0.25, 0.38];
/// The button that brings the cents back, in their width.
const RESET_W: f32 = 14.0;
/// Of a menu: around the text, and the arrow with the space before it.
const MENU_PADDING: f32 = 4.0;
const MENU_ICON_W: f32 = 9.0;
const MENU_ICON_GAP: f32 = 2.0;
/// Room for a menu of 12 choices without scrolling.
const MENU_HEIGHT: f32 = 340.0;
/// Of a row whose value is not its own.
const DIMMED_OPACITY: f32 = 0.6;
/// Nearer than this to the resting value the cents are there.
const REST_CENTS: f32 = 0.01;

/// Draws `view`; a part that is in a continuous parameter without its scale is
/// left empty.
///
/// - Note and octave: menus, or buttons on as many rows as they need with
///   [`ParamRenderType::Segmented`]. In a continuous parameter a note is exact,
///   and an octave keeps note and cents.
/// - Cents: drag (Shift: fine) or wheel. Double-click, or the button beside them:
///   the exact note, or the default of a parameter of its own.
/// - `width`, `label_mode` of the view: as in
///   [`render_switch_segmented`](super::segmented::render_switch_segmented).
pub fn render_pitch_view(
    ui: &mut Ui,
    table: &NiceParamTable,
    view: &PitchView,
    setter: &ParamSetter,
    width: f32,
    style: &CategoryWidgetStyles,
) {
    let text = &style.text;
    let m = &text.text_metrics;
    let parts = [&view.note, &view.octave, &view.cents];
    let names = parts.map(|part| part.as_ref().map(|p| table.name(p.param)));
    // Two rows can have the same parameter.
    let id = (
        &view.label,
        names,
        view.render == ParamRenderType::Segmented,
    );
    ui.push_id(id, |ui| {
        ui.horizontal(|ui| {
            if view.dimmed {
                ui.multiply_opacity(DIMMED_OPACITY);
            }
            let mut width = width;
            match view.label_mode {
                RenderableLabelMode::Left => render_label_with_margin(
                    ui,
                    &view.label,
                    Align::LEFT,
                    text.left_margin,
                    m.label_width,
                    m,
                    WidgetDimension::Regular,
                    text.label_color,
                ),
                RenderableLabelMode::Nospace => {
                    render_label_margin(ui, text.left_margin, WidgetDimension::Regular);
                    // The label, its padding and the space egui puts after it.
                    width += m.label_width + m.label_padding + ui.spacing().item_spacing.x;
                }
                _ => {}
            }
            ui.spacing_mut().item_spacing.x = GAP;
            let there = || parts.iter().zip(SHARES).filter(|(part, _)| part.is_some());
            let gaps = GAP * there().count().saturating_sub(1) as f32;
            let unit = (width - gaps) / there().map(|(_, share)| share).sum::<f32>();
            let [note_w, octave_w, cents_w] = SHARES.map(|share| share * unit);

            for (what, part, field, width) in [
                ("Note", &view.note, view.note_field(table), note_w),
                ("Octave", &view.octave, view.octave_field(table), octave_w),
            ] {
                match field {
                    Some(field) => {
                        if let Some(i) = choose(ui, what, &field, view.render, width, style) {
                            let target = field.choices[i].normalized;
                            match table.param(field.param) {
                                NiceParam::Enum(p) => gesture::write(p, setter, target),
                                NiceParam::Float(p) => gesture::write(p, setter, target),
                                // `Layout::resolve` gives no others.
                                _ => {}
                            }
                            ui.ctx().request_repaint();
                        }
                    }
                    None if part.is_some() => {
                        ui.allocate_space(vec2(width, style.switch.single_metrics.height));
                    }
                    None => {}
                }
            }
            if let Some(part) = &view.cents
                && let NiceParam::Float(param) = table.param(part.param)
            {
                cents_field(ui, param, part, cents_w, setter, style);
            }
        });
    });
}

/// The index of the choice made in this frame.
fn choose(
    ui: &mut Ui,
    what: &str,
    field: &PitchField,
    render: ParamRenderType,
    width: f32,
    style: &CategoryWidgetStyles,
) -> Option<usize> {
    if render == ParamRenderType::Segmented {
        let texts: Vec<&str> = field.choices.iter().map(|c| c.text.as_str()).collect();
        let hint = |i: usize| format!("{what}: {}", texts[i]);
        return segment_grid(ui, &texts, hint, field.current, true, width, &style.switch).1;
    }
    let size = style.text.combo_font_size;
    let room = width - 2.0 * MENU_PADDING - MENU_ICON_W - MENU_ICON_GAP;
    let fits = |text: &str| {
        let font = FontId::new(
            size,
            ui.style().text_styles[&TextStyle::Button].family.clone(),
        );
        let color = style.text.value_color;
        let text = ui.painter().layout_no_wrap(text.to_string(), font, color);
        text.size().x <= room
    };
    let shown = field
        .shown()
        .map_or("", |c| if fits(&c.text) { &c.text } else { &c.short });
    let mut chosen = None;
    ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = MENU_PADDING;
        ui.spacing_mut().icon_width = MENU_ICON_W;
        ui.spacing_mut().icon_spacing = MENU_ICON_GAP;
        // The number of choices is part of the id: egui keeps the height of the
        // popup per id, and a list that grows would stay cut.
        ComboBox::from_id_salt((what, field.choices.len()))
            .selected_text(RichText::new(shown).size(size))
            .width(width)
            .height(MENU_HEIGHT)
            .truncate()
            .show_ui(ui, |ui| {
                for (i, choice) in field.choices.iter().enumerate() {
                    let text = RichText::new(&choice.text).size(size);
                    if ui
                        .selectable_label(field.current == Some(i), text)
                        .clicked()
                    {
                        chosen = Some(i);
                    }
                }
            })
            .response
            .on_hover_text_at_pointer(what);
    });
    chosen
}

/// The cents of a pitch, or a parameter that holds nothing else.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cents {
    Of(Pitch, PitchScale),
    Own {
        cents: f32,
        low: f32,
        high: f32,
        default: f32,
    },
}

impl Cents {
    fn new(param: &FloatParam, scale: Option<PitchScale>) -> Self {
        let now = param.unmodulated_normalized_value();
        match scale {
            Some(scale) => Self::Of(scale.pitch(now), scale),
            None => Self::Own {
                cents: param.preview_plain(now),
                low: param.preview_plain(0.0),
                high: param.preview_plain(1.0),
                default: param.default_plain_value(),
            },
        }
    }

    fn value(self) -> f32 {
        match self {
            Self::Of(pitch, _) => pitch.cents,
            Self::Own { cents, .. } => cents,
        }
    }

    fn moved(mut self, delta: f32) -> Self {
        match &mut self {
            Self::Of(pitch, _) => *pitch = pitch.moved(delta),
            Self::Own {
                cents, low, high, ..
            } => *cents = (*cents + delta).clamp(*low, *high),
        }
        self
    }

    fn at_rest(mut self) -> Self {
        match &mut self {
            Self::Of(pitch, _) => *pitch = pitch.exact(),
            Self::Own { cents, default, .. } => *cents = *default,
        }
        self
    }

    fn is_at_rest(self) -> bool {
        (self.value() - self.at_rest().value()).abs() < REST_CENTS
    }

    fn normalized(self, param: &FloatParam) -> f32 {
        match self {
            Self::Of(pitch, scale) => scale.normalized(pitch).clamp(0.0, 1.0),
            Self::Own { cents, .. } => param.preview_normalized(cents),
        }
    }
}

/// The cents, dragged as one gesture of the host.
fn cents_field(
    ui: &mut Ui,
    param: &FloatParam,
    part: &PitchPart,
    width: f32,
    setter: &ParamSetter,
    style: &CategoryWidgetStyles,
) {
    let text = &style.text;
    let now = Cents::new(param, part.scale);
    let size = Vec2::new(width, style.switch.single_metrics.height);
    let (field, whole) = ui.allocate_exact_size(size, Sense::hover());
    let (rect, reset_rect) = field.split_left_right_at_x(field.right() - RESET_W);
    let response = ui.interact(rect, whole.id.with("cents"), Sense::click_and_drag());
    // Always there, so that the value does not move; it acts only when it is seen.
    let reset = ui.interact(reset_rect, whole.id.with("reset"), Sense::click());
    let id = response.id.with("dragged");

    if response.drag_started() {
        setter.begin_set_parameter(param);
        ui.data_mut(|d| d.insert_temp(id, now));
    }
    // From the cents reached by the drag and not from the parameter: a host may
    // give it back later, and the drag stays on its note.
    let mut shown = now;
    if let Some(reached) = ui.data(|d| d.get_temp::<Cents>(id)) {
        let fine = ui.input(|i| i.modifiers.shift);
        let delta = response.drag_delta().x - response.drag_delta().y;
        shown = reached.moved(delta * if fine { DRAG_CENTS_FINE } else { DRAG_CENTS });
        if shown != reached {
            setter.set_parameter_normalized(param, shown.normalized(param));
            ui.data_mut(|d| d.insert_temp(id, shown));
        }
        if response.drag_stopped() {
            setter.end_set_parameter(param);
            ui.data_mut(|d| d.remove::<Cents>(id));
        }
    } else {
        let mut target = None;
        if response.double_clicked() || (reset.clicked() && !now.is_at_rest()) {
            target = Some(now.at_rest());
        } else if response.hovered() {
            // Taken from the scroll area of the slot. With Shift egui turns the
            // wheel into a horizontal scroll.
            let points = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta));
            if points.x + points.y != 0.0 {
                target = Some(now.moved((points.x + points.y) * WHEEL_CENTS));
            }
        }
        if let Some(target) = target {
            gesture::write(param, setter, target.normalized(param));
            shown = target;
        }
    }

    let fill = ui.style().interact(&response).weak_bg_fill;
    ui.painter().rect_filled(field, CornerRadius::same(3), fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        cents_text(shown.value()),
        FontId::proportional(text.combo_font_size),
        text.value_color,
    );
    let rest = match now {
        Cents::Of(..) => "exact note",
        Cents::Own { .. } => "default",
    };
    response
        .on_hover_cursor(CursorIcon::ResizeHorizontal)
        .on_hover_text_at_pointer(format!(
            "Cents\n\nDrag or wheel: adjust\nShift: fine\nDouble-click: {rest}"
        ));
    if !shown.is_at_rest() {
        let color = if reset.hovered() {
            text.value_color
        } else {
            text.label_color
        };
        draw_reset_arrow(ui.painter(), reset_rect, color);
        reset.on_hover_text_at_pointer(format!("Cents: {rest}"));
    }
}
