// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys below the answer, in the order that every calculator has.

use beonux_calculator_core::Signs;
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::words::say;

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// It writes this.
    Sign(char),
    /// It writes the sign between the whole part and the rest.
    Point,
    /// It begins a new sum.
    Clear,
    /// It takes the last sign away.
    Back,
    /// It puts the number on the other side of zero.
    Side,
    /// It ends the sum.
    Equals,
}

/// Four in a row. The first row is only there when the person asks for it.
const ROWS: [[Key; 4]; 6] = [
    [Key::Sign('('), Key::Sign(')'), Key::Sign('√'), Key::Sign('^')],
    [Key::Clear, Key::Back, Key::Sign('%'), Key::Sign('÷')],
    [Key::Sign('7'), Key::Sign('8'), Key::Sign('9'), Key::Sign('×')],
    [Key::Sign('4'), Key::Sign('5'), Key::Sign('6'), Key::Sign('−')],
    [Key::Sign('1'), Key::Sign('2'), Key::Sign('3'), Key::Sign('+')],
    [Key::Side, Key::Sign('0'), Key::Point, Key::Equals],
];

/// What a screen reader says for a key that is no digit.
pub const NAMES: [(Key, &str); 14] = [
    (Key::Sign('('), "Open the bracket"),
    (Key::Sign(')'), "Close the bracket"),
    (Key::Sign('√'), "Square root"),
    (Key::Sign('^'), "To the power of"),
    (Key::Clear, "Clear"),
    (Key::Back, "Delete"),
    (Key::Sign('%'), "Percent"),
    (Key::Sign('÷'), "Divided by"),
    (Key::Sign('×'), "Times"),
    (Key::Sign('−'), "Minus"),
    (Key::Sign('+'), "Plus"),
    (Key::Side, "Change the sign"),
    (Key::Point, "Decimal point"),
    (Key::Equals, "Equals"),
];

/// The keys and the row that can be added.
#[derive(Debug)]
pub struct Keys {
    /// Everything.
    pub all: gtk::Box,
    /// Brackets, root and power.
    pub more: gtk::Box,
}

impl Keys {
    /// Keys that tell `press` what was pressed.
    pub fn new(signs: Signs, press: impl Fn(Key) + Clone + 'static) -> Self {
        let all = gtk::Box::new(gtk::Orientation::Vertical, 5);
        all.add_css_class("keys");
        let mut rows = ROWS.map(|row| {
            let line = gtk::Box::builder().spacing(5).homogeneous(true).vexpand(true).build();
            for key in row {
                let button = button(key, signs);
                let press = press.clone();
                button.connect_clicked(move |_| press(key));
                line.append(&button);
            }
            all.append(&line);
            line
        });
        rows[0].set_visible(false);
        let more = std::mem::take(&mut rows[0]);
        Self { all, more }
    }
}

fn button(key: Key, signs: Signs) -> gtk::Button {
    let button = gtk::Button::builder()
        // The person goes on typing in the sum after a click.
        .focus_on_click(false)
        .hexpand(true)
        .css_classes(["key", class(key)])
        .build();
    match key {
        Key::Back => button.set_icon_name("edit-clear-symbolic"),
        Key::Sign('^') => button.set_label("xʸ"),
        Key::Sign(sign) => button.set_label(&sign.to_string()),
        Key::Point => button.set_label(&signs.point.to_string()),
        Key::Clear => button.set_label("C"),
        Key::Side => button.set_label("±"),
        Key::Equals => button.set_label("="),
    }
    if let Some((_, name)) = NAMES.iter().find(|(other, _)| *other == key) {
        let name = say(name);
        button.set_tooltip_text(Some(&name));
        button.update_property(&[Property::Label(&name)]);
    }
    button
}

/// Digits, signs between two numbers, and the rest, each with a look of its own.
fn class(key: Key) -> &'static str {
    match key {
        Key::Sign('0'..='9') | Key::Point | Key::Side => "digit",
        Key::Sign('÷' | '×' | '−' | '+') => "between",
        Key::Equals => "equals",
        _ => "other",
    }
}
