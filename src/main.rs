mod features;
mod utils;

use features::wallpaper::Manager;
use utils::Compositor;

use glib::clone;
use gtk::prelude::*;

const APP_ID: &str = "org.magyx.desktop_shell";

#[tokio::main]
async fn main() -> glib::ExitCode {
    Compositor::initialize().await;
    Compositor::get().on_config_update(Box::new(|| {
        println!("Config updated");
    }));

    for monitor in Compositor::get().get_monitors().await.unwrap() {
        println!("{:?}", monitor);
    }

    glib::ExitCode::SUCCESS
    // let app = gtk::Application::builder().application_id(APP_ID).build();

    // app.connect_activate(|app| {
    //     glib::spawn_future_local(clone!(
    //         #[weak] app,
    //         async move {
    //             let manager = Manager::new(app.clone()).await;
    //             manager.show_windows();
    //         }
    //     ));
    // });

    // app.run()
}
