// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Widgets of the terminal (srsynth `tui_knob_widget.rs`,
//! `tui_slider_widget.rs`, `tui_switch_widget.rs`, `tui_text_renderer.rs`).
//!
//! Knobs and vertical sliders take a cell, [`render_primary`]; the others a row,
//! [`render_row`].

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use srparams::{ParamKind, ParamReader, ParamRef};

use super::style::TuiStyle;
use crate::ui::order::Order;
use crate::ui::pitch::PitchField;
use crate::ui::value::{Reading, ValueRenderType, ValueStatus};
use crate::ui::view::{
    MultiSelectView, NamedValue, OrderedSelectView, ParamView, PitchPartKind, PitchView, ValueView,
};
use crate::ui::{ParamRenderType, RenderableLabelMode, ThemeRole, short_value};

/// Least columns of a label on a row, without the colon.
pub const LABEL_WIDTH: u16 = 8;
/// The same beside a knob.
pub const LABEL_WIDTH_COMPACT: u16 = 5;
/// Rows of the bar of a vertical slider.
const BAR_HEIGHT: u16 = 4;
/// Longest bar of a horizontal slider, without its ends.
const BAR_WIDTH: u16 = 13;
/// Room for the value after the bar, "-0.315"; more for a longer one.
const VALUE_WIDTH: u16 = 6;
/// Shortest bar with its value after it.
const BAR_WITH_VALUE: u16 = 10;
/// Shortest bar alone; with less room there is only the value.
const BAR_MIN_WIDTH: u16 = 6;
/// A row narrower than this has no room for label, bar and value: no slider of it
/// has its value, which is in the title of the slot when it is in focus.
const ROW_WITH_VALUE: u16 = LABEL_WIDTH + 2 + BAR_WITH_VALUE + 2 + 1 + VALUE_WIDTH;

/// Columns and rows of the cell of a knob or of a vertical slider, with label
/// and value; the cell may be wider. No size for the other ways to draw.
pub fn primary_size(render: ParamRenderType) -> (u16, u16) {
    match render {
        // Wider than the knob, for a value such as "-12.5 dB".
        ParamRenderType::KnobSmall => (8, 5),
        ParamRenderType::KnobMedium | ParamRenderType::KnobLarge => (9, 6),
        ParamRenderType::SliderVertical => (8, BAR_HEIGHT + 2),
        _ => (0, 0),
    }
}

/// Text of at most `width` columns, cut with "…", at the center if `centered`.
/// Returns the columns taken.
fn text(buf: &mut Buffer, area: Rect, s: &str, style: Style, centered: bool) -> u16 {
    let width = area.width as usize;
    if width == 0 || area.height == 0 {
        return 0;
    }
    let count = s.chars().count();
    let cut: String = if count > width {
        s.chars().take(width - 1).chain(['…']).collect()
    } else {
        s.to_string()
    };
    let taken = count.min(width) as u16;
    let x = if centered {
        area.x + (area.width - taken) / 2
    } else {
        area.x
    };
    buf.set_stringn(x, area.y, cut, width, style);
    taken
}

fn row(area: Rect, i: u16) -> Rect {
    Rect {
        y: area.y + i,
        height: u16::from(i < area.height),
        ..area
    }
}

/// `area` without its first `n` columns.
fn after(area: Rect, n: u16) -> Rect {
    let n = n.min(area.width);
    Rect {
        x: area.x + n,
        width: area.width - n,
        ..area
    }
}

/// The value of `p`, as short as in the GUI.
pub(super) fn value_text(params: &impl ParamReader, p: &ParamView) -> String {
    if let Some(text) = &p.value_text {
        return text.clone();
    }
    if p.choices.is_empty() {
        return short_value(params.text(p.param));
    }
    let steps = p.choices.len() - 1;
    let current = (params.normalized(p.param) * steps as f32).round() as usize;
    p.choices[current.min(steps)].text.clone()
}

