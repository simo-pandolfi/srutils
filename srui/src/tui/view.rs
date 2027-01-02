// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A [`View`] drawn in a terminal (srsynth `tui_slot_renderer.rs`,
//! `tui_item_layout.rs`).
//!
//! A slot is laid out first, on as many rows as it needs, then the part that
//! fits is drawn: the one with the parameter in focus.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::symbols::merge::MergeStrategy;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Widget};
use srparams::ParamReader;

use super::style::TuiStyle;
use super::widget::{
    LABEL_WIDTH, LABEL_WIDTH_COMPACT, RowFocus, pitch_texts, primary_size, render_led,
    render_multi_select, render_ordered_select, render_pitch, render_primary, render_row,
    render_value, row_label, row_need, value_text,
};
use crate::ui::flow::{Cluster, FlowMetrics, Section, pack, sections};
use crate::ui::focus::Focus;
use crate::ui::order::Order;
use crate::ui::value::{Reading, ValueRenderType};
use crate::ui::view::{
    Item, MultiSelectView, OrderedSelectView, ParamView, PitchView, Slot, SlotContent, ValueView,
    View,
};
use crate::ui::{ParamRenderType, RenderableLabelMode};

/// Between two knobs, and between the knobs and what stands beside them.
const SPACING: u16 = 1;
/// Least room for the rows beside the knobs.
const SIDE_MIN_WIDTH: u16 = 14;
/// Widest cell of a knob when a row has room to spare.
const CELL_MAX_WIDTH: u16 = 12;
/// Narrowest slot that `enable_wrap` splits in two columns.
const WRAP_MIN_WIDTH: u16 = 32;

/// The custom slots and items of a project, by the name written in the layout.
/// `()` draws none.
pub trait CustomItems {
    /// Rows of item `name` in `width` columns.
    fn height(&self, name: &str, width: u16) -> u16;
    /// Draws item `name`, or a custom slot inside its border.
    fn draw(&mut self, name: &str, area: Rect, buf: &mut Buffer);
}

impl CustomItems for () {
    fn height(&self, _name: &str, _width: u16) -> u16 {
        0
    }

    fn draw(&mut self, _name: &str, _area: Rect, _buf: &mut Buffer) {}
}

/// Draws `view` in `area`, with the parameter of `focus` highlighted.
pub fn render_view(
    buf: &mut Buffer,
    area: Rect,
    view: &View,
    params: &impl ParamReader,
    focus: &Focus,
    style: &TuiStyle,
    custom: &mut impl CustomItems,
) {
    let area = area.intersection(buf.area);
    let current = focus.current();
    let mut slots: Vec<(usize, &Slot, Rect)> = slot_rects(view, area)
        .into_iter()
        .zip(view.slots())
        .enumerate()
        .map(|(i, (rect, slot))| (i, slot, rect))
        .collect();
    // Neighbors share a border: that of the slot in focus is drawn last.
    slots.sort_by_key(|(i, ..)| current.is_some_and(|c| c.slot == *i));
    for (i, slot, rect) in slots {
        let focused = current.filter(|c| c.slot == i).map(|c| Focused {
            item: &slot.items()[c.item],
            focus,
        });
        render_slot(buf, rect, slot, params, focused, style, custom);
    }
}

/// The item in focus, with the cursor that is on it.
#[derive(Clone, Copy)]
struct Focused<'a> {
    item: &'a Item,
    focus: &'a Focus,
}

impl Focused<'_> {
    /// Where the focus is in the list or frequency at `view`.
    fn row<T>(&self, view: &T) -> RowFocus {
        if !self.is(view) {
            return RowFocus::Elsewhere;
        }
        self.focus.part().map_or(RowFocus::Row, RowFocus::Part)
    }

    /// Whether `view` is what the item holds, known by its place.
    fn is<T>(&self, view: &T) -> bool {
        let view = std::ptr::from_ref(view).cast::<()>();
        let held = match self.item {
            Item::Param(p) => std::ptr::from_ref(p).cast(),
            Item::MultiSelect(m) => std::ptr::from_ref(m).cast(),
            Item::OrderedSelect(o) => std::ptr::from_ref(o).cast(),
            Item::Pitch(p) => std::ptr::from_ref(p).cast(),
            _ => return false,
        };
        std::ptr::eq::<()>(view, held)
    }

    /// For the title of the slot: label and value, of a list only the button
    /// under the cursor.
    fn texts(&self, params: &impl ParamReader) -> (&str, Option<String>) {
        let part = self.focus.part();
        match self.item {
            Item::Param(p) => (&p.label, Some(value_text(params, p))),
            Item::MultiSelect(m) => {
                let button = part.and_then(|i| m.buttons.get(i));
                (&m.label, button.map(|(_, text)| text.clone()))
            }
            Item::OrderedSelect(o) => {
                let order = self.focus.order(o, params);
                let choice = part.and_then(|i| order.items().get(i));
                (&o.label, choice.map(|c| o.choices[*c].text.clone()))
            }
            Item::Pitch(p) => (&p.label, Some(pitch_texts(p, params).join(" "))),
            _ => ("", None),
        }
    }
}

