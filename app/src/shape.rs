// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys keep their shape: five rows are as high as four keys are wide, so a key is a little wider than high, by the
//! root of the golden ratio. With less room they are lower. With more of it they stay, and the sum has the rest.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

glib::wrapper! {
    /// Lays out one box with rows of keys.
    pub struct Shape(ObjectSubclass<inner::Shape>)
        @extends gtk::LayoutManager;
}

impl Default for Shape {
    fn default() -> Self {
        glib::Object::new()
    }
}

mod inner {
    use super::*;

    #[derive(Debug, Default)]
    pub struct Shape;

    #[glib::object_subclass]
    impl ObjectSubclass for Shape {
        const NAME: &'static str = "BeonuxKeyShape";
        type Type = super::Shape;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for Shape {}

    impl LayoutManagerImpl for Shape {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, all: &gtk::Widget, side: gtk::Orientation, other: i32) -> (i32, i32, i32, i32) {
            let Some(keys) = all.first_child() else {
                return (0, 0, -1, -1);
            };
            let (least, usual, ..) = keys.measure(side, other);
            let usual = match side {
                gtk::Orientation::Vertical => high(&keys, other).max(least),
                _ => usual,
            };
            (least, usual, -1, -1)
        }

        fn allocate(&self, all: &gtk::Widget, width: i32, height: i32, _: i32) {
            let keys = all.first_child();
            keys.iter().for_each(|keys| keys.allocate(width, height, -1, None));
        }
    }

    /// How high the rows that are shown stand with this width.
    fn high(keys: &gtk::Widget, width: i32) -> i32 {
        let rows = std::iter::successors(keys.first_child(), WidgetExt::next_sibling);
        rows.filter(WidgetExt::is_visible).map(|_| width).sum::<i32>() / 5
    }
}
