// SPDX-License-Identifier: GPL-3.0-or-later
//! The three lists that turn an answer into another unit.

use beonux_calculator_core::{Kind, UNITS, Unit};
use gtk::accessible::Property;
use gtk::prelude::*;

use crate::words::{KINDS, say, unit};

/// What is measured, from which unit, and to which one.
#[derive(Debug, Clone)]
pub struct Units {
    /// Everything.
    pub all: gtk::Box,
    kind: gtk::DropDown,
    from: gtk::DropDown,
    to: gtk::DropDown,
}

impl Units {
    /// Lists that say when another unit was chosen.
    pub fn new(changed: impl Fn() + Clone + 'static) -> Self {
        let kinds: Vec<String> = KINDS.iter().map(|(_, name)| say(name)).collect();
        let list = |name: &str, texts: &[String]| {
            let list = gtk::DropDown::builder().model(&model(texts)).hexpand(true).build();
            list.set_tooltip_text(Some(name));
            list.update_property(&[Property::Label(name)]);
            list
        };
        let (kind, from, to) = (
            list(&say("What is measured"), &kinds),
            list(&say("From this unit"), &[]),
            list(&say("To this unit"), &[]),
        );
        let swap = beonux_look::button::round("emblem-synchronizing-symbolic", &say("Swap both units"));
        let pair = gtk::Box::builder().spacing(8).build();
        pair.append(&from);
        pair.append(&swap);
        pair.append(&to);
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .css_classes(["units"])
            .visible(false)
            .build();
        all.append(&kind);
        all.append(&pair);
        let this = Self { all, kind, from, to };
        this.fill();
        let on = this.clone();
        this.kind.connect_selected_notify(move |_| on.fill());
        for list in [&this.from, &this.to] {
            let changed = changed.clone();
            list.connect_selected_notify(move |_| changed());
        }
        let on = this.clone();
        swap.connect_clicked(move |_| {
            let (from, to) = (on.from.selected(), on.to.selected());
            on.from.set_selected(to);
            on.to.set_selected(from);
        });
        this
    }

    /// The units of the kind that is chosen, the first two of them to begin with.
    fn fill(&self) {
        let names: Vec<String> = self.known().map(|one| say(&unit(one.key))).collect();
        for (list, first) in [(&self.from, 0), (&self.to, 1)] {
            list.set_model(Some(&model(&names)));
            list.set_selected(first);
        }
    }

    fn known(&self) -> impl Iterator<Item = &'static Unit> + use<> {
        let kind = KINDS
            .get(self.kind.selected() as usize)
            .map_or(Kind::Length, |(kind, _)| *kind);
        UNITS.iter().filter(move |one| one.kind == kind)
    }

    /// Both units, while the lists are shown.
    pub fn chosen(&self) -> Option<(&'static Unit, &'static Unit)> {
        let one = |list: &gtk::DropDown| self.known().nth(list.selected() as usize);
        self.all
            .get_visible()
            .then(|| Some((one(&self.from)?, one(&self.to)?)))?
    }
}

fn model(texts: &[String]) -> gtk::StringList {
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    gtk::StringList::new(&texts)
}