/// The rect of each slot, in reading order, borders included: neighbors share
/// the column or the row between them. As in the GUI, the rows are on the same
/// grid, set by the one with the most `width_units`.
pub fn slot_rects(view: &View, area: Rect) -> Vec<Rect> {
    let sum = |slots: &[Slot]| slots.iter().map(|s| s.width_units).sum::<f32>();
    let units = view.rows.iter().map(|r| sum(&r.slots)).fold(0.0, f32::max);
    let weights: f32 = view.rows.iter().map(|r| r.weight).sum();
    if units <= 0.0 || area.is_empty() {
        return vec![Rect::ZERO; view.slots().count()];
    }
    let edge = |start: u16, size: u16, part: f32| {
        start
            + (f32::from(size - 1) * part)
                .round()
                .min(f32::from(size - 1)) as u16
    };
    let mut rects = Vec::new();
    let mut above = 0.0;
    for row in &view.rows {
        let top = edge(area.y, area.height, above / weights);
        above += row.weight;
        let bottom = edge(area.y, area.height, above / weights);
        let mut before = 0.0;
        for slot in &row.slots {
            let left = edge(area.x, area.width, before / units);
            before += slot.width_units;
            let right = edge(area.x, area.width, before / units);
            rects.push(Rect::new(left, top, right - left + 1, bottom - top + 1));
        }
    }
    rects
}

fn render_slot(
    buf: &mut Buffer,
    area: Rect,
    slot: &Slot,
    params: &impl ParamReader,
    focused: Option<Focused>,
    style: &TuiStyle,
    custom: &mut impl CustomItems,
) {
    let border = if focused.is_some() {
        style.border_focus
    } else {
        style.border
    };
    let mut title = vec![Span::styled(slot.title.clone(), border)];
    if let Some(f) = focused {
        let (label, value) = f.texts(params);
        title.push(Span::styled(format!(" [ {label}"), border));
        if let Some(value) = value {
            title.push(Span::styled(": ", border));
            title.push(Span::styled(value, style.value));
        }
        title.push(Span::styled(" ]", border));
    }
    let block = Block::bordered()
        .border_style(border)
        .merge_borders(MergeStrategy::Exact)
        .title(Line::from(title));
    let inner = block.inner(area);
    block.render(area, buf);
    if inner.is_empty() {
        return;
    }
    let items = match &slot.content {
        SlotContent::Custom(name) => return custom.draw(name, inner, buf),
        SlotContent::Items(items) => items,
    };

    let mut columns = 1;
    let mut width = inner.width;
    let mut plan = Plan::new(items, width, custom);
    if slot.enable_wrap && plan.height > inner.height && area.width >= WRAP_MIN_WIDTH {
        columns = 2;
        // A column between the two.
        width = (inner.width - 1) / 2;
        plan = Plan::new(items, width, custom);
    }

    let page = Rect::new(0, 0, width, plan.height);
    let mut content = Buffer::empty(page);
    let label_widths = label_widths(&plan.pieces, params, style);
    for ((rect, piece), label_width) in plan.pieces.iter().zip(label_widths) {
        let place = (*rect, label_width);
        piece.draw(&mut content, place, params, focused, style, custom);
    }

    // The rows shown have the parameter in focus at their middle, if they do not
    // show everything.
    let shown = inner.height * columns;
    let middle = focused
        .and_then(|f| plan.rect_of(f))
        .map_or(0, |r| r.y + r.height / 2);
    let first = middle
        .saturating_sub(shown / 2)
        .min(plan.height.saturating_sub(shown));
    for y in 0..shown.min(plan.height) {
        let column = y / inner.height;
        let left = inner.x + column * (width + 1);
        for x in 0..width {
            buf[(left + x, inner.y + y % inner.height)] = content[(x, first + y)].clone();
        }
    }
    if columns == 2 {
        for y in inner.rows() {
            buf.set_stringn(inner.x + width, y.y, "│", 1, style.separator);
        }
    }
}