/// The text of choice `index` of `steps + 1`: that of the layout, or the
/// parameter's own.
fn choice_text(params: &impl ParamReader, p: &ParamView, index: usize, steps: usize) -> String {
    match p.choices.get(index) {
        Some(choice) => choice.text.clone(),
        None => params.text_of(p.param, index as f32 / steps as f32),
    }
}

/// "■" or "□" for the enable parameter, if there is one.
fn enable_mark(params: &impl ParamReader, enable: Option<ParamRef>) -> Option<&'static str> {
    enable.map(|e| {
        if params.normalized(e) >= 0.5 {
            "■"
        } else {
            "□"
        }
    })
}

/// The colors of `p` and the mark of its enable parameter. A modulation patch has
/// no mark: its colors tell whether it is on.
fn look(
    params: &impl ParamReader,
    p: &ParamView,
    style: &TuiStyle,
) -> (TuiStyle, Option<&'static str>) {
    let Some(enable) = p.enable.filter(|_| p.role == ThemeRole::Modulation) else {
        return (*style, enable_mark(params, p.enable));
    };
    let (label, rest) = if params.normalized(enable) >= 0.5 {
        (style.modulation, style.modulation)
    } else {
        (style.modulation_off, style.inactive)
    };
    let style = TuiStyle {
        label,
        value: rest,
        indicator: rest,
        ..*style
    };
    (style, None)
}

/// A knob or a vertical slider in `area`: label above, value below.
pub fn render_primary(
    buf: &mut Buffer,
    area: Rect,
    p: &ParamView,
    params: &impl ParamReader,
    focused: bool,
    style: &TuiStyle,
) {
    let (_, height) = primary_size(p.render);
    if area.height < height {
        return;
    }
    let (style, mark) = look(params, p, style);
    let style = &style;
    let label = if focused {
        style.label_focus
    } else {
        style.label
    };
    let shown = !matches!(
        p.label_mode,
        RenderableLabelMode::Hidden | RenderableLabelMode::Nospace
    );
    // Without a label the focus must still be seen.
    if shown || focused {
        text(buf, row(area, 0), &p.label, label, true);
    }
    let body = Rect {
        y: area.y + 1,
        height: height - 2,
        ..area
    };
    let value = params.normalized(p.param).clamp(0.0, 1.0);
    match p.render {
        ParamRenderType::SliderVertical => {
            vertical_bar(buf, body, value, style);
            if let Some(mark) = mark {
                text(
                    buf,
                    after(row(body, 0), area.width / 2 + 2),
                    mark,
                    style.value,
                    false,
                );
            }
        }
        ParamRenderType::KnobSmall => {
            knob(buf, body, &KNOB_SMALL, value, mark, style);
        }
        _ => knob(buf, body, &KNOB_LARGE, value, mark, style),
    }
    text(
        buf,
        row(area, height - 1),
        &value_text(params, p),
        style.value,
        true,
    );
}

/// Two columns, filled from below by half rows.
fn vertical_bar(buf: &mut Buffer, area: Rect, value: f32, style: &TuiStyle) {
    let halves = (value * f32::from(2 * area.height)).round() as u16;
    let bar = after(area, (area.width.saturating_sub(2)) / 2);
    for i in 0..area.height {
        let below = 2 * (area.height - 1 - i);
        let (symbol, style) = match halves.saturating_sub(below) {
            0 => ("░░", style.inactive),
            1 => ("▄▄", style.indicator),
            _ => ("██", style.indicator),
        };
        buf.set_stringn(bar.x, area.y + i, symbol, bar.width as usize, style);
    }
}

