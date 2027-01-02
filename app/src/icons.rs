// SPDX-License-Identifier: GPL-3.0-or-later
//! Golden-ratio symbolic icons for the calculator toolbar, drawn in the theme's current ink.

use std::f64::consts::PI;

use gtk::accessible::Property;
use gtk::cairo;
use gtk::prelude::*;

/// The three tools on the right of the calculator bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Scientific row: `π / √`.
    Scientific,
    /// Unit converter: graduated horizontal ruler.
    Units,
    /// Earlier sums: counter-clockwise history clock.
    History,
}

/// Fibonacci icon size (21 px inside a 44×44 touch button) and golden stroke weight.
const SIZE: i32 = 21;
const STROKE: f64 = 1.618;

/// A round 44×44 toggle button carrying one crisp Beonux vector icon.
#[must_use]
pub fn toggle(tool: Tool, name: &str, action: &str) -> gtk::ToggleButton {
    let icon = gtk::DrawingArea::builder()
        .content_width(SIZE)
        .content_height(SIZE)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();
    icon.set_draw_func(move |area, cr, width, height| draw(area, cr, width, height, tool));
    let button = gtk::ToggleButton::builder()
        .child(&icon)
        .css_classes(["round", "calc-tool"])
        .valign(gtk::Align::Center)
        .halign(gtk::Align::Center)
        .action_name(action)
        .tooltip_text(name)
        .build();
    button.update_property(&[Property::Label(name)]);
    button
}

fn draw(area: &gtk::DrawingArea, cr: &cairo::Context, width: i32, height: i32, tool: Tool) {
    let ink = area.color();
    cr.set_source_rgba(
        f64::from(ink.red()),
        f64::from(ink.green()),
        f64::from(ink.blue()),
        f64::from(ink.alpha()),
    );
    let side = f64::from(width.min(height));
    cr.translate((f64::from(width) - side) / 2.0, (f64::from(height) - side) / 2.0);
    cr.scale(side / f64::from(SIZE), side / f64::from(SIZE));
    cr.set_line_width(STROKE);
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    match tool {
        Tool::Scientific => draw_scientific(cr),
        Tool::Units => draw_ruler(cr),
        Tool::History => draw_history(cr),
    }
    let _ = cr.stroke();
}

/// `π / √`: diagonal divider separating pi (top-left) and square root (bottom-right).
fn draw_scientific(cr: &cairo::Context) {
    // Golden diagonal slash.
    cr.move_to(5.8, 16.8);
    cr.line_to(15.2, 4.2);
    // π (top-left).
    cr.move_to(2.4, 4.6);
    cr.line_to(9.4, 4.6);
    cr.move_to(4.4, 4.6);
    cr.line_to(4.0, 9.6);
    cr.move_to(7.5, 4.6);
    cr.line_to(7.5, 9.0);
    cr.line_to(8.5, 9.5);
    // √ (bottom-right).
    cr.move_to(10.8, 14.4);
    cr.line_to(12.0, 14.4);
    cr.line_to(13.2, 17.6);
    cr.line_to(15.0, 11.6);
    cr.line_to(18.8, 11.6);
}

/// Horizontal ruler with golden-proportioned tick marks.
fn draw_ruler(cr: &cairo::Context) {
    let (x, y, w, h, r) = (1.8, 6.2, 17.4, 8.6, 2.2);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, 3.0 * PI / 2.0);
    cr.close_path();
    // Alternating short (2.6) and long (4.2, ratio 1.615) graduation ticks.
    for (tx, len) in [(5.3, 2.6), (8.7, 4.2), (12.1, 2.6), (15.5, 4.2)] {
        cr.move_to(tx, y);
        cr.line_to(tx, y + len);
    }
}

/// Counter-clockwise history arc with clock hands.
fn draw_history(cr: &cairo::Context) {
    let (cx, cy, r) = (11.0, 10.5, 7.1);
    // Circular arc leaving top-left open for the counter-clockwise arrowhead.
    cr.new_sub_path();
    cr.arc(cx, cy, r, -0.78 * PI, 0.88 * PI);
    // Arrowhead at the start of the counter-clockwise sweep.
    let (ax, ay) = (cx + r * (-0.78 * PI).cos(), cy + r * (-0.78 * PI).sin());
    cr.move_to(ax - 0.6, ay - 2.8);
    cr.line_to(ax, ay);
    cr.line_to(ax + 2.9, ay - 0.2);
    // Clock hands (golden ratio 4.3 : 2.7).
    cr.move_to(cx, cy - 4.3);
    cr.line_to(cx, cy);
    cr.line_to(cx + 2.6, cy + 1.6);
}
