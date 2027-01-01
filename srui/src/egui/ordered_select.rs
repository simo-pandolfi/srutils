// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Choices in an order of their own, as adjacent buttons to drag (the idea of
//! srsynth's `ordered_group_widget.rs`, where a click goes through the values of
//! one place).

use std::f32::consts::TAU;

use ::egui::{
    Align, Color32, CursorIcon, Id, Painter, PointerButton, Rect, Response, Sense, Shape, Stroke,
    Ui, Vec2,
};
use nice_plug::prelude::{Param, ParamSetter};

use super::gesture;
use super::label::{render_label_margin, render_label_with_margin};
use super::segmented::{SegmentState, draw_button, draw_segment};
use super::slot_style::SwitchStyle;
use super::text::{choice_normalized, current_choice};
use crate::ui::order::Order;
use crate::ui::value::Level;
use crate::ui::view::ChoiceView;
use crate::ui::{RenderableLabelMode, WidgetDimension};

/// Seconds that a button takes to go to its new place.
const MOVE_TIME: f32 = 0.12;

/// Seconds to wait for the host to give back what was written.
const WRITE_TIMEOUT: f64 = 0.5;

/// Width of the button that resets, of its height.
const RESET_ASPECT: f32 = 1.0;

/// What was written and the parameters do not have yet. A host gives the values
/// back with its next blocks of audio, maybe some before the others: until then
/// the buttons would go back and forth.
#[derive(Clone)]
struct Written {
    places: Vec<usize>,
    /// Time of egui.
    until: f64,
}

/// `[label] [a][b][c][↺]`: the choices that are on in their order, then those
/// that are off.
///
/// - `params`: one for each place, with the same choices; the first choice means
///   an empty place. See [`Order`].
/// - `choices`: the texts of every choice, that of the empty place too, which is
///   not shown. They are not shortened: they must fit.
/// - `levels`: how much each choice that is on is heard, from the first after the
///   empty one, wherever it is in the order; without one, the color of an
///   ordinary selection.
/// - `widget_width`, `label_mode`: as in
///   [`render_switch_segmented`](super::segmented::render_switch_segmented).
/// - Click: off, or on after the last one. Drag: the others make room; one that
///   is off turns on among those that are on. `↺`: the default order.
/// - The parameters are written when the button is released, only those that
///   change.
///
/// Returns the response of the row, marked changed when a value was written.
#[allow(clippy::too_many_arguments)]
pub fn render_ordered_select<P: Param>(
    ui: &mut Ui,
    label: &str,
    params: &[&P],
    choices: &[ChoiceView],
    levels: Option<&[Level]>,
    setter: &ParamSetter,
    label_mode: RenderableLabelMode,
    widget_width: f32,
    style: &SwitchStyle,
    dimension: WidgetDimension,
) -> Response {
    let text = &style.text_metrics;
    let mut changed = false;
    let mut row = ui
        .horizontal(|ui| {
            let mut width = widget_width;
            match label_mode {
                RenderableLabelMode::Left => render_label_with_margin(
                    ui,
                    label,
                    Align::LEFT,
                    style.left_margin,
                    text.label_width,
                    text,
                    dimension,
                    style.label_color,
                ),
                RenderableLabelMode::Nospace => {
                    render_label_margin(ui, style.left_margin, dimension);
                    // The label, its padding and the space egui puts after it.
                    width += text.label_width + text.label_padding + ui.spacing().item_spacing.x;
                }
                _ => {}
            }
            changed = buttons(ui, params, choices, levels, setter, width, style);
        })
        .response;
    if changed {
        row.mark_changed();
        // Where egui repaints only on demand, the new value is drawn at once.
        ui.ctx().request_repaint();
    }
    row
}

