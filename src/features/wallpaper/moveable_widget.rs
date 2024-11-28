use glib::{object::IsA, Object};
use gtk::{glib, glib::clone, prelude::*, subclass::prelude::*};
use std::cell::RefCell;

use super::Scene;

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct MovableWidget {
        pub position: RefCell<(f64, f64)>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MovableWidget {
        const NAME: &'static str = "DesktopShellWallpaperMovableWidget";
        type Type = super::MovableWidget;
        type ParentType = gtk::Box;
    }

    impl ObjectImpl for MovableWidget {}

    impl WidgetImpl for MovableWidget {}

    impl BoxImpl for MovableWidget {}
}

glib::wrapper! {
    pub struct MovableWidget(ObjectSubclass<imp::MovableWidget>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl MovableWidget {
    pub fn new(widget: &impl IsA<gtk::Widget>, x_pct: f64, y_pct: f64, scene: &Scene) -> Self {
        let movable_widget: MovableWidget = Object::builder().build();
        movable_widget.imp().position.replace((x_pct, y_pct));

        movable_widget.append(widget);
        movable_widget.attach_drag_support(scene);

        movable_widget
    }

    /// Attach drag-and-drop functionality
    fn attach_drag_support(&self, scene: &Scene) {
        let widget = self.clone();

        let drag = gtk::GestureDrag::builder().build();

        // Drag begin: store starting drag offset
        drag.connect_drag_begin(clone!(
            #[weak] widget,
            #[weak] scene,
            move |_gesture, start_x, start_y| {
                let (width, height) = scene.size();
                let (x, y) = scene.child_position(&widget);
                let x_pct = x / width as f64;
                let y_pct = y / height as f64;
                widget.imp().position.replace((x_pct - start_x / width as f64, y_pct - start_y / height as f64));
            }
        ));

        // Drag update: dynamically reposition the widget
        drag.connect_drag_update(clone!(
            #[weak] widget,
            #[weak] scene,
            move |_gesture, offset_x, offset_y| {
                let (width, height) = scene.size();
                let position = widget.imp().position.borrow().clone();

                let new_x_pct = position.0 + offset_x / width as f64;
                let new_y_pct = position.1 + offset_y / height as f64;

                widget.imp().position.replace((new_x_pct, new_y_pct));
                let new_x = new_x_pct * width as f64;
                let new_y = new_y_pct * height as f64;

                scene.move_(&widget, new_x, new_y);
            }
        ));

        // Drag end: finalize the position
        drag.connect_drag_end(clone!(
            #[weak] widget,
            #[weak] scene,
            move |_gesture, _offset_x, _offset_y| {
                let (width, height) = scene.size();
                let (new_x, new_y) = scene.child_position(&widget);

                let x_pct = new_x / width as f64;
                let y_pct = new_y / height as f64;

                widget.imp().position.replace((x_pct, y_pct));
            }
        ));

        self.add_controller(drag);
    }
}