/// The measures of the terminal, in columns.
struct Columns;

impl FlowMetrics for Columns {
    fn primary_width(&self, render: ParamRenderType) -> f32 {
        f32::from(primary_size(render).0)
    }

    fn side_min_width(&self, render: ParamRenderType) -> Option<f32> {
        (render != ParamRenderType::KnobLarge).then_some(f32::from(SIDE_MIN_WIDTH))
    }

    fn spacing(&self) -> f32 {
        f32::from(SPACING)
    }
}

/// Something to draw, at its place.
enum Piece<'a> {
    Title(&'a str, Option<&'a Reading>),
    Header(&'a str),
    Separator,
    Primary(&'a ParamView),
    Row(&'a ParamView, Side),
    Value(&'a ValueView, Side),
    MultiSelect(&'a MultiSelectView),
    OrderedSelect(&'a OrderedSelectView),
    Pitch(&'a PitchView),
    Custom(&'a str),
}

/// A row of its own, or one beside the knobs.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Alone,
    Beside,
}

/// Where the items of a slot go, on as many rows as they need.
struct Plan<'a> {
    pieces: Vec<(Rect, Piece<'a>)>,
    height: u16,
}

impl<'a> Plan<'a> {
    fn new(items: &'a [Item], width: u16, custom: &impl CustomItems) -> Self {
        let mut plan = Plan {
            pieces: Vec::new(),
            height: 0,
        };
        let sections = sections(items);
        for row in sections.chunk_by(|_, next| next.beside) {
            plan.row_of_sections(row, width, custom);
        }
        plan
    }

    /// The rect of what is in focus.
    fn rect_of(&self, focused: Focused) -> Option<Rect> {
        let is_there = |piece: &Piece| match piece {
            Piece::Primary(p) | Piece::Row(p, _) => focused.is(*p),
            Piece::MultiSelect(m) => focused.is(*m),
            Piece::OrderedSelect(o) => focused.is(*o),
            Piece::Pitch(p) => focused.is(*p),
            _ => false,
        };
        let found = self.pieces.iter().find(|(_, piece)| is_there(piece));
        found.map(|(rect, _)| *rect)
    }

    fn row_of_sections(&mut self, row: &[Section<'a>], width: u16, custom: &impl CustomItems) {
        let top = self.height;
        let mut bottom = top;
        let gaps = (row.len() - 1) as u16;
        let units: f32 = row.iter().map(|s| s.width_units).sum();
        let mut before = 0.0;
        for (i, section) in row.iter().enumerate() {
            let edge =
                |part: f32| (f32::from(width.saturating_sub(gaps)) * part / units).round() as u16;
            let left = edge(before) + i as u16;
            before += section.width_units;
            let right = edge(before) + i as u16;
            self.height = top;
            if let Some(title) = section.title {
                let rect = Rect::new(left, top, right - left, 1);
                self.pieces
                    .push((rect, Piece::Title(title, section.reading)));
                self.height += 1;
            }
            // A column at the left, for what is not a decoration.
            let area = Rect::new(left, 0, right - left, 0);
            self.items(section.items, area, custom);
            bottom = bottom.max(self.height);
        }
        self.height = bottom;
    }

    /// Adds `piece` at the bottom.
    fn push(&mut self, area: Rect, height: u16, piece: Piece<'a>) {
        let rect = Rect::new(area.x, self.height, area.width, height);
        self.pieces.push((rect, piece));
        self.height += height;
    }

    fn items(&mut self, items: &'a [Item], full: Rect, custom: &impl CustomItems) {
        let area = Rect {
            x: full.x + 1,
            width: full.width.saturating_sub(1),
            ..full
        };
        for cluster in pack(items, f32::from(area.width), &Columns) {
            match cluster {
                Cluster::Single(i) => match &items[i] {
                    Item::Param(p) => self.push(area, 1, Piece::Row(p, Side::Alone)),
                    Item::Value(v) => self.push(area, 1, Piece::Value(v, Side::Alone)),
                    Item::MultiSelect(m) => self.push(area, 1, Piece::MultiSelect(m)),
                    Item::OrderedSelect(o) => self.push(area, 1, Piece::OrderedSelect(o)),
                    Item::Pitch(p) => self.push(area, 1, Piece::Pitch(p)),
                    Item::Header(text) => self.push(full, 1, Piece::Header(text)),
                    Item::Separator => self.push(full, 1, Piece::Separator),
                    Item::EmptyLine => self.height += 1,
                    Item::Custom(name) => {
                        let height = custom.height(name, area.width);
                        self.push(area, height, Piece::Custom(name));
                    }
                    Item::BreakFlow | Item::SubSection(_) => {}
                },
                Cluster::Row { primaries, side } => {
                    let primaries = params(&items[primaries]);
                    self.primaries(&primaries, &items[side], area);
                }
            }
        }
    }

    fn primaries(&mut self, primaries: &[&'a ParamView], side: &'a [Item], area: Rect) {
        let n = primaries.len() as u16;
        let (least, height) = primary_size(primaries[0].render);
        let spaces = SPACING * (n - 1);
        let cell = if side.is_empty() {
            let share = area.width.saturating_sub(spaces) / n;
            share.clamp(least.min(share.max(1)), CELL_MAX_WIDTH.max(least))
        } else {
            least
        };
        let run = n * cell + spaces;
        let left = if side.is_empty() && n > 1 {
            area.width.saturating_sub(run) / 2
        } else {
            0
        };
        let top = self.height;
        for (i, p) in primaries.iter().enumerate() {
            let x = area.x + left + i as u16 * (cell + SPACING);
            let rect = Rect::new(x, top, cell, height);
            self.pieces.push((rect, Piece::Primary(p)));
        }
        self.height += height;

        // Beside the knobs as long as they last, then below.
        let x = area.x + run + SPACING;
        let beside = Rect::new(x, 0, (area.x + area.width).saturating_sub(x), 1);
        for (i, item) in side.iter().enumerate() {
            let piece = |side| match item {
                Item::Param(p) => Some(Piece::Row(p, side)),
                Item::Value(v) => Some(Piece::Value(v, side)),
                // `pack` puts nothing else there.
                _ => None,
            };
            if (i as u16) < height {
                let rect = Rect {
                    y: top + i as u16,
                    ..beside
                };
                self.pieces
                    .extend(piece(Side::Beside).map(|piece| (rect, piece)));
            } else if let Some(piece) = piece(Side::Alone) {
                self.push(area, 1, piece);
            }
        }
    }
}

/// The parameters among `items`; [`pack`] puts nothing else among the primaries.
fn params(items: &[Item]) -> Vec<&ParamView> {
    let params = items.iter().filter_map(|i| match i {
        Item::Param(p) => Some(p),
        _ => None,
    });
    params.collect()
}

/// Columns of the label of each of `pieces`; 0 for what has none. Rows one below
/// the other have the same, as many as the longest label wants if what follows
/// has still its room; a label that is still cut takes those free on its own row.
fn label_widths(pieces: &[(Rect, Piece)], params: &impl ParamReader, style: &TuiStyle) -> Vec<u16> {
    let mut widths = Vec::with_capacity(pieces.len());
    let follows = |(a, p): &(Rect, Piece), (b, q): &(Rect, Piece)| {
        p.is_row() && q.is_row() && (a.x, a.width, a.y + 1) == (b.x, b.width, b.y)
    };
    for group in pieces.chunk_by(follows) {
        let labels: Vec<(u16, u16, u16)> = group
            .iter()
            .map(|(rect, piece)| {
                let least = piece.least_label();
                let (wanted, need) = piece.label_and_need(params, rect.width, style);
                (least, wanted, rect.width.saturating_sub(need + 2))
            })
            .collect();
        let wanted = labels.iter().map(|l| l.1).max().unwrap_or(0);
        let free = labels.iter().map(|l| l.2).min().unwrap_or(0);
        for (least, own, own_free) in labels {
            let common = wanted.min(free).max(least);
            widths.push(own.min(own_free).max(common));
        }
    }
    widths
}

impl Piece<'_> {
    /// On one row, with a label.
    fn is_row(&self) -> bool {
        self.least_label() > 0
    }

    fn least_label(&self) -> u16 {
        match self {
            Piece::Row(_, Side::Beside) | Piece::Value(_, Side::Beside) => LABEL_WIDTH_COMPACT,
            Piece::Row(..)
            | Piece::Value(..)
            | Piece::MultiSelect(_)
            | Piece::OrderedSelect(_)
            | Piece::Pitch(_) => LABEL_WIDTH,
            _ => 0,
        }
    }

    /// Columns of the whole label, and of what follows it on a row of `width`.
    /// Nothing for a label that is not shown.
    fn label_and_need(
        &self,
        params: &impl ParamReader,
        width: u16,
        style: &TuiStyle,
    ) -> (u16, u16) {
        let columns = |s: &str| s.chars().count() as u16;
        let least = self.least_label();
        // All the buttons, if there is room for them.
        let buttons = |texts: Vec<u16>| {
            let all = texts.iter().sum::<u16>() + texts.len().saturating_sub(1) as u16;
            all.min(width.saturating_sub(least + 2))
        };
        let (mode, label, need) = match self {
            Piece::Row(p, _) => (
                p.label_mode,
                columns(&row_label(params, p, style)),
                row_need(params, p, width, least),
            ),
            Piece::Value(v, _) => {
                let need = match v.render {
                    ValueRenderType::Text => 6,
                    ValueRenderType::Led => 1,
                    ValueRenderType::Meter => 13,
                };
                (v.label_mode, columns(&v.label), need)
            }
            Piece::MultiSelect(m) => {
                let texts = m.buttons.iter().map(|(_, text)| columns(text));
                (m.label_mode, columns(&m.label), buttons(texts.collect()))
            }
            Piece::OrderedSelect(o) => {
                let texts = o.choices.iter().skip(1).map(|c| columns(&c.text));
                (o.label_mode, columns(&o.label), buttons(texts.collect()))
            }
            // "A# -1 -50 c"
            Piece::Pitch(p) => (p.label_mode, columns(&p.label), 11),
            _ => return (0, 0),
        };
        if mode == RenderableLabelMode::Left {
            (label, need)
        } else {
            (0, 0)
        }
    }

    fn draw(
        &self,
        buf: &mut Buffer,
        (area, label_width): (Rect, u16),
        params: &impl ParamReader,
        focused: Option<Focused>,
        style: &TuiStyle,
        custom: &mut impl CustomItems,
    ) {
        let is_focused = |p: &ParamView| focused.is_some_and(|f| f.is(p));
        let width = area.width as usize;
        let line = |s: String, buf: &mut Buffer, style| {
            buf.set_stringn(area.x, area.y, s, width, style);
        };
        match self {
            Piece::Title(title, reading) => {
                line(
                    format!("{:─<width$}", format!("── {title} ")),
                    buf,
                    style.subsection,
                );
                if let Some(reading) = reading {
                    let end = Rect {
                        x: area.right().saturating_sub(2).max(area.x),
                        width: area.width.min(1),
                        ..area
                    };
                    render_led(buf, end, reading, style);
                }
            }
            Piece::Header(text) => {
                line(
                    format!("{:─^width$}", format!(" {text} ")),
                    buf,
                    style.header,
                );
            }
            Piece::Separator => line("─".repeat(width), buf, style.separator),
            Piece::Primary(p) => render_primary(buf, area, p, params, is_focused(p), style),
            Piece::Row(p, _) => {
                render_row(buf, area, p, params, is_focused(p), label_width, style);
            }
            Piece::Value(v, _) => render_value(buf, area, v, label_width, style),
            Piece::MultiSelect(m) => {
                let focus = focused.map_or(RowFocus::Elsewhere, |f| f.row(*m));
                render_multi_select(buf, area, m, params, label_width, focus, style);
            }
            Piece::OrderedSelect(o) => {
                let focus = focused.map_or(RowFocus::Elsewhere, |f| f.row(*o));
                let order = match focused.filter(|f| f.is(*o)) {
                    Some(f) => f.focus.order(o, params),
                    None => Order::new(&o.places(params), o.choices.len()),
                };
                render_ordered_select(buf, area, o, &order, label_width, focus, style);
            }
            Piece::Pitch(p) => {
                let focus = focused.map_or(RowFocus::Elsewhere, |f| f.row(*p));
                render_pitch(buf, area, p, params, label_width, focus, style);
            }
            Piece::Custom(name) => custom.draw(name, area, buf),
        }
    }
}