/// One of the pictures of a knob, with its pointer and its center colored.
fn knob<const N: usize>(
    buf: &mut Buffer,
    area: Rect,
    pictures: &[[&str; N]; 21],
    value: f32,
    mark: Option<&str>,
    style: &TuiStyle,
) {
    let picture = &pictures[(value * 20.0).round() as usize];
    let width = picture[0].chars().count() as u16;
    let x = area.x + area.width.saturating_sub(width) / 2;
    for (i, line) in picture.iter().enumerate() {
        for (j, symbol) in line.chars().enumerate() {
            let position = (x + j as u16, area.y + i as u16);
            let Some(cell) = buf.cell_mut(position) else {
                continue;
            };
            // Top and bottom are lines, the sides bars: a line elsewhere is the
            // pointer.
            let side = j == 0 || j + 1 == width as usize;
            let inside = i > 0 && i + 1 < N;
            let pointer = match symbol {
                '/' | '\\' | '╱' | '╲' | '|' => true,
                '─' => side || inside,
                _ => false,
            };
            match (symbol, mark) {
                ('·', Some(mark)) => cell.set_symbol(mark).set_style(style.value),
                ('·', None) => cell.set_char(symbol).set_style(style.value),
                _ if pointer => cell.set_char(symbol).set_style(style.indicator),
                _ => cell.set_char(symbol),
            };
        }
    }
}

/// The label of `p` on a row, with the mark of its enable parameter.
pub(super) fn row_label(params: &impl ParamReader, p: &ParamView, style: &TuiStyle) -> String {
    match look(params, p, style).1 {
        Some(mark) => format!("{mark} {}", p.label),
        None => p.label.clone(),
    }
}

/// Columns that `p` needs after its label on a row of `width` columns, whatever
/// its value: a label may take the others. `least`: of the label.
pub(super) fn row_need(params: &impl ParamReader, p: &ParamView, width: u16, least: u16) -> u16 {
    let texts = || {
        let steps = params.step_count(p.param).unwrap_or(0).max(1);
        let shown = (0..=steps).filter(|i| !p.hidden_choices.contains(i));
        let texts = shown.map(|i| choice_text(params, p, i, steps).chars().count() as u16);
        texts.collect::<Vec<u16>>()
    };
    // All of them, or the current one.
    let all_or_one = |all: u16| {
        if all <= width.saturating_sub(least + 2) {
            all
        } else {
            texts().into_iter().max().unwrap_or(0)
        }
    };
    match p.render {
        ParamRenderType::SliderHorizontal if width >= ROW_WITH_VALUE => {
            ROW_WITH_VALUE - LABEL_WIDTH - 2
        }
        // Beside a knob the value alone will do.
        ParamRenderType::SliderHorizontal if least == LABEL_WIDTH => BAR_WITH_VALUE + 2,
        // "0.315"
        ParamRenderType::SliderHorizontal => 5,
        ParamRenderType::SingleSwitch => 3,
        ParamRenderType::DoubleSwitch if is_off_on(params, p) => 5,
        ParamRenderType::DoubleSwitch => all_or_one(texts().iter().sum::<u16>() + 7),
        ParamRenderType::Segmented => {
            let texts = texts();
            all_or_one(texts.iter().sum::<u16>() + texts.len() as u16 - 1)
        }
        _ => match params.kind(p.param) {
            ParamKind::Bool | ParamKind::Enum => texts().into_iter().max().unwrap_or(0),
            _ => VALUE_WIDTH,
        },
    }
}

/// The two values are Off and On.
fn is_off_on(params: &impl ParamReader, p: &ParamView) -> bool {
    let is = |i, text| choice_text(params, p, i, 1).eq_ignore_ascii_case(text);
    is(0, "off") && is(1, "on")
}

/// `name` in `width` columns and the colon. Returns what is left of `area`.
fn label(
    buf: &mut Buffer,
    area: Rect,
    name: &str,
    width: u16,
    name_style: Style,
    style: &TuiStyle,
) -> Rect {
    let column = Rect {
        width: width.min(area.width),
        ..area
    };
    buf.set_style(column, name_style);
    text(buf, column, name, name_style, false);
    text(buf, after(area, width), ":", style.label, false);
    after(area, width + 2)
}

