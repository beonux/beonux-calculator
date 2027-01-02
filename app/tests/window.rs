// SPDX-License-Identifier: GPL-3.0-or-later
//! The app as a person uses it, in a real GTK on a screen that nobody sees.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(not(target_os = "linux"), allow(missing_docs))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(target_os = "linux")]
#[path = "support/reach.rs"]
mod reach;

#[cfg(target_os = "linux")]
mod linux {
    use std::time::{Duration, Instant};

    use gtk::prelude::*;
    use gtk::{gio, glib};

    use crate::reach;

    type Try = fn(&Seen);

    pub fn main() {
        let work = glib::MainContext::default();
        let _owner = work.acquire().unwrap();
        let app = beonux_calculator::app();
        app.set_flags(app.flags() | gio::ApplicationFlags::NON_UNIQUE);
        app.register(gio::Cancellable::NONE).unwrap();
        let tries: [(&str, Try); 15] = [
            ("the keys on the screen work out a sum", keys),
            ("the keys stand in the order that people know", order),
            ("the keys keep their shape in a high window", shape),
            ("every button has room for a finger", room_for_a_finger),
            ("the largest letters have room too", large),
            ("the sign for deleting is as large as the figures", delete),
            ("what is typed and pasted goes to the same place", typed),
            ("an answer goes on in the next sum", goes_on),
            ("a sum without an answer says why", why),
            ("a number becomes another unit", units),
            ("earlier sums come back and can be forgotten", past),
            ("the answer can be copied", copy),
            ("a longer answer still fits into the window", long),
            ("the row with brackets comes and goes", more),
            ("the app menu offers user guide, about, and quit", app_menu),
        ];
        for (name, attempt) in tries {
            app.activate();
            let seen = Seen(app.windows().remove(0));
            until("the window has its size", || seen.0.width() > 0);
            attempt(&seen);
            reach::assert_that_each_control_is_reached(&seen.0);
            seen.0.close();
            until("the window is closed", || app.windows().is_empty());
            println!("ok    {name}");
        }
        reach::assert_that_so_many_were_tried(100);
        program();
        println!("ok    the program itself starts");
    }

