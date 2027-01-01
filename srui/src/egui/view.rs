// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A [`View`] drawn with egui: slots on the grid, title bars, sub-sections, rows
//! of widgets (plan 03, D4-B; srsynth `gui/grid_layout.rs`, `item_grouping.rs`,
//! `item_packing.rs`, `item_widgets.rs`).
//!
//! What goes on a row is decided by [`flow`](crate::ui::flow), the same for the
//! terminal; here it is placed and drawn, with
//! [`render_param_view`] for the parameters.
//!
//! Differences from srsynth:
//! - the styles of the slots are rebuilt at every frame, which costs a copy of
//!   numbers: they follow the window while it is resized, and the theme;
//! - the labels of a stack beside a knob take only the width that is left:
//!   there they have the full width, and in a narrow slot the widgets go beyond
//!   its edge;
//! - the area of the view is painted with the background of the theme.

use egui::epaint::RectShape;
use egui::{
    Align, Align2, CornerRadius, FontFamily, FontId, Frame, Layout, Pos2, Rangef, Rect, RichText,
    ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};
use nice_plug::prelude::ParamSetter;
use srparams::nice::{NiceParam, NiceParamTable};

use super::grid::slot_rects;
use super::multi_select::render_multi_select;
use super::ordered_select::render_ordered_select;
use super::param::render_param_view;
use super::pitch::render_pitch_view;
use super::slot_colors::SlotColors;
use super::slot_layout::SlotLayout;
use super::slot_metrics::SlotMetrics;
use super::slot_style::SlotStyle;
use super::theme::{Theme, ThemeRole};
use super::value::{draw_status_led, render_value};
use crate::ui::WidgetDimension;
use crate::ui::flow::{Cluster, Section, pack, sections};
use crate::ui::value::Reading;
use crate::ui::view::{
    Item, MultiSelectView, OrderedSelectView, ParamView, Slot, SlotContent, ValueView, View,
};

/// Draws `view` in the room left in `ui`.
///
/// `custom` draws the custom slots and items of the project: it receives the
/// name written in the layout and the style of the slot. A custom slot has its
/// frame, title and scroll area already; `custom` fills them.
pub fn render_view(
    ui: &mut Ui,
    view: &View,
    table: &NiceParamTable,
    setter: &ParamSetter,
    theme: &Theme,
    mut custom: impl FnMut(&mut Ui, &str, &SlotStyle),
) {
    let size = ui.available_size();
    if !size.is_finite() {
        // No size to share, as in a scroll area: a mistake of the caller.
        debug_assert!(false, "render_view needs an area of finite size");
        return;
    }
    // One area, with every slot at its place in it: egui's spacing and the
    // direction of `ui` do not matter.
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(area, 0.0, theme.background);

    if view.rows.is_empty() {
        ui.painter().text(
            area.center(),
            Align2::CENTER_CENTER,
            "No slots in this view",
            FontId::proportional(14.0),
            theme.slot.text_secondary,
        );
        return;
    }

    let colors = SlotColors::from_theme(theme);
    let layout = SlotLayout::from_theme(theme);
    // The grid does not depend on the width of a slot.
    let grid = SlotMetrics::from_slot_width(size.x).grid;
    let rects = slot_rects(view, size, &grid, &layout);
    let rows = view.rows.iter().zip(rects).enumerate();
    for (row, (slots, rects)) in rows {
        for (column, (slot, rect)) in slots.slots.iter().zip(rects).enumerate() {
            let rect = rect.translate(area.min.to_vec2());
            let metrics = SlotMetrics::from_slot_width(rect.width());
            let style = SlotStyle::new(metrics, colors, layout);
            let mut ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect)
                    .id_salt((row, column, &slot.name))
                    .layout(Layout::top_down(Align::Min)),
            );
            ui.shrink_clip_rect(rect);
            for font in ui.style_mut().text_styles.values_mut() {
                font.family = FontFamily::Monospace;
            }
            let mut pen = Pen {
                table,
                setter,
                style: &style,
                custom: &mut custom,
            };
            pen.slot(&mut ui, slot);
        }
    }
}

/// Between the light of a title and the edge of its section.
const TITLE_LED_MARGIN: f32 = 2.0;
/// From the bottom of a title to its middle, in font sizes.
const TITLE_MIDDLE: f32 = 0.6;

/// What every part of a slot needs.
struct Pen<'a, C> {
    table: &'a NiceParamTable,
    setter: &'a ParamSetter<'a>,
    style: &'a SlotStyle,
    custom: &'a mut C,
}

