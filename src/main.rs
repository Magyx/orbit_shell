#[macro_use]
mod common;
mod feature;

use feature::wallpaper::scene::Scene;

fn main() -> iced::Result {
    iced::application(Scene::title, Scene::update, Scene::view)
        .subscription(Scene::subscribe)
        .theme(Scene::theme)
        .run()
}
