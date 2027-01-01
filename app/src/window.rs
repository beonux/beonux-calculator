// SPDX-License-Identifier: GPL-3.0-or-later
//! One window: the sum, its answer, and the keys.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_calculator_core::{Fault, Typed};
use beonux_look::button::toggle;
use beonux_look::menu::Line;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::app_menu::{self, AppInfo};
use crate::keys::{Key, Keys};
use crate::past::Past;
use crate::tell::shown;
use crate::units::Units;
use crate::words::{reason, say, signs};

/// The keys of each action.
pub const KEYS: [(&str, &[&str]); 9] = [
    ("win.copy", &["<Control><Shift>c"]),
    ("win.past", &["<Control>h"]),
    ("win.units", &["<Control>u"]),
    ("win.more", &["<Control>k"]),
    ("win.forget", &["<Control><Shift>Delete"]),
    ("win.clear", &["Escape"]),
    ("win.guide", &["F1"]),
    ("window.close", &["<Control>w"]),
    ("app.quit", &["<Control>q"]),
];

/// The width and the height at first: the golden ratio.
const SIZE: (i32, i32) = (377, 610);

/// What an action does, and what one that is on or off does.
type Does = fn(&Rc<Window>);
type Shows = fn(&Rc<Window>, bool);

/// Everything in one window.
pub struct Window {
    window: gtk::ApplicationWindow,
    typed: RefCell<Typed>,
    /// The window itself is writing the sum, so nobody has typed.
    writes: Cell<bool>,
    sum: gtk::Entry,
    answer: gtk::Label,
    why: gtk::Label,
    keys: Keys,
    /// The room of a high window, above the sum.
    room: gtk::Box,
    units: Units,
    past: Past,
}

impl Window {
    /// Open a window.
    pub fn present(app: &gtk::Application) {
        let this = Rc::new_cyclic(|weak: &std::rc::Weak<Self>| {
            let on = weak.clone();
            let keys = Keys::new(signs(), move |key| on.upgrade().iter().for_each(|this| this.press(key)));
            let on = weak.clone();
            let units = Units::new(move || on.upgrade().iter().for_each(|this| this.show()));
            let past = Past::new();
            let sum = gtk::Entry::builder()
                .css_classes(["typed"])
                .xalign(1.0)
                .placeholder_text("0")
                .tooltip_text(say("Your sum"))
                .build();
            let (answer, why) = (line("answer"), line("why"));
            // So it can be marked and copied in part.
            answer.set_selectable(true);
            answer.set_can_focus(false);
            let room = gtk::Box::builder().vexpand(true).build();
            let parts: [&gtk::Widget; 6] = [
                sum.upcast_ref(),
                answer.upcast_ref(),
                why.upcast_ref(),
                units.all.upcast_ref(),
                past.all.upcast_ref(),
                keys.all.upcast_ref(),
            ];
            let window = framed(app, &room, &parts);
            Self {
                window,
                typed: RefCell::new(Typed::new(signs())),
                writes: Cell::new(false),
                sum,
                answer,
                why,
                keys,
                room,
                units,
                past,
            }
        });
        this.listen();
        this.add_actions();
        this.show();
        this.window.present();
        this.sum.grab_focus();
        // The window holds itself until it is closed.
        let held = RefCell::new(Some(this.clone()));
        this.window.connect_destroy(move |_| drop(held.take()));
    }

    /// The sum is typed, pasted or changed by hand.
    fn listen(self: &Rc<Self>) {
        let on = Rc::downgrade(self);
        let text = self.sum.delegate().expect("an entry has its text inside");
        text.connect_insert_text(move |text, new, place| {
            let Some(this) = on.upgrade().filter(|this| !this.writes.get()) else {
                return;
            };
            text.stop_signal_emission_by_name("insert-text");
            this.look();
            this.typed.borrow_mut().add(new);
            this.write();
            // GTK sets the cursor once more after this, and to this place.
            *place = text.position();
        });
        let on = Rc::downgrade(self);
        self.sum.connect_changed(move |_| {
            if let Some(this) = on.upgrade().filter(|this| !this.writes.get()) {
                this.look();
                this.show();
            }
        });
        let on = Rc::downgrade(self);
        self.sum
            .connect_activate(move |_| on.upgrade().iter().for_each(|this| this.press(Key::Equals)));
        self.hear_equals();
    }