impl<C: FnMut(&mut Ui, &str, &SlotStyle)> Pen<'_, C> {
    /// Frame, title bar, and the content in a vertical scroll area.
    fn slot(&mut self, ui: &mut Ui, slot: &Slot) {
        let style = self.style;
        let frame = &style.colors.frame;
        Frame::new()
            .fill(frame.bg)
            .stroke(Stroke::new(style.layout.slot_border_width, frame.border))
            .corner_radius(style.layout.slot_rounding)
            .show(ui, |ui| {
                // Every gap of a slot is written here, none is egui's.
                ui.spacing_mut().item_spacing.y = 0.0;
                self.title_bar(ui, &slot.title);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match &slot.content {
                        SlotContent::Items(items) => self.items(ui, items),
                        SlotContent::Custom(name) => {
                            ui.add_space(style.metrics.slot_title_gap);
                            // The margin is taken from the room of the content, or
                            // one that fills the slot would make it scroll.
                            let margin = f32::from(style.layout.slot_margin.bottom);
                            let mut area = ui.available_rect_before_wrap();
                            area.max.y = (area.max.y - margin).max(area.min.y);
                            ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                                (self.custom)(ui, name, style);
                            });
                            ui.add_space(margin);
                        }
                    });
            });
    }

    /// As wide as the slot, rounded only at the top, where it meets the frame.
    fn title_bar(&self, ui: &mut Ui, title: &str) {
        let m = &self.style.metrics;
        let frame = &self.style.colors.frame;
        let size = Vec2::new(ui.available_width(), m.slot_title_bar_height);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let rounding = CornerRadius {
            sw: 0,
            se: 0,
            ..self.style.layout.slot_rounding
        };
        let border = Stroke::new(1.0, frame.title_bd);
        ui.painter()
            .rect(rect, rounding, frame.title_bg, border, StrokeKind::Inside);
        ui.painter().with_clip_rect(rect).text(
            rect.center(),
            Align2::CENTER_CENTER,
            title,
            FontId::monospace(m.slot_title_font_size),
            frame.title,
        );
    }

    fn items(&mut self, ui: &mut Ui, items: &[Item]) {
        let m = &self.style.metrics;
        let sections = sections(items);
        let rows: Vec<&[Section]> = sections.chunk_by(|_, next| next.beside).collect();
        let last = rows.len().saturating_sub(1);
        for (i, row) in rows.into_iter().enumerate() {
            let (is_first, is_last) = (i == 0, i == last);
            if !is_first {
                ui.add_space(self.style.layout.subsection.group_gap);
            }
            let [section] = row else {
                ui.push_id(i, |ui| self.side_by_side(ui, row, is_first, is_last));
                continue;
            };
            ui.push_id(i, |ui| match section.title {
                Some(title) => self.titled(ui, title, section, is_first, is_last),
                None => {
                    if is_first {
                        ui.add_space(m.slot_title_gap);
                    }
                    self.rows(ui, section.items);
                    if is_last {
                        ui.add_space(m.subsection_tail_gap);
                    }
                }
            });
        }
    }

    /// A framed section. The first one of a slot joins the title bar, the last
    /// one reaches the bottom of the slot.
    fn titled(
        &mut self,
        ui: &mut Ui,
        title: &str,
        section: &Section,
        is_first: bool,
        is_last: bool,
    ) {
        let colors = &self.style.colors.subsection;
        let l = &self.style.layout.subsection;
        let rounding = self.section_rounding(is_first);
        // The frame adds its padding and its border around the content.
        let chrome = l.inner_padding.sum().y + 2.0 * l.border_width;
        let height = if is_last {
            (ui.available_height() - chrome).max(0.0)
        } else {
            0.0
        };
        Frame::new()
            .fill(colors.background)
            .stroke(Stroke::new(l.border_width, colors.border_color))
            .corner_radius(rounding)
            .inner_margin(l.inner_padding)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(height);
                self.title_and_rows(ui, title, section.reading, section.items);
            });
    }

    fn section_rounding(&self, is_first: bool) -> CornerRadius {
        let rounding = self.style.layout.subsection.rounding;
        if is_first {
            CornerRadius {
                nw: 0,
                ne: 0,
                ..rounding
            }
        } else {
            rounding
        }
    }

    fn title_and_rows(
        &mut self,
        ui: &mut Ui,
        title: &str,
        reading: Option<&Reading>,
        items: &[Item],
    ) {
        let font_size = self.style.layout.subsection.title_font_size;
        let color = self.style.colors.subsection.title_color;
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(title).size(font_size).color(color));
        });
        if let Some(reading) = reading {
            let style = &self.style.widgets(ThemeRole::Main).value;
            let center = Pos2::new(
                ui.max_rect().right() - style.metrics.led_radius - TITLE_LED_MARGIN,
                ui.cursor().top() - TITLE_MIDDLE * font_size,
            );
            draw_status_led(ui.painter(), center, reading.status, style);
        }
        ui.add_space(self.style.metrics.subsection_title_gap);
        self.rows(ui, items);
    }

    /// Framed sections of the same height, each laid out as a slot of its own
    /// width.
    fn side_by_side(&mut self, ui: &mut Ui, row: &[Section], is_first: bool, is_last: bool) {
        let colors = self.style.colors;
        let layout = self.style.layout;
        let l = &layout.subsection;
        let area = ui.available_rect_before_wrap();
        let units: f32 = row.iter().map(|s| s.width_units).sum();
        let unit = (area.width() - l.group_gap * (row.len() - 1) as f32).max(0.0) / units;

        let mut height = if is_last { area.height() } else { 0.0 };
        let mut left = area.left();
        let mut frames = Vec::new();
        for (i, section) in row.iter().enumerate() {
            let width = unit * section.width_units;
            let rect = Rect::from_min_size(Pos2::new(left, area.top()), Vec2::new(width, 0.0));
            left += width + l.group_gap;
            // Under the content, which decides its height.
            frames.push((ui.painter().add(Shape::Noop), rect));

            let style = SlotStyle::new(SlotMetrics::from_slot_width(width), colors, layout);
            // As `Frame` does: the padding inside the border.
            let chrome = l.inner_padding.sum() + Vec2::splat(2.0 * l.border_width);
            let inner = Rect::from_min_size(
                rect.min + l.inner_padding.left_top() + Vec2::splat(l.border_width),
                Vec2::new((width - chrome.x).max(0.0), 0.0),
            );
            let mut ui = ui.new_child(
                UiBuilder::new()
                    .id_salt(i)
                    .max_rect(inner)
                    .layout(Layout::top_down(Align::Min)),
            );
            ui.shrink_clip_rect(Rect::from_x_y_ranges(rect.x_range(), Rangef::EVERYTHING));
            Pen {
                table: self.table,
                setter: self.setter,
                style: &style,
                custom: &mut *self.custom,
            }
            .title_and_rows(
                &mut ui,
                section.title.unwrap_or_default(),
                section.reading,
                section.items,
            );
            height = height.max(ui.min_rect().height() + chrome.y);
        }

        let rounding = self.section_rounding(is_first);
        let stroke = Stroke::new(l.border_width, colors.subsection.border_color);
        let fill = colors.subsection.background;
        for (shape, mut rect) in frames {
            rect.max.y = rect.min.y + height;
            let frame = RectShape::new(rect, rounding, fill, stroke, StrokeKind::Inside);
            ui.painter().set(shape, frame);
        }
        ui.allocate_space(Vec2::new(area.width(), height));
    }

    fn rows(&mut self, ui: &mut Ui, items: &[Item]) {
        let m = &self.style.metrics;
        for (i, cluster) in pack(items, m.slot_width, m).into_iter().enumerate() {
            ui.push_id(i, |ui| match cluster {
                Cluster::Single(i) => self.item(ui, &items[i]),
                Cluster::Row { primaries, side } => {
                    let primaries = params(&items[primaries]);
                    let side = &items[side];
                    if side.is_empty() {
                        self.primaries(ui, &primaries);
                    } else {
                        self.primaries_and_stack(ui, &primaries, side);
                    }
                }
            });
            ui.add_space(self.style.layout.widget_gap);
        }
    }

    fn item(&mut self, ui: &mut Ui, item: &Item) {
        let m = &self.style.metrics;
        match item {
            Item::Param(p) => self.param(ui, p, m.widget_width, WidgetDimension::Regular),
            Item::Value(v) => self.value(ui, v, m.widget_width, WidgetDimension::Regular),
            Item::MultiSelect(m) => self.multi_select(ui, m),
            Item::OrderedSelect(o) => self.ordered_select(ui, o),
            Item::Pitch(p) => {
                let widgets = self.style.widgets(ThemeRole::Main);
                render_pitch_view(ui, self.table, p, self.setter, m.widget_width, widgets);
            }
            Item::Header(text) => {
                ui.vertical_centered(|ui| {
                    let text = RichText::new(text).strong().size(m.header_font_size);
                    ui.label(text.color(self.style.colors.text.header));
                });
                ui.add_space(m.header_post_gap);
            }
            Item::Separator => {
                ui.separator();
            }
            Item::EmptyLine => ui.add_space(m.empty_line_height),
            Item::Custom(name) => (self.custom)(ui, name, self.style),
            // Both have done their work before: the rows, the sections.
            Item::BreakFlow | Item::SubSection(_) => {}
        }
    }

    /// Primary widgets centered on their row.
    fn primaries(&self, ui: &mut Ui, primaries: &[&ParamView]) {
        let m = &self.style.metrics;
        let (n, width) = (primaries.len(), ui.available_width());
        let render = primaries[0].render;
        let cell = Vec2::new(
            m.shared_width(render, n, width),
            m.primary_slot_size(render).y,
        );
        let free = width - n as f32 * cell.x;
        // Two widgets have the same space between them and at their sides.
        let (before, between) = if n == 2 {
            (free / 3.0, free / 3.0)
        } else {
            let spacing = m.knob.h_spacing;
            ((free - (n - 1) as f32 * spacing) / 2.0, spacing)
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = between.max(0.0);
            ui.add_space(before.max(0.0));
            for (i, p) in primaries.iter().enumerate() {
                self.cell(ui, i, p, cell);
            }
        });
    }

    /// Primary widgets on the left, smaller ones stacked on the right.
    fn primaries_and_stack(&self, ui: &mut Ui, primaries: &[&ParamView], side: &[Item]) {
        let m = &self.style.metrics;
        let render = primaries[0].render;
        let cell = Vec2::new(
            m.width_beside_stack(render, primaries.len()),
            m.primary_slot_size(render).y,
        );
        let n = primaries.len() as f32;
        let run = n * cell.x + (n - 1.0) * m.knob.h_spacing;
        let left = run.max(m.stack_start());
        let room = stack_room(m, run);
        let compact = compact_style(self.style, room, ui.spacing().item_spacing.x);
        let pen = Pen {
            table: self.table,
            setter: self.setter,
            style: &compact,
            custom: &mut (),
        };

        ui.horizontal(|ui| {
            let spacing = ui.spacing().item_spacing.x;
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space((left - run) / 2.0);
            for (i, p) in primaries.iter().enumerate() {
                if i > 0 {
                    ui.add_space(m.knob.h_spacing);
                }
                self.cell(ui, i, p, cell);
            }
            ui.add_space((left - run) / 2.0 + m.compact_widget_spacing);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                for (i, item) in side.iter().enumerate() {
                    let size = Vec2::new(room, m.text.label_height);
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    let mut row = ui.new_child(
                        UiBuilder::new()
                            // After the ids of the primary widgets.
                            .id_salt(primaries.len() + i)
                            .max_rect(rect)
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    let width = compact.metrics.widget_width_compact;
                    match item {
                        Item::Param(p) => pen.param(&mut row, p, width, WidgetDimension::Compact),
                        Item::Value(v) => pen.value(&mut row, v, width, WidgetDimension::Compact),
                        // `pack` puts nothing else there.
                        _ => {}
                    }
                    ui.add_space(m.compact_side_widget_gap);
                }
            });
        });
    }

    /// A primary widget in a cell of a fixed size.
    fn cell(&self, ui: &mut Ui, id: usize, p: &ParamView, size: Vec2) {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let mut ui = ui.new_child(
            UiBuilder::new()
                .id_salt(id)
                .max_rect(rect)
                .layout(Layout::top_down(Align::Center)),
        );
        self.param(&mut ui, p, size.x, WidgetDimension::Regular);
    }
}

