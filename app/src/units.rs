// SPDX-License-Identifier: GPL-3.0-or-later
//! The three lists that turn an answer into another unit.

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

use beonux_calculator_core::{Kind, UNITS, Unit};
use beonux_look::choice::Choice;
use gtk::prelude::*;

use crate::words::{KINDS, say, unit};

/// What is measured, from which unit, and to which one.
#[derive(Debug, Clone)]
pub struct Units {
    /// Everything.
    pub all: gtk::Box,
    lists: Rc<Lists>,
}

struct Lists {
    kind: OnceCell<Choice>,
    /// The two units, from and to. Another kind has other ones.
    units: RefCell<Vec<Choice>>,
    /// The places of both.
    rooms: [gtk::Box; 2],
    changed: Box<dyn Fn()>,
}

impl std::fmt::Debug for Lists {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Lists").field(&self.units).finish()
    }
}

impl Units {
    /// Lists that say when another unit was chosen.
    pub fn new(changed: impl Fn() + 'static) -> Self {
        let lists = Rc::new(Lists {
            kind: OnceCell::new(),
            units: RefCell::default(),
            rooms: [(); 2].map(|()| gtk::Box::builder().hexpand(true).build()),
            changed: Box::new(changed),
        });
        let kinds: Vec<String> = KINDS.iter().map(|(_, name)| say(name)).collect();
        let on = Rc::downgrade(&lists);
        let kind = Choice::new(&say("What is measured"), &kinds, 0, move |at| {
            on.upgrade().iter().for_each(|lists| lists.fill(at));
        });
        kind.widen();
        let swap = beonux_look::button::round("emblem-synchronizing-symbolic", &say("Swap both units"));
        let on = Rc::downgrade(&lists);
        swap.connect_clicked(move |_| on.upgrade().iter().for_each(|lists| lists.swap()));
        let pair = gtk::Box::builder().spacing(8).build();
        pair.append(&lists.rooms[0]);
        pair.append(&swap);
        pair.append(&lists.rooms[1]);
        let all = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["units"])
            .visible(false)
            .build();
        all.append(&kind.button);
        all.append(&pair);
        lists.kind.set(kind).expect("it is set once");
        lists.fill(0);
        Self { all, lists }
    }

    /// Both units, while the lists are shown.
    pub fn chosen(&self) -> Option<(&'static Unit, &'static Unit)> {
        self.all.get_visible().then(|| self.lists.chosen())
    }
}

impl Lists {
    /// The units of this kind, the first two of them to begin with.
    fn fill(self: &Rc<Self>, kind: usize) {
        let names: Vec<String> = known(kind).map(|one| say(&unit(one.key))).collect();
        let titles = [say("From this unit"), say("To this unit")];
        let units = titles
            .iter()
            .zip(&self.rooms)
            .enumerate()
            .map(|(first, (title, room))| {
                let on = Rc::downgrade(self);
                let choice = Choice::new(title, &names, first, move |_| {
                    on.upgrade().iter().for_each(|lists| (lists.changed)());
                });
                choice.widen();
                room.first_child().iter().for_each(|old| room.remove(old));
                room.append(&choice.button);
                choice
            });
        let units = units.collect();
        self.units.replace(units);
        (self.changed)();
    }

    fn swap(&self) {
        let places = self.places();
        let units = self.units.borrow();
        units[0].choose(places[1]);
        units[1].choose(places[0]);
        (self.changed)();
    }

    fn places(&self) -> [usize; 2] {
        let units = self.units.borrow();
        [units[0].chosen(), units[1].chosen()]
    }

    fn chosen(&self) -> (&'static Unit, &'static Unit) {
        let kind = self.kind.get().map_or(0, Choice::chosen);
        let [from, to] = self
            .places()
            .map(|at| known(kind).nth(at).expect("the list has a line for each unit"));
        (from, to)
    }
}

/// The units of the kind at this place of the list.
fn known(kind: usize) -> impl Iterator<Item = &'static Unit> {
    let kind = KINDS.get(kind).map_or(Kind::Length, |(kind, _)| *kind);
    UNITS.iter().filter(move |one| one.kind == kind)
}
