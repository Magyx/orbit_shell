use glib::Object;
use gtk::{glib, prelude::*, subclass::prelude::*};
use std::cell::RefCell;

use super::MovableWidget;

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct Scene {
        pub widgets: RefCell<Vec<MovableWidget>>,
        pub current_size: RefCell<(i32, i32)>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Scene {
        const NAME: &'static str = "DesktopShellWallpaperScene";
        type Type = super::Scene;
        type ParentType = gtk::Fixed;
    }

    impl ObjectImpl for Scene {}

    impl WidgetImpl for Scene {}

    impl FixedImpl for Scene {}
}

glib::wrapper! {
    pub struct Scene(ObjectSubclass<imp::Scene>)
        @extends gtk::Fixed, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Scene {
    pub fn new() -> Self {
        Object::builder().build()
    }

    pub fn size(&self) -> (i32, i32) {
        (self.width(), self.height())
    }

    pub fn add_widget(&self, widget: &impl IsA<gtk::Widget>, x: f64, y: f64) {
        let widget = MovableWidget::new(widget, x, y, self);
        let position = widget.imp().position.borrow().clone();

        let (width, height) = self.size();
        let x = position.0 * width as f64;
        let y = position.1 * height as f64;

        self.put(&widget, x, y);
        self.imp().widgets.borrow_mut().push(widget);
    }

    pub fn reposition_widgets(&self) {
        let (width, height) = self.size();
        let positions = self.imp().widgets.borrow();
        for widget in positions.iter() {
            let (x_pct, y_pct) = widget.imp().position.borrow().clone();
            let x = x_pct * width as f64;
            let y = y_pct * height as f64;
            self.move_(widget, x, y);
        }
    }
}