impl<C> Pen<'_, C> {
    fn param(&self, ui: &mut Ui, p: &ParamView, width: f32, dimension: WidgetDimension) {
        let widgets = self.style.widgets(p.role);
        render_param_view(ui, self.table, p, self.setter, widgets, width, dimension);
    }

    fn multi_select(&self, ui: &mut Ui, v: &MultiSelectView) {
        // `Layout::resolve` gives only bools.
        let buttons = v
            .buttons
            .iter()
            .filter_map(|(p, text)| match self.table.param(*p) {
                NiceParam::Bool(b) => Some((b, text.as_str())),
                _ => None,
            });
        let buttons: Vec<_> = buttons.collect();
        let reading = v.value.as_ref().and_then(|v| v.reading.as_ref());
        render_multi_select(
            ui,
            &v.label,
            &buttons,
            reading.map(|r| r.levels.as_slice()),
            self.setter,
            v.label_mode,
            self.style.metrics.widget_width,
            &self.style.widgets(ThemeRole::Main).switch,
            WidgetDimension::Regular,
        );
    }

    fn ordered_select(&self, ui: &mut Ui, v: &OrderedSelectView) {
        // `Layout::resolve` gives only enums.
        let params = v.params.iter().filter_map(|p| match self.table.param(*p) {
            NiceParam::Enum(e) => Some(e),
            _ => None,
        });
        let params: Vec<_> = params.collect();
        let reading = v.value.as_ref().and_then(|v| v.reading.as_ref());
        render_ordered_select(
            ui,
            &v.label,
            &params,
            &v.choices,
            reading.map(|r| r.levels.as_slice()),
            self.setter,
            v.label_mode,
            self.style.metrics.widget_width,
            &self.style.widgets(ThemeRole::Main).switch,
            WidgetDimension::Regular,
        );
    }

    fn value(&self, ui: &mut Ui, v: &ValueView, width: f32, dimension: WidgetDimension) {
        render_value(
            ui,
            &v.label,
            v.reading.as_ref(),
            v.render,
            dimension,
            v.label_mode,
            width,
            &self.style.widgets(v.role).value,
        );
    }
}

