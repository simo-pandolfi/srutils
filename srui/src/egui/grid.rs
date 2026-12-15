// srui - common UI for nice-plug plugins
// Copyright (c) 2026 Simone Pandolfi
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Where the slots of a view go in a window (srsynth `gui/grid_layout.rs`,
//! `compute_grid_layout`).
//!
//! Every row is on the same grid of equal units. The fullest row, the one with
//! the most `width_units`, takes the whole width and sets the unit: slots of
//! different rows start on the same columns, and shorter rows end earlier. The
//! rows share the height by their weight.

use egui::{Pos2, Rect, Vec2};

use super::slot_layout::SlotLayout;
use super::slot_metrics::GridMetrics;
use crate::ui::view::View;

/// Narrowest slot, in units.
const MIN_UNITS: f32 = 0.5;

/// The rect of each slot of `view` in an area of `size` points, by rows, from
/// the top left corner of the area.
pub fn slot_rects(
    view: &View,
    size: Vec2,
    metrics: &GridMetrics,
    layout: &SlotLayout,
) -> Vec<Vec<Rect>> {
    let units = |units: f32| units.max(MIN_UNITS);
    let fullest = view
        .rows
        .iter()
        .map(|r| r.slots.iter().map(|s| units(s.width_units)).sum::<f32>())
        .fold(0.0, f32::max);
    if fullest <= 0.0 {
        return Vec::new();
    }

    let left = f32::from(layout.slot_padding.left);
    // From the edge of a slot to the cell of the next one. It is taken from
    // inside the cells, so the columns of different rows stay in line.
    let gap = f32::from(layout.slot_padding.right) + layout.slot_border_width;
    let width = (size.x - metrics.safety_margin - left).max(0.0);
    // The last slot of the fullest row ends at `width`, its gap outside.
    let unit = (width + gap) / fullest;

    let spaces = metrics.row_spacing * (view.rows.len() - 1) as f32;
    let height = (size.y - spaces).max(0.0);
    let weights: f32 = view.rows.iter().map(|r| r.weight).sum();

    let mut y = 0.0;
    view.rows
        .iter()
        .map(|row| {
            let row_height = height * row.weight / weights;
            let mut x = left;
            let rects = row
                .slots
                .iter()
                .map(|slot| {
                    let cell = units(slot.width_units) * unit;
                    let size = Vec2::new(
                        (cell - gap).max(0.0),
                        (row_height - layout.slot_border_width).max(0.0),
                    );
                    let rect = Rect::from_min_size(Pos2::new(x, y), size);
                    x += cell;
                    rect
                })
                .collect();
            y += row_height + metrics.row_spacing;
            rects
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::egui::slot_metrics::SlotMetrics;
    use crate::egui::theme::Theme;
    use crate::ui::view::{Row, Slot, SlotContent};

    fn view(rows: &[(f32, &[f32])]) -> View {
        let slot = |width_units: &f32| Slot {
            name: String::new(),
            title: String::new(),
            width_units: *width_units,
            enable_wrap: false,
            content: SlotContent::Items(Vec::new()),
        };
        View {
            name: String::new(),
            rows: rows
                .iter()
                .map(|(weight, slots)| Row {
                    weight: *weight,
                    slots: slots.iter().map(slot).collect(),
                })
                .collect(),
        }
    }

    #[test]
    fn rows_share_columns_and_height() {
        let grid = SlotMetrics::from_slot_width(300.0).grid;
        let layout = SlotLayout::from_theme(&Theme::dark());
        let size = Vec2::new(813.0, 406.0);
        // The second row is the fullest: 4 units in 813 - 10 - 3 + 4 points.
        let v = view(&[(3.0, &[1.0, 2.0]), (1.0, &[1.0, 1.0, 2.0])]);
        let r = slot_rects(&v, size, &grid, &layout);

        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-3, "{a} {b}");
        near(r[0][0].min.x, 3.0);
        near(r[0][0].width(), 201.0 - 4.0);
        // Same columns, and the fullest row ends at the safety margin.
        near(r[0][1].min.x, r[1][1].min.x);
        near(r[1][2].max.x, 803.0);
        // 400 points of height, 3 to 1, each less the border.
        near(r[0][0].height(), 299.0);
        near(r[1][0].min.y, 306.0);
        near(r[1][0].height(), 99.0);

        // No room: no negative sizes.
        for rect in slot_rects(&v, Vec2::ZERO, &grid, &layout).concat() {
            assert!(rect.width() >= 0.0 && rect.height() >= 0.0, "{rect:?}");
        }
        assert!(slot_rects(&View::default(), size, &grid, &layout).is_empty());
    }
}