    /// Let GTK work until this holds.
    fn until(what: &str, holds: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !holds() {
            assert!(Instant::now() < end, "still not: {what}");
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Everything in a widget that is seen.
    fn all(inside: &gtk::Widget) -> Vec<gtk::Widget> {
        let mut found = vec![inside.clone()];
        let mut child = inside.first_child();
        while let Some(widget) = child {
            if widget.is_child_visible() && widget.is_visible() {
                found.extend(all(&widget));
            }
            child = widget.next_sibling();
        }
        found
    }

    /// The lines of a list, however deep they are.
    fn lines(inside: &gtk::Widget) -> Vec<gtk::ToggleButton> {
        let children = std::iter::successors(inside.first_child(), gtk::Widget::next_sibling);
        children
            .flat_map(|child| {
                child
                    .clone()
                    .downcast()
                    .map_or_else(|_| lines(&child), |line| vec![line])
            })
            .collect()
    }

    struct Seen(gtk::Window);

    impl Seen {
        fn parts<T: IsA<gtk::Widget>>(&self) -> Vec<T> {
            let parts = all(self.0.upcast_ref()).into_iter();
            parts.filter_map(|part| part.downcast().ok()).collect()
        }

        fn sum(&self) -> gtk::Entry {
            self.parts::<gtk::Entry>().remove(0)
        }

        fn label(&self, class: &str) -> gtk::Label {
            let mut labels = self.parts::<gtk::Label>().into_iter();
            labels.find(|label| label.has_css_class(class)).unwrap()
        }

        fn answer(&self) -> String {
            self.label("answer").label().into()
        }

        /// Press these keys on the screen, by what they show or by their name.
        fn press(&self, names: &str) {
            for name in names.split(' ') {
                let mut buttons = self.parts::<gtk::Button>().into_iter();
                let named = |button: &gtk::Button| {
                    let shown = button.label().is_some_and(|text| text == name);
                    shown || button.tooltip_text().is_some_and(|text| text == name.replace('_', " "))
                };
                buttons
                    .find(named)
                    .unwrap_or_else(|| panic!("no key {name}"))
                    .emit_clicked();
            }
        }

        /// Choose this line of the first list.
        fn choose(&self, line: usize) {
            let lists = self.parts::<gtk::MenuButton>().into_iter();
            let mut lists = lists.filter(|list| list.has_css_class("choice"));
            let list = lists.next().and_then(|list| list.popover()?.child()).unwrap();
            lines(&list)[line].emit_clicked();
        }

        /// Type or paste this where the cursor is.
        fn write(&self, text: &str) {
            let sum = self.sum();
            let mut place = sum.position();
            sum.insert_text(text, &mut place);
            // As GTK does after each key of a real keyboard.
            sum.set_position(place);
        }

        fn act(&self, name: &str) {
            WidgetExt::activate_action(&self.0, &format!("win.{name}"), None).unwrap();
        }
    }

    fn keys(seen: &Seen) {
        assert_eq!(seen.answer(), "0");
        seen.press("1 2 . 5 × 4 =");
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("12.5×4", "50"));
        seen.press("AC");
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("", "0"));
        seen.press("7 8 Delete ± + 1 0 %");
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("−7+10%", "−7.7"));
    }

    /// The keys as they stand, each with its place.
    fn standing(seen: &Seen) -> Vec<(gtk::Button, gtk::graphene::Rect)> {
        let keys = seen.parts::<gtk::Button>().into_iter();
        let keys = keys.filter(|key| key.has_css_class("key") && key.is_mapped());
        keys.map(|key| (key.clone(), key.compute_bounds(&seen.0).unwrap()))
            .collect()
    }

    fn order(seen: &Seen) {
        let said = |key: &gtk::Button| key.label().unwrap_or_else(|| key.tooltip_text().unwrap());
        let all: Vec<String> = standing(seen).iter().map(|(key, _)| said(key).into()).collect();
        let rows: Vec<String> = all.chunks(4).map(|row| row.join(" ")).collect();
        assert_eq!(rows, ["Delete AC % ÷", "7 8 9 ×", "4 5 6 −", "1 2 3 +", "± 0 . ="]);
        let right: Vec<bool> = standing(seen)
            .iter()
            .map(|(key, _)| key.has_css_class("colour"))
            .collect();
        assert!(right.chunks(4).all(|row| row == [false, false, false, true]));
    }

    /// Five rows are as high as four keys are wide, whatever the height of the window.
    fn shape(seen: &Seen) {
        for (wide, high) in [(377, 680), (377, 900), (610, 900)] {
            seen.0.set_default_size(wide, high);
            until("the window has another size", || {
                (seen.0.width(), seen.0.height()) == (wide, high)
            });
            let keys = standing(seen);
            let (first, last) = (keys[0].1, keys[keys.len() - 1].1);
            let size = (
                last.x() + last.width() - first.x(),
                last.y() + last.height() - first.y(),
            );
            assert!((size.0 - size.1).abs() <= 2.0, "{size:?} in {wide} x {high}");
            let below = high as f32 - last.y() - last.height();
            assert!((below - 13.0).abs() <= 1.0, "{below} below the keys");
        }
    }

    fn room_for_a_finger(seen: &Seen) {
        has_room(seen, 610);
    }

    /// With all its rows open, the window is no higher than this.
    fn has_room(seen: &Seen, height: i32) {
        ["more", "units"].iter().for_each(|name| seen.act(name));
        until("all rows have their size", || {
            seen.parts::<gtk::Button>().iter().all(|button| button.width() > 0)
        });
        let buttons = seen.parts::<gtk::Button>();
        assert!(buttons.len() > 24, "{}", buttons.len());
        for button in buttons {
            let place = button.compute_bounds(&seen.0).unwrap();
            assert!(place.width() >= 44.0 && place.height() >= 44.0, "{button:?}: {place:?}");
            assert!(
                place.x() + place.width() <= seen.0.width() as f32,
                "{button:?} is cut off"
            );
        }
        assert!(
            seen.0.width() <= 377 && seen.0.height() <= height,
            "it is not {} x {}",
            seen.0.width(),
            seen.0.height()
        );
    }

    /// The drawing fills five eighths of its picture, and a figure seven tenths of its letters.
    fn delete(seen: &Seen) {
        let high = || {
            seen.parts::<gtk::Image>()
                .iter()
                .filter(|sign| is_delete(sign))
                .map(|sign| sign.measure(gtk::Orientation::Vertical, -1).1)
                .sum::<i32>()
        };
        let settings = gtk::Settings::default().unwrap();
        let usual = settings.gtk_xft_dpi();
        until("it has its size", || high() == 25);
        settings.set_gtk_xft_dpi(usual * 3 / 2);
        until("it grows with the letters", || high() == 38);
        settings.set_gtk_xft_dpi(usual);
    }

    fn is_delete(sign: &gtk::Image) -> bool {
        sign.icon_name().is_some_and(|name| name == "edit-clear-symbolic")
    }

    /// As large as System Settings offers them.
    fn large(seen: &Seen) {
        let settings = gtk::Settings::default().unwrap();
        let usual = settings.gtk_xft_dpi();
        settings.set_gtk_xft_dpi(usual * 3 / 2);
        // This is the room between the bar and the dock of a small screen.
        has_room(seen, 631);
        settings.set_gtk_xft_dpi(usual);
    }

    fn typed(seen: &Seen) {
        "2*(3+4)".chars().for_each(|sign| seen.write(&sign.to_string()));
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("2×(3+4)", "14"));
        assert_eq!(seen.sum().position(), 7);
        seen.sum().set_position(1);
        seen.press("0");
        assert_eq!((seen.sum().text().as_str(), seen.sum().position()), ("20×(3+4)", 2));
        seen.sum().delete_text(0, 1);
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("0×(3+4)", "0"));
        seen.sum().emit_activate();
        seen.write("1,000+1\n");
        assert_eq!(
            (seen.sum().text().as_str(), seen.answer().as_str()),
            ("1,000+1", "1,001")
        );
    }

    fn goes_on(seen: &Seen) {
        seen.press("1 ÷ 3 =");
        assert_eq!(seen.answer(), "≈ 0.333333333333333");
        seen.press("× 3 =");
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("(1÷3)×3", "1"));
        seen.press("9");
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("9", "9"));
    }

    fn why(seen: &Seen) {
        seen.press("=");
        assert_eq!(seen.label("why").label(), "", "nothing was asked yet");
        seen.press("5 +");
        assert_eq!((seen.answer().as_str(), seen.label("why").label().as_str()), ("5", ""));
        assert!(seen.label("answer").has_css_class("waits"));
        seen.press("=");
        assert_eq!(seen.label("why").label(), "Something is still missing.");
        seen.press("2 ÷ 0");
        assert_eq!(seen.label("why").label(), "Nothing can be divided by zero.");
        seen.press("Delete 4");
        assert_eq!(
            (seen.answer().as_str(), seen.label("why").label().as_str()),
            ("5.5", "")
        );
        assert!(!seen.label("answer").has_css_class("waits"));
    }

    fn units(seen: &Seen) {
        seen.act("units");
        seen.press("2 . 5");
        assert_eq!(seen.answer(), "0.0025", "metres in kilometres");
        seen.press("Swap_both_units");
        assert_eq!(seen.answer(), "2,500");
        seen.choose(2);
        seen.press("AC 0");
        assert_eq!(seen.answer(), "−273.15", "kelvins in degrees Celsius");
        seen.act("units");
        assert_eq!(seen.answer(), "0", "without the lists it is only a number");
    }

    fn past(seen: &Seen) {
        seen.press("2 + 3 = 4 × 5 =");
        seen.act("past");
        let sums = || {
            let mut sums = seen.parts::<gtk::Button>();
            sums.retain(|button| button.has_css_class("sum"));
            sums
        };
        assert_eq!(sums().len(), 2);
        sums()[1].emit_clicked();
        until("the keys are back", || sums().is_empty());
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("2+3", "5"));
        seen.act("past");
        seen.act("forget");
        assert!(sums().is_empty());
        let empty = "Your sums appear here until you close the window.";
        assert!(seen.parts::<gtk::Label>().iter().any(|label| label.label() == empty));
    }

    fn copy(seen: &Seen) {
        seen.press("2 ÷ 3");
        seen.act("copy");
        let text = glib::MainContext::default().block_on(seen.0.clipboard().read_text_future());
        assert_eq!(text.unwrap().unwrap(), "0.666666666666667");
        seen.act("clear");
        assert_eq!(seen.answer(), "0");
    }

    fn long(seen: &Seen) {
        seen.write("1234567890123456789012345678901234567890-1");
        assert_eq!(seen.answer().replace(',', "").len(), 40);
        until("the window has the answer", || seen.label("answer").height() > 55);
        assert!(seen.0.width() <= 377, "{}", seen.0.width());
    }

    fn more(seen: &Seen) {
        let keys = || seen.parts::<gtk::Button>().len();
        let few = keys();
        seen.act("more");
        assert_eq!(keys(), few + 4);
        seen.press("√ ( 9 ) = xʸ 2");
        assert_eq!((seen.sum().text().as_str(), seen.answer().as_str()), ("3^2", "9"));
        seen.act("more");
        assert_eq!(keys(), few);
    }

    fn app_menu(seen: &Seen) {
        let bee = seen
            .parts::<gtk::MenuButton>()
            .into_iter()
            .find(|btn| btn.has_css_class("bee"))
            .expect("the b app menu button");
        bee.popup();
        let list = bee.popover().unwrap().child().unwrap();
        until("the app menu opens", || !labels_in(&list).is_empty());
        let names = labels_in(&list);
        for expected in ["Calculator User Guide", "About Calculator", "Quit Calculator"] {
            assert!(names.iter().any(|n| n == expected), "missing {expected} in {names:?}");
        }
        bee.popdown();
        seen.act("about");
        until("the about window opens", || toplevel("About Calculator").is_some());
        let dialog = toplevel("About Calculator").unwrap();
        until("the about window has its size", || dialog.width() > 0);
        assert!(labels_in(dialog.upcast_ref()).iter().any(|t| t == "Version 0.0.1"));
        reach::assert_that_each_control_is_reached(&dialog);
        close_button(&dialog).emit_clicked();
        until("the about window closes", || toplevel("About Calculator").is_none());
        seen.act("guide");
        until("the guide opens", || toplevel("Calculator User Guide").is_some());
        let guide = toplevel("Calculator User Guide").unwrap();
        seen.act("guide");
        assert_eq!(
            toplevel("Calculator User Guide").as_ref(),
            Some(&guide),
            "there is only one"
        );
        guide.close();
        until("the guide closes", || toplevel("Calculator User Guide").is_none());
    }

    fn labels_in(root: &gtk::Widget) -> Vec<String> {
        all(root)
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Label>().ok())
            .map(|l| l.label().into())
            .collect()
    }

    fn toplevel(title: &str) -> Option<gtk::Window> {
        gtk::Window::list_toplevels()
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Window>().ok())
            .find(|w| w.title().is_some_and(|t| t == title) && w.is_visible())
    }

    fn close_button(dialog: &gtk::Window) -> gtk::Button {
        all(dialog.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .find(|b| b.label().is_some_and(|l| l == "Close"))
            .unwrap()
    }

    fn isolated(home: &std::path::Path) -> std::process::Command {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_beonux-calculator"));
        cmd.env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_STATE_HOME", home.join("state"))
            .env("XDG_CACHE_HOME", home.join("cache"));
        cmd
    }

    fn lives(home: &std::path::Path) {
        let mut program = isolated(home).spawn().unwrap();
        std::thread::sleep(Duration::from_secs(1));
        assert!(program.try_wait().unwrap().is_none(), "it has ended by itself");
        program.kill().unwrap();
        program.wait().unwrap();
    }

    /// Started on a fresh, read-only, or unreadable home, it lives and writes nothing.
    fn program() {
        use std::fs;
        use std::os::unix::fs::PermissionsExt;

        let home = std::env::temp_dir().join(format!("beonux-calculator-first-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(&home).unwrap();
        let sum = isolated(&home).args(["sum", "12.5 * 4"]).output().unwrap();
        assert!(sum.status.success() && String::from_utf8(sum.stdout).unwrap() == "50\n");
        let bad = isolated(&home).args(["sum", "1/0"]).output().unwrap();
        assert!(!bad.status.success() && !bad.stderr.is_empty());
        lives(&home);
        for dir in ["data", "config", "state"] {
            assert!(
                !home.join(dir).join("beonux-calculator").exists(),
                "first start writes no calculator files to {dir}"
            );
        }
        // An unreadable file argument is refused without crashing.
        let closed = home.join("closed");
        fs::write(&closed, "1+1").unwrap();
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
        assert!(!isolated(&home).arg(&closed).status().unwrap().success());
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o600)).unwrap();
        fs::remove_file(&closed).unwrap();
        // Neither a read-only nor an unreadable home stops the program.
        for mode in [0o500, 0o000] {
            fs::set_permissions(&home, fs::Permissions::from_mode(mode)).unwrap();
            let sum = isolated(&home).args(["sum", "2+3"]).output().unwrap();
            assert!(sum.status.success() && String::from_utf8(sum.stdout).unwrap() == "5\n");
            lives(&home);
        }
        fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).unwrap();
        let _ = fs::remove_dir_all(&home);
    }
}