/// The parameters among `items`; [`pack`] puts nothing else among the primaries.
fn params(items: &[Item]) -> Vec<&ParamView> {
    items
        .iter()
        .filter_map(|i| match i {
            Item::Param(p) => Some(p),
            _ => None,
        })
        .collect()
}

/// Width left for a stack beside primary widgets that take `run`.
fn stack_room(m: &SlotMetrics, run: f32) -> f32 {
    (m.slot_width - run.max(m.stack_start()) - m.compact_widget_spacing).max(0.0)
}

/// The style of a stack `room` wide. The label has what the widget leaves, as
/// much as elsewhere in the slot; with little room both shrink, so that a row
/// never goes beyond it.
fn compact_style(style: &SlotStyle, room: f32, spacing: f32) -> SlotStyle {
    let mut m = style.metrics;
    // Between them, the padding of the label and egui's space.
    let room = (room - m.text.label_padding - spacing).max(0.0);
    let label = m.text.label_width_compact.min(room * 0.4);
    m.widget_width_compact = m.widget_width_compact.min(room - label);
    m.text.label_width = m.text.label_width.min(room - m.widget_width_compact);
    // The LED has a label of its own.
    let led = room - m.switch.led_size;
    m.text.label_width_led_switch = m.text.label_width_led_switch.min(led.max(0.0));
    SlotStyle::new(m, style.colors, style.layout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::ParamRenderType;
    use crate::ui::flow::FlowMetrics;

    #[test]
    fn a_stack_stays_in_its_slot() {
        use ParamRenderType::*;
        let theme = Theme::dark();
        for width in 150..700 {
            let style = SlotStyle::from_theme(&theme, width as f32);
            let m = &style.metrics;
            for render in [KnobSmall, KnobMedium, SliderVertical] {
                // As many primary widgets as `pack` puts before a stack.
                let (min, _) = m.primary_width_range(render);
                for n in 1..20 {
                    let spaces = (n - 1) as f32 * m.knob.h_spacing;
                    let left = m.slot_width - (n as f32 * min + spaces) - m.spacing();
                    if left < m.side_min_width(render).unwrap() {
                        break;
                    }
                    let run = n as f32 * m.width_beside_stack(render, n) + spaces;
                    let room = stack_room(m, run);
                    assert!(room >= 69.9, "{width} {render:?} {n}: {room}");

                    let c = compact_style(&style, room, 5.0).metrics;
                    let row = c.text.label_width + c.text.label_padding + 5.0;
                    let row = row + c.widget_width_compact;
                    assert!(row <= room + 1e-3, "{width} {render:?} {n}: {row} {room}");
                    // In a common slot the labels are as wide as elsewhere.
                    if width >= 300 && n == 1 {
                        assert_eq!(c.text.label_width, m.text.label_width);
                    }
                }
            }
        }
    }
}