/// Returns whether something was written.
fn buttons<P: Param>(
    ui: &mut Ui,
    params: &[&P],
    choices: &[ChoiceView],
    levels: Option<&[Level]>,
    setter: &ParamSetter,
    width: f32,
    style: &SwitchStyle,
) -> bool {
    let m = &style.single_metrics;
    let (area, whole) = ui.allocate_exact_size(Vec2::new(width, m.height), Sense::hover());
    let id = whole.id;
    let n = choices.len().saturating_sub(1);
    if n == 0 {
        return false;
    }
    let reset_width = m.height * RESET_ASPECT;
    let pitch = (width - reset_width) / n as f32;
    let size = Vec2::new(pitch - m.item_spacing, m.height);
    let at = |position: f32| Rect::from_min_size(area.min + Vec2::new(position * pitch, 0.0), size);

    let places = shown_places(ui, id, params);
    let order = Order::new(&places, choices.len());
    // The pointer first, then the drawing: the button that is dragged says where
    // the others are.
    let mut new = None;
    let mut dragged = None;
    let mut responses = Vec::with_capacity(n);
    for (i, &choice) in order.items().iter().enumerate() {
        let id = id.with(choice);
        let response = ui.interact(at(i as f32), id, Sense::click_and_drag());
        if response.clicked() {
            new = Some(order.toggled(choice));
        }
        if let Some(position) = dragged_position(ui, &response, i, n, pitch) {
            let moved = order.moved(choice, position.round() as usize);
            if response.drag_stopped() {
                new = Some(moved.clone());
            }
            dragged = Some((choice, position, moved));
        }
        responses.push((choice, response));
    }

    let (held, shown) = match &dragged {
        Some((choice, position, moved)) => (Some((*choice, *position)), moved),
        None => (None, new.as_ref().unwrap_or(&order)),
    };
    let mut drawn: Vec<_> = responses
        .into_iter()
        .map(|(choice, response)| {
            let place = shown.items().iter().position(|c| *c == choice);
            let place = place.unwrap_or_default() as f32;
            let (position, time) = match held {
                Some((c, position)) if c == choice => (position, 0.0),
                _ => (place, MOVE_TIME),
            };
            let id = response.id.with("move");
            let position = ui.ctx().animate_value_with_time(id, position, time);
            let far = match held {
                Some((c, _)) if c == choice => f32::INFINITY,
                _ => (position - place).abs(),
            };
            (choice, response, position, far)
        })
        .collect();
    // The dragged one last, over the others, and before it those that go farther.
    drawn.sort_by(|a, b| a.3.total_cmp(&b.3));
    for (choice, response, position, _) in drawn {
        let on = shown.is_on(choice);
        let state = match levels.and_then(|l| l.get(choice - 1)) {
            _ if !on => SegmentState::Off,
            None => SegmentState::On,
            Some(level) => SegmentState::Level(level.level),
        };
        let ChoiceView { text, hint } = &choices[choice];
        let hovered = match held {
            Some((c, _)) => c == choice,
            None => response.hovered(),
        };
        draw_segment(ui.painter(), at(position), text, state, hovered, style);
        if held.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else {
            let hint = hint.as_ref().map(|h| format!("\n{h}")).unwrap_or_default();
            response.on_hover_text_at_pointer(format!(
                "{text}: {}{hint}\n\nClick: on / off\nDrag: change the order",
                if on { "on" } else { "off" },
            ));
        }
    }

    let rect = Rect::from_min_max(area.right_top() - Vec2::new(reset_width, 0.0), area.max);
    let reset = ui.interact(rect, id.with("reset"), Sense::click());
    let state = SegmentState::Off;
    let color = draw_button(ui.painter(), rect, state, reset.hovered(), style);
    draw_reset_arrow(ui.painter(), rect, color);
    let target = if reset.clicked() {
        let steps = steps(params);
        let default = |p: &&P| (p.default_normalized_value() * steps as f32).round() as usize;
        Some(params.iter().map(default).collect())
    } else {
        // A move that changes nothing does not write, not even the holes.
        new.filter(|new| *new != order).map(|new| new.places())
    };
    reset.on_hover_text_at_pointer("Default order");
    target.is_some_and(|target| write(ui, id, params, &places, target, setter))
}

/// `↺`, which not every font has: three quarters of a circle, open at the top
/// left, with the head of the arrow there.
pub(super) fn draw_reset_arrow(painter: &Painter, rect: Rect, color: Color32) {
    let (center, radius) = (rect.center(), 0.25 * rect.height());
    let stroke = Stroke::new(0.3 * radius, color);
    let at = |turns: f32| center + radius * Vec2::angled(turns * TAU);
    // From the top, clockwise, to the left.
    let arc = (0..=18).map(|i| at(-0.25 + 0.75 * i as f32 / 18.0));
    painter.add(Shape::line(arc.collect(), stroke));
    let (tip, half) = (at(-0.25), 0.65 * radius);
    let head = [
        tip + Vec2::new(-1.2 * half, 0.0),
        tip + Vec2::new(0.2 * half, -half),
        tip + Vec2::new(0.2 * half, half),
    ];
    painter.add(Shape::convex_polygon(head.to_vec(), color, Stroke::NONE));
}

/// Where the button `i` of `n` is while it is dragged, and when it is released:
/// a position between the others. `None` if it is not dragged.
fn dragged_position(ui: &Ui, response: &Response, i: usize, n: usize, pitch: f32) -> Option<f32> {
    let primary = PointerButton::Primary;
    let id = response.id.with("origin");
    let (origin, now) = ui.input(|i| (i.pointer.press_origin(), i.pointer.latest_pos()));
    if response.drag_started_by(primary)
        && let Some(origin) = origin
    {
        ui.data_mut(|d| d.insert_temp(id, origin.x));
    }
    if !response.dragged_by(primary) && !response.drag_stopped_by(primary) {
        return None;
    }
    let origin: f32 = ui.data(|d| d.get_temp(id))?;
    let last = (n - 1) as f32;
    let position = i as f32 + (now?.x - origin) / pitch;
    Some(position.clamp(0.0, last))
}

fn steps<P: Param>(params: &[&P]) -> usize {
    params.first().and_then(|p| p.step_count()).unwrap_or(0)
}

/// The choice of each parameter, or what was just written to them.
fn shown_places<P: Param>(ui: &Ui, id: Id, params: &[&P]) -> Vec<usize> {
    let places: Vec<usize> = params.iter().map(|p| current_choice(*p)).collect();
    let Some(written) = ui.data(|d| d.get_temp::<Written>(id)) else {
        return places;
    };
    if written.places == places || ui.input(|i| i.time) > written.until {
        ui.data_mut(|d| d.remove::<Written>(id));
        return places;
    }
    ui.ctx().request_repaint();
    written.places
}

/// Writes the parameters that change from `shown` to `target`. `shown` and not
/// their values, which may still be on their way.
fn write<P: Param>(
    ui: &Ui,
    id: Id,
    params: &[&P],
    shown: &[usize],
    target: Vec<usize>,
    setter: &ParamSetter,
) -> bool {
    let steps = steps(params);
    let mut changed = false;
    for ((param, old), new) in params.iter().zip(shown).zip(&target) {
        if old != new {
            gesture::write(*param, setter, choice_normalized(*new, steps));
            changed = true;
        }
    }
    if changed {
        let until = ui.input(|i| i.time) + WRITE_TIMEOUT;
        let places = target;
        ui.data_mut(|d| d.insert_temp(id, Written { places, until }));
    }
    changed
}