/// A parameter on the first row of `area`: label, then text, bar, switch or
/// segments. `label_width`: columns of the label, [`LABEL_WIDTH`] or more.
pub fn render_row(
    buf: &mut Buffer,
    area: Rect,
    p: &ParamView,
    params: &impl ParamReader,
    focused: bool,
    label_width: u16,
    style: &TuiStyle,
) {
    let name = row_label(params, p, style);
    let (style, _) = look(params, p, style);
    let style = &style;
    let area = row(area, 0);
    let mut rest = area;
    let shown = !matches!(
        p.label_mode,
        RenderableLabelMode::Hidden | RenderableLabelMode::Nospace
    );
    if shown || focused {
        let label_style = if focused {
            style.label_focus
        } else {
            style.label
        };
        rest = label(buf, area, &name, label_width, label_style, style);
    }

    let value = params.normalized(p.param).clamp(0.0, 1.0);
    match p.render {
        ParamRenderType::SliderHorizontal => {
            let shown = value_text(params, p);
            let value_width = VALUE_WIDTH.max(shown.chars().count() as u16);
            let with_value = area.width >= ROW_WITH_VALUE;
            let others = if with_value { value_width + 3 } else { 2 };
            let room = rest.width.saturating_sub(others);
            let is_bar = room >= BAR_MIN_WIDTH;
            if is_bar {
                let n = bar(buf, rest, value, room.min(BAR_WIDTH), style);
                rest = after(rest, n + 1);
            }
            if with_value || !is_bar {
                text(buf, rest, &shown, style.value, false);
            }
        }
        ParamRenderType::SingleSwitch => {
            let on = value >= 0.5;
            let (symbol, style) = if on {
                ("[■]", style.indicator)
            } else {
                ("[□]", style.value)
            };
            text(buf, rest, symbol, style, false);
        }
        ParamRenderType::DoubleSwitch => {
            double_switch(buf, rest, p, params, value >= 0.5, style);
        }
        ParamRenderType::Segmented => segments(buf, rest, p, params, value, style),
        // `Text`, and what has no row of its own: a knob never gets here.
        _ => {
            text(buf, rest, &value_text(params, p), style.value, false);
        }
    }
}

/// Off and On need no texts, the square tells them apart; two other values have
/// theirs on the sides, or only the current one if they do not fit.
fn double_switch(
    buf: &mut Buffer,
    area: Rect,
    p: &ParamView,
    params: &impl ParamReader,
    is_on: bool,
    style: &TuiStyle,
) {
    let (off, on) = (choice_text(params, p, 0, 1), choice_text(params, p, 1, 1));
    if is_off_on(params, p) {
        let (symbol, style) = if is_on {
            ("[  ■]", style.indicator)
        } else {
            ("[□  ]", style.value)
        };
        text(buf, area, symbol, style, false);
        return;
    }
    let switch = if is_on { "[  ■]" } else { "[■  ]" };
    if off.chars().count() + on.chars().count() + 7 > area.width as usize {
        let current = if is_on { on } else { off };
        text(buf, area, &current, style.value, false);
        return;
    }
    let of = |active| if active { style.value } else { style.inactive };
    let mut rest = area;
    for (s, style) in [
        (off.as_str(), of(!is_on)),
        (switch, style.indicator),
        (on.as_str(), of(is_on)),
    ] {
        let n = text(buf, rest, s, style, false);
        rest = after(rest, n + 1);
    }
}

fn status_style(status: Option<ValueStatus>, none: Style, style: &TuiStyle) -> Style {
    match status {
        None => none,
        Some(ValueStatus::Normal) => style.normal,
        Some(ValueStatus::Warning) => style.warning,
        Some(ValueStatus::Critical) => style.critical,
    }
}

/// A light, on the first column of `area`.
pub fn render_led(buf: &mut Buffer, area: Rect, reading: &Reading, style: &TuiStyle) {
    let color = status_style(reading.status, style.inactive, style);
    text(buf, area, "●", color, false);
}