    /// "=" ends the sum too. It is not part of one.
    fn hear_equals(self: &Rc<Self>) {
        let on = Rc::downgrade(self);
        let hears = gtk::EventControllerKey::new();
        hears.set_propagation_phase(gtk::PropagationPhase::Capture);
        hears.connect_key_pressed(move |_, key, _, _| {
            if key != gtk::gdk::Key::equal {
                return glib::Propagation::Proceed;
            }
            on.upgrade().iter().for_each(|this| this.press(Key::Equals));
            glib::Propagation::Stop
        });
        self.sum.add_controller(hears);
    }

    /// Read where the person is in the sum.
    fn look(&self) {
        let place = usize::try_from(self.sum.position()).unwrap_or(0);
        self.typed.borrow_mut().set(&self.sum.text(), place);
    }

    /// Write the sum, with the cursor where it belongs.
    fn write(&self) {
        let (text, place) = (self.typed.borrow().text(), self.typed.borrow().place());
        self.writes.set(true);
        self.sum.set_text(&text);
        self.sum.set_position(i32::try_from(place).unwrap_or(-1));
        self.writes.set(false);
        self.show();
    }

    fn press(self: &Rc<Self>, key: Key) {
        self.look();
        let mut typed = self.typed.borrow_mut();
        match key {
            Key::Sign(sign) => typed.add(&sign.to_string()),
            Key::Point => typed.add(&signs().point.to_string()),
            Key::Clear => typed.clear(),
            Key::Back => typed.take_back(),
            Key::Side => typed.other_side(),
            Key::Equals => {
                drop(typed);
                return self.finish();
            }
        }
        drop(typed);
        self.write();
    }

    /// The answer is the last word, and goes to the sums of this window.
    fn finish(self: &Rc<Self>) {
        self.look();
        match self.typed.borrow().answer(self.units.chosen()) {
            Err(Fault::Unfinished) if self.sum.text().is_empty() => return,
            Err(fault) => return self.why.set_label(&reason(fault)),
            Ok(_) => {}
        }
        self.typed.borrow_mut().finish();
        let on = Rc::downgrade(self);
        self.past.add(&self.sum.text(), &self.answer.label(), move |sum| {
            on.upgrade().iter().for_each(|this| {
                this.typed.borrow_mut().set(sum, usize::MAX);
                this.write();
                this.window.change_action_state("past", &false.to_variant());
            });
        });
        self.write();
    }

    /// Show the answer to what is there. While a sum is not finished, the last answer waits, less bright.
    fn show(&self) {
        let answer = self.typed.borrow().answer(self.units.chosen());
        self.why.set_label("");
        match answer {
            Ok(answer) => {
                self.answer.set_label(&shown(&answer));
                self.answer.remove_css_class("waits");
            }
            Err(Fault::Unfinished) => {
                if self.sum.text().is_empty() {
                    self.answer.set_label("0");
                }
                self.answer.add_css_class("waits");
            }
            Err(fault) => {
                self.answer.add_css_class("waits");
                self.why.set_label(&reason(fault));
            }
        }
    }

    fn add_actions(self: &Rc<Self>) {
        for (name, work) in DOES {
            let action = gio::SimpleAction::new(name, None);
            let on = Rc::downgrade(self);
            action.connect_activate(move |_, _| on.upgrade().iter().for_each(work));
            self.window.add_action(&action);
        }
        for (name, work) in SHOWS {
            let action = gio::SimpleAction::new_stateful(name, None, &false.to_variant());
            let on = Rc::downgrade(self);
            action.connect_change_state(move |action, state| {
                let (Some(this), Some(state)) = (on.upgrade(), state) else {
                    return;
                };
                action.set_state(state);
                work(&this, state.get() == Some(true));
            });
            self.window.add_action(&action);
        }
    }
}

