use chrono::Local;
use glib::Object;
use gtk::{glib, prelude::*, subclass::prelude::*};
use std::cell::RefCell;

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct Clock {
        pub label: RefCell<gtk::Label>,
        pub format: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Clock {
        const NAME: &'static str = "DesktopShellWallpaperWidgetsClock";
        type Type = super::Clock;
        type ParentType = gtk::Box;
    }

    impl ObjectImpl for Clock {
        fn constructed(&self) {
            self.parent_constructed();
            let instance = self.obj();

            let label = gtk::Label::new(None);
            instance.append(&label);

            *self.label.borrow_mut() = label;
            *self.format.borrow_mut() = "%H:%M:%S".to_string();
            instance.update_time();
            instance.start_ticking();
        }
    }

    impl WidgetImpl for Clock {}
    impl BoxImpl for Clock {}
}

glib::wrapper! {
    pub struct Clock(ObjectSubclass<imp::Clock>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Clock {
    pub fn new() -> Self {
        Object::builder()
            .property("orientation", gtk::Orientation::Vertical)
            .build()
    }

    pub fn set_format(&self, format: &str) {
        let imp = self.imp();
        *imp.format.borrow_mut() = format.to_string();
        self.update_time();
    }

    fn start_ticking(&self) {
        let clock = self.clone();
        glib::timeout_add_seconds_local(1, move || {
            clock.update_time();
            glib::ControlFlow::Continue
        });
    }

    fn update_time(&self) {
        let imp = self.imp();

        let now = Local::now();
        let format = imp.format.borrow();
        let time_str = now.format(&format).to_string();
        
        imp.label.borrow_mut().set_text(&time_str);
    }
}