/// A read-only value on the first row of `area`: label, then text, light or
/// bars, one beside the other. `compact`: beside a knob.
pub fn render_value(
    buf: &mut Buffer,
    area: Rect,
    v: &ValueView,
    label_width: u16,
    style: &TuiStyle,
) {
    let area = row(area, 0);
    let mut rest = area;
    if v.label_mode == RenderableLabelMode::Left {
        rest = label(buf, area, &v.label, label_width, style.label, style);
    }
    let Some(reading) = &v.reading else {
        return;
    };
    match v.render {
        ValueRenderType::Text => {
            let color = status_style(reading.status, style.value, style);
            text(buf, rest, &reading.text, color, false);
        }
        ValueRenderType::Led => render_led(buf, rest, reading, style),
        ValueRenderType::Meter => {
            let n = reading.levels.len().max(1) as u16;
            let width = (rest.width.saturating_sub(n - 1) / n).min(BAR_WIDTH);
            for level in &reading.levels {
                let column = |part: f32| (part.clamp(0.0, 1.0) * f32::from(width)).round() as u16;
                let filled = column(level.level);
                let color = status_style(Some(level.status), style.value, style);
                let cells = Rect { width, ..rest };
                text(buf, cells, &"━".repeat(filled as usize), color, false);
                let empty = "─".repeat((width - filled) as usize);
                text(buf, after(cells, filled), &empty, style.inactive, false);
                if let Some(peak) = level.peak {
                    let at = column(peak).saturating_sub(1);
                    text(buf, after(cells, at), "┃", style.value, false);
                }
                rest = after(rest, width + 1);
            }
        }
    }
}

/// `[━━━┃───]`, `width` columns without the ends. Returns the columns taken.
fn bar(buf: &mut Buffer, area: Rect, value: f32, width: u16, style: &TuiStyle) -> u16 {
    let cursor = (value * f32::from(width - 1)).round() as u16;
    let part = |symbol: &str, n: u16| symbol.repeat(n as usize);
    let mut x = area.x;
    for (s, style) in [
        ("[".to_string(), style.inactive),
        (part("━", cursor), style.indicator),
        ("┃".to_string(), style.value),
        (part("─", width - 1 - cursor), style.inactive),
        ("]".to_string(), style.inactive),
    ] {
        x = buf.set_stringn(x, area.y, s, width as usize, style).0;
    }
    width + 2
}

/// The values side by side, the current one highlighted; only that one if they
/// do not fit.
fn segments(
    buf: &mut Buffer,
    area: Rect,
    p: &ParamView,
    params: &impl ParamReader,
    value: f32,
    style: &TuiStyle,
) {
    let steps = params.step_count(p.param).unwrap_or(0).max(1);
    let current = (value * steps as f32).round() as usize;
    let texts: Vec<(usize, String)> = (0..=steps)
        .filter(|i| !p.hidden_choices.contains(i))
        .map(|i| (i, choice_text(params, p, i, steps)))
        .collect();
    let all: usize = texts.iter().map(|(_, t)| t.chars().count() + 1).sum();
    if all > area.width as usize + 1 {
        text(buf, area, &value_text(params, p), style.value, false);
        return;
    }
    let mut rest = area;
    for (i, s) in &texts {
        let style = if *i == current {
            style.value
        } else {
            style.inactive
        };
        let n = text(buf, rest, s, style, false);
        rest = after(rest, n + 1);
    }
}

/// Where the focus is in a list or in a frequency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowFocus {
    Elsewhere,
    /// On the whole of it: the label is highlighted.
    Row,
    /// Inside, on this part.
    Part(usize),
}

