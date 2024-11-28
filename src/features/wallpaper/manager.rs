use glib::clone;
use gtk::prelude::*;
use std::collections::HashMap;

use crate::utils::Compositor;

use super::{widgets, Scene};

pub struct Manager {
    app: gtk::Application,
    windows: HashMap<i32, gtk::ApplicationWindow>,
}

impl Manager {
    pub async fn new(app: gtk::Application) -> Self {
        let mut manager = Self {
            app,
            windows: HashMap::new(),
        };
        manager.initialize_windows().await;
        manager
    }

    async fn initialize_windows(&mut self) {
        if let Ok(monitors) = Compositor::get().get_monitors().await {
            for monitor in monitors {
                self.create_window_for_monitor(monitor.id);
            }
        }
    }

    fn create_window_for_monitor(&mut self, index: i32) {
        if self.windows.contains_key(&index) {
            return;
        }

        let widget = widgets::Clock::new();
        let scene = Scene::new();
        scene.add_widget(&widget, 0.5, 0.5);

        let window = gtk::ApplicationWindow::builder()
            .application(&self.app)
            .title(&format!("Monitor {}", index + 1))
            .child(&scene)
            .build();

        window.connect_realize(clone!(
            #[weak] scene,
            move |win| {
                if let Some(surface) = win.surface() {
                    if let Some(toplevel) = surface.downcast_ref::<gdk::Toplevel>() {
                        toplevel.connect_state_notify(move |_| {
                            scene.reposition_widgets();
                        });
                    }
                }
            }
        ));

        self.windows.insert(index, window);
    }
    
    pub fn show_windows(&self) {
        for window in self.windows.values() {
            window.present();
        }
    }

    pub async fn update_windows(&mut self) {
        if let Ok(monitors) = Compositor::get().get_monitors().await {
            let mut existing_monitors: Vec<i32> = self.windows.keys().cloned().collect();

            for monitor in monitors {
                let index = monitor.id;
                if !self.windows.contains_key(&index) {
                    self.create_window_for_monitor(index);
                }
                existing_monitors.retain(|&x| x != index);
            }

            for index in existing_monitors {
                if let Some(window) = self.windows.remove(&index) {
                    window.close();
                }
            }
        }
    }
}