/// The bar above the sum.
fn bar() -> gtk::Box {
    let bar = gtk::Box::builder().css_classes(["bar"]).spacing(5).build();
    bar.append(&menu());
    bar.append(&gtk::Box::builder().hexpand(true).build());
    for (symbol, name, action) in [
        ("accessories-calculator-symbolic", say("More keys"), "win.more"),
        ("screenruler-symbolic", say("Turn into another unit"), "win.units"),
        ("document-open-recent-symbolic", say("Earlier sums"), "win.past"),
    ] {
        let button = toggle(symbol, &name);
        button.set_action_name(Some(action));
        bar.append(&button);
    }
    bar
}

fn menu() -> gtk::MenuButton {
    let (copy, units, past, forget) = (
        say("Copy the answer"),
        say("Turn into another unit"),
        say("Earlier sums"),
        say("Forget the earlier sums"),
    );
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    let (title, summary, guide, about, quit, close) = about_words();
    let info = AppInfo {
        title: &title,
        summary: &summary,
        guide_label: &guide,
        about_label: &about,
        quit_label: &quit,
        close_label: &close,
    };
    app_menu::build(
        &say("App menu"),
        &[
            line("edit-copy-symbolic", &copy, "Ctrl Shift C", "win.copy"),
            line("screenruler-symbolic", &units, "Ctrl U", "win.units"),
            line("document-open-recent-symbolic", &past, "Ctrl H", "win.past"),
            line("edit-delete-symbolic", &forget, "Ctrl Shift Del", "win.forget"),
        ],
        &info,
    )
}

fn about_words() -> (String, String, String, String, String, String) {
    (
        say("Calculator"),
        say("Works out a whole sum with exact fractions and converts units."),
        say("Calculator User Guide"),
        say("About Calculator"),
        say("Quit Calculator"),
        say("Close"),
    )
}

/// What an action does once.
const DOES: [(&str, Does); 5] = [
    ("copy", |this| {
        let text = this.answer.label();
        this.window.clipboard().set_text(text.trim_start_matches("≈ "));
    }),
    ("clear", |this| this.press(Key::Clear)),
    ("forget", |this| this.past.clear()),
    ("guide", |_| app_menu::open_guide("beonux-calculator")),
    ("about", |this| {
        let (title, summary, guide, about, quit, close) = about_words();
        let info = AppInfo {
            title: &title,
            summary: &summary,
            guide_label: &guide,
            about_label: &about,
            quit_label: &quit,
            close_label: &close,
        };
        app_menu::show_about(&this.window, &info);
    }),
];

/// What an action shows and hides again.
const SHOWS: [(&str, Shows); 3] = [
    ("past", |this, on| {
        this.past.all.set_visible(on);
        this.keys.all.set_visible(!on);
        this.room.set_visible(!on);
    }),
    ("units", |this, on| {
        this.units.all.set_visible(on);
        this.show();
    }),
    ("more", |this, on| this.keys.more.set_visible(on)),
];

fn line(class: &str) -> gtk::Label {
    gtk::Label::builder()
        .css_classes([class])
        .xalign(1.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .build()
}

/// The window, with these parts below its bar.
fn framed(app: &gtk::Application, room: &gtk::Box, parts: &[&gtk::Widget]) -> gtk::ApplicationWindow {
    let body = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(5)
        .css_classes(["body"])
        .build();
    parts.iter().for_each(|part| body.append(*part));
    let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
    all.append(&bar());
    all.append(room);
    all.append(&body);
    gtk::ApplicationWindow::builder()
        .application(app)
        .title(say("Calculator"))
        .default_width(SIZE.0)
        .default_height(SIZE.1)
        .decorated(false)
        .child(&all)
        .css_classes(["beonux"])
        .build()
}