/// Several bools on the first row of `area`: those that are on are highlighted,
/// and the ones heard for a half or more have the color of an indicator.
pub fn render_multi_select(
    buf: &mut Buffer,
    area: Rect,
    m: &MultiSelectView,
    params: &impl ParamReader,
    label_width: u16,
    focus: RowFocus,
    style: &TuiStyle,
) {
    let buttons = m.buttons.iter().enumerate().map(|(i, (p, text))| {
        let on = params.normalized(*p) >= 0.5;
        (text.clone(), button_style(on, i, m.value.as_ref(), style))
    });
    let rest = list_label(buf, area, &m.label, m.label_mode, label_width, focus, style);
    parts(buf, rest, buttons.collect(), focus, style);
}

/// As [`render_multi_select`], the choices of an ordered list: those that are on
/// in their `order`, then the others.
pub fn render_ordered_select(
    buf: &mut Buffer,
    area: Rect,
    o: &OrderedSelectView,
    order: &Order,
    label_width: u16,
    focus: RowFocus,
    style: &TuiStyle,
) {
    let buttons = order.items().iter().map(|&c| {
        let color = button_style(order.is_on(c), c - 1, o.value.as_ref(), style);
        (o.choices[c].text.clone(), color)
    });
    let rest = list_label(buf, area, &o.label, o.label_mode, label_width, focus, style);
    parts(buf, rest, buttons.collect(), focus, style);
}

/// The text of each part of `p`, empty for one without its scale.
pub(super) fn pitch_texts(p: &PitchView, params: &impl ParamReader) -> Vec<String> {
    let choice = |f: PitchField| f.shown().map(|c| c.text.clone());
    let text = |kind| match kind {
        PitchPartKind::Note => p.note_field(params).and_then(choice),
        PitchPartKind::Octave => p.octave_field(params).and_then(choice),
        PitchPartKind::Cents => p.cents_text(params),
    };
    let texts = p.parts().map(|(kind, _)| text(kind).unwrap_or_default());
    texts.collect()
}

/// A frequency on the first row of `area`, "G 4 +12 c".
pub fn render_pitch(
    buf: &mut Buffer,
    area: Rect,
    p: &PitchView,
    params: &impl ParamReader,
    label_width: u16,
    focus: RowFocus,
    style: &TuiStyle,
) {
    let color = if p.dimmed {
        style.inactive
    } else {
        style.value
    };
    let rest = list_label(buf, area, &p.label, p.label_mode, label_width, focus, style);
    let texts = pitch_texts(p, params).into_iter().map(|s| (s, color));
    parts(buf, rest, texts.collect(), focus, style);
}

/// What is left of the first row of `area` after the label; as for a parameter,
/// a hidden one is shown with the focus.
fn list_label(
    buf: &mut Buffer,
    area: Rect,
    name: &str,
    mode: RenderableLabelMode,
    label_width: u16,
    focus: RowFocus,
    style: &TuiStyle,
) -> Rect {
    let area = row(area, 0);
    if mode != RenderableLabelMode::Left && focus == RowFocus::Elsewhere {
        return area;
    }
    let color = if focus == RowFocus::Row {
        style.label_focus
    } else {
        style.label
    };
    label(buf, area, name, label_width, color, style)
}

/// Of a button: whether it is on, and how much of level `index` is heard.
fn button_style(on: bool, index: usize, value: Option<&NamedValue>, style: &TuiStyle) -> Style {
    let reading = value.and_then(|v| v.reading.as_ref());
    let level = reading.and_then(|r| r.levels.get(index));
    match on {
        false => style.inactive,
        true if level.is_some_and(|l| l.level >= 0.5) => style.indicator,
        true => style.value,
    }
}

