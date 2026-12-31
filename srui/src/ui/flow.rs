// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! How the items of a slot flow into sections and rows, the same for every
//! toolkit (srsynth `ui_layout_packer.rs`, and `group_items` of its GUI).
//!
//! [`sections`] splits the items at each `SubSection`; [`pack`] puts those of a
//! section on rows. The toolkit gives its measures ([`FlowMetrics`]), in points
//! or in terminal columns, and places and draws the result.

use std::ops::Range;

use super::ParamRenderType;
use super::value::Reading;
use super::view::{Item, SubSection};

/// Consecutive items under a title.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Section<'a> {
    /// `None` for the items before the first `SubSection`.
    pub title: Option<&'a str>,
    /// At the right of the section before it.
    pub beside: bool,
    /// Width relative to the sections beside it.
    pub width_units: f32,
    /// The light of the title, if it has something to show.
    pub reading: Option<&'a Reading>,
    /// Not empty.
    pub items: &'a [Item],
}

/// The sections of a slot. One without items is left out, with its title.
///
/// `beside` is kept only next to a section with a title: the others have no
/// frame to stand beside.
pub fn sections<'a>(items: &'a [Item]) -> Vec<Section<'a>> {
    let mut out: Vec<Section> = Vec::new();
    let mut open: Option<&SubSection> = None;
    let mut start = 0;
    // The section just before was left out, or has no title.
    let mut alone = true;
    let mut close = |open: Option<&'a SubSection>, range: Range<usize>| {
        let empty = range.is_empty();
        if !empty {
            out.push(Section {
                title: open.map(|s| s.title.as_str()),
                beside: open.is_some_and(|s| s.beside) && !alone,
                width_units: open.map_or(1.0, |s| s.width_units),
                reading: open.and_then(|s| s.value.as_ref()?.reading.as_ref()),
                items: &items[range],
            });
        }
        alone = empty || open.is_none();
    };
    for (i, item) in items.iter().enumerate() {
        if let Item::SubSection(section) = item {
            close(open, start..i);
            open = Some(section);
            start = i + 1;
        }
    }
    close(open, start..items.len());
    out
}

impl ParamRenderType {
    /// Knobs and vertical sliders: they stand side by side on a row, and may
    /// have smaller widgets stacked at their side. The others take a row each.
    pub const fn is_primary(self) -> bool {
        matches!(
            self,
            Self::KnobSmall | Self::KnobMedium | Self::KnobLarge | Self::SliderVertical
        )
    }

    /// Most of them side by side; `None`: as many as fit. A large knob stands
    /// alone.
    const fn max_run(self) -> Option<usize> {
        match self {
            Self::KnobLarge => Some(1),
            _ => None,
        }
    }
}

/// The measures of a toolkit, in its own unit.
pub trait FlowMetrics {
    /// Smallest width of a primary widget.
    fn primary_width(&self, render: ParamRenderType) -> f32;
    /// Width that must be left beside a run of primary widgets to stack the
    /// smaller ones that follow; `None`: never beside this one.
    fn side_min_width(&self, render: ParamRenderType) -> Option<f32>;
    /// Between two primary widgets.
    fn spacing(&self) -> f32;
}

/// What goes on a row. The ranges are positions in the items given to
/// [`pack`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cluster {
    /// Primary widgets of the same kind side by side, at least one, then a
    /// stack of smaller ones beside them, possibly empty.
    Row {
        primaries: Range<usize>,
        side: Range<usize>,
    },
    /// An item on a row of its own.
    Single(usize),
}

/// Puts the items of a section on rows `width` wide.
///
/// - Consecutive primary widgets of the same kind share a row, as many as fit,
///   at least one.
/// - If enough width is left, the smaller widgets that follow are stacked beside
///   them, up to the first item that is neither a parameter nor a value.
/// - Every other item has its row.
///
/// Each item is in exactly one cluster, in order.
pub fn pack(items: &[Item], width: f32, metrics: &impl FlowMetrics) -> Vec<Cluster> {
    // How a parameter is drawn; `None` for any other item.
    let render = |i: usize| match items.get(i) {
        Some(Item::Param(p)) => Some(p.render),
        _ => None,
    };
    let is_small = |i: usize| match items.get(i) {
        Some(Item::Param(p)) => !p.render.is_primary(),
        Some(Item::Value(_)) => true,
        _ => false,
    };
    let spacing = metrics.spacing();
    let mut out = Vec::new();
    let mut i = 0;
    while i < items.len() {
        let Some(kind) = render(i).filter(|r| r.is_primary()) else {
            out.push(Cluster::Single(i));
            i += 1;
            continue;
        };

        let one = metrics.primary_width(kind);
        // `as usize` takes a negative or NaN ratio to 0.
        let fit = ((width + spacing) / (one + spacing)).floor() as usize;
        let most = kind.max_run().unwrap_or(usize::MAX).min(fit).max(1);
        let mut end = i + 1;
        while end - i < most && render(end) == Some(kind) {
            end += 1;
        }

        let run = (end - i) as f32;
        let left = width - (run * one + (run - 1.0) * spacing) - spacing;
        let mut side_end = end;
        if metrics.side_min_width(kind).is_some_and(|min| left >= min) {
            while is_small(side_end) {
                side_end += 1;
            }
        }
        out.push(Cluster::Row {
            primaries: i..end,
            side: end..side_end,
        });
        i = side_end;
    }
    out
}