/// Texts one after the other. If they do not fit, the first ones are left out
/// until the one in focus is there.
fn parts(
    buf: &mut Buffer,
    area: Rect,
    texts: Vec<(String, Style)>,
    focus: RowFocus,
    style: &TuiStyle,
) {
    let mut first = 0;
    if let RowFocus::Part(at) = focus {
        let width = |(s, _): &(String, Style)| s.chars().count() + 1;
        let end = (at + 1).min(texts.len());
        // The space after the last one is not needed.
        while first + 1 < end
            && texts[first..end].iter().map(width).sum::<usize>() > area.width as usize + 1
        {
            first += 1;
        }
    }
    let mut rest = area;
    for (i, (s, color)) in texts.iter().enumerate().skip(first) {
        if s.is_empty() {
            continue;
        }
        let color = if focus == RowFocus::Part(i) {
            style.label_focus
        } else {
            *color
        };
        let n = text(buf, rest, s, color, false);
        rest = after(rest, n + 1);
    }
}

// The pictures of srsynth, from the lowest value to the highest.

#[rustfmt::skip]
const KNOB_LARGE: [[&str; 4]; 21] = [
    // Left (0-4)
    [
        "╭───────╮",
        "│   ·   │",
        "│  ╱    │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│   ·   │",
        "│ /     │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│   ·   │",
        "│/      │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│/  ·   │",
        "│       │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│── ·   │",
        "│       │",
        "╰───────╯",
    ],
    // Center-left (5-9)
    [
        "╭───────╮",
        "│\\  ·   │",
        "│       │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│\\      │",
        "│   ·   │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│ \\     │",
        "│   ·   │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│  \\    │",
        "│   ·   │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│   \\   │",
        "│   ·   │",
        "╰───────╯",
    ],
    // Center (10)
    [
        "╭───────╮",
        "│   |   │",
        "│   ·   │",
        "╰───────╯",
    ],
    // Center-right (11-15)
    [
        "╭───────╮",
        "│   /   │",
        "│   ·   │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│    /  │",
        "│   ·   │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│     / │",
        "│   ·   │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│      /│",
        "│   ·   │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│       │",
        "│   ·  /│",
        "╰───────╯",
    ],
    // Right (16-20)
    [
        "╭───────╮",
        "│   · ──│",
        "│       │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│   ·  \\│",
        "│       │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│   ·   │",
        "│      \\│",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│   ·   │",
        "│     \\ │",
        "╰───────╯",
    ],
    [
        "╭───────╮",
        "│   ·   │",
        "│    ╲  │",
        "╰───────╯",
    ],
];

#[rustfmt::skip]
const KNOB_SMALL: [[&str; 3]; 21] = [
        // Left (0-4)
        ["╭────╮",
         "│  · │",
         "╰─╱──╯"],
        ["╭────╮",
         "│  · │",
         "╰/───╯"],
        ["╭────╮",
         "│  · │",
         "/────╯"],
        ["╭────╮",
         "/  · │",
         "╰────╯"],
        ["╭────╮",
         "─  · │",
         "╰────╯"],

        // Center-left (5-9)
        ["╭────╮",
         "\\  · │",
         "╰────╯"],
        ["\\────╮",
         "│  · │",
         "╰────╯"],
        ["╭\\───╮",
         "│  · │",
         "╰────╯"],
        ["╭─\\──╮",
         "│  · │",
         "╰────╯"],
        ["╭──\\─╮",
         "│  · │",
         "╰────╯"],

        // Center (10)
        ["╭──|─╮",
         "│  · │",
         "╰────╯"],

        // Center-right (11-15)
        ["╭──/─╮",
         "│  · │",
         "╰────╯"],
        ["╭───/╮",
         "│  · │",
         "╰────╯"],
        ["╭───/╮",
         "│  · │",
         "╰────╯"],
        ["╭────/",
         "│  · │",
         "╰────╯"],
        ["╭────╮",
         "│  · /",
         "╰────╯"],

        // Right (16-20)
        ["╭────╮",
         "│  · ─",
         "╰────╯"],
        ["╭────╮",
         "│  · \\",
         "╰────╯"],
        ["╭────╮",
         "│  · │",
         "╰────\\"],
        ["╭────╮",
         "│  · │",
         "╰───\\╯"],
        ["╭────╮",
         "│  · │",
         "╰───╲╯"],
];
