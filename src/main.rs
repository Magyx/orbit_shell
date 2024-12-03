#[macro_use]
mod common;

use common::font_awesome::fa_icon_solid;
use common::{hover_area, movable_pin};

use std::collections::HashMap;
use std::time::Duration;

use iced::{
    event, window, Alignment, Element, Event, Length, Point, Rectangle, Size, Subscription, Theme
};
use iced::widget::{
    button, column, container, horizontal_space, pin, row, stack, text, text_input
};

fn main() -> iced::Result {
    iced::application(Scene::title, Scene::update, Scene::view)
        .subscription(Scene::subscribe)
        .theme(Scene::theme)
        .run()
}

#[derive(Debug)]
struct Scene<'a> {
    size: Size,

    theme: Theme,
    edit_mode: bool,

    edit_window_bounds: Rectangle,
edit_winow_search_value: String,

    widgets: HashMap<usize, Widget<'a>>,
}

impl Default for Scene<'_> {
    fn default() -> Self {
        Scene {
            size: Size::default(),

            theme: Theme::default(),
            edit_mode: false,

            edit_window_bounds: Rectangle::default(),
edit_winow_search_value: String::new(),

            widgets: HashMap::from([
                (0, Widget {
                    view: |scene, widget| {
                        text(format!("• ({:.2}, {:.2})",scene.size.width * widget.position.x, scene.size.height * widget.position.y))
                        .wrapping(text::Wrapping::None)
                        .into()
                    },
                    options: |_, _| {},
                    position: Point { x: 0.0, y: 0.0 },
                    show_options: false,
                }),
                (1, Widget {
                    view: |scene, widget| {
                        text(format!("• ({:.2}, {:.2})",scene.size.width * widget.position.x, scene.size.height * widget.position.y))
                        .wrapping(text::Wrapping::None)
                        .into()
                    },
                    options: |_, _| {},
                    position: Point { x: 0.1, y: 0.1 },
                    show_options: false,
                }),
                (2, Widget {
                    view: |scene, widget| {
                        text(format!("• ({:.2}, {:.2})",scene.size.width * widget.position.x, scene.size.height * widget.position.y))
                        .wrapping(text::Wrapping::None)
                        .into()
                    },
                    options: |_, _| {},
                    position: Point { x: 0.2, y: 0.2 },
                    show_options: false,
                })
            ]),
        }
    }
    
}

#[derive(Debug, Clone)]
struct Widget<'a> {
    view: fn(&Scene<'a>, Widget<'a>) -> Element<'a, Message>,
    options: fn(&Scene<'a>, Widget<'a>),

    position: Point,
    show_options: bool,
}

#[derive(Debug, Clone)]
enum Message {
    SetEditMode(bool),

    WindowResized(Size),

    Edit    WindowDragEnded(Point),
EditWindowSearchValueChanged(String),

    AddWidget,
    WidgetDragEnded(usize, Point),
    RemoveWidget(usize),

    None,
}

impl<'a> Scene<'a> {
    fn title(&self) -> String {
        String::from("Scene 1")
    }

    fn theme(&self) -> Theme {
        self.theme.clone()
    }

    fn reset_edit_window_bounds(&mut self) {
        let size = Size { width: 400f32, height: 200f32 };
        self.edit_window_bounds = Rectangle::new(
            Point {
                x: self.size.width / 2f32 - size.width / 2f32,
                y: self.size.height - size.height - 30f32,
            },
            size,
        );
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::SetEditMode(edit_mode) => {
                self.edit_mode = edit_mode;

                if !edit_mode {
                    self.reset_edit_window_bounds();
                }
            },

            Message::WindowResized(size) => {
                self.size = size;

                if !self.edit_mode {
                    self.reset_edit_window_bounds();
                }
            },

            Message::EditWindowDragEnded(position) => {
                self.edit_window_bounds = Rectangle::new(
                    position,
                    self.edit_window_bounds.size(),
                );
},
            Message::EditWindowSearchValueChanged(value) => {
                self.edit_winow_search_value = value;
            }

            Message::AddWidget => {
                let x = rand::random::<f32>();
                let y = rand::random::<f32>();
                let widget = Widget {
                    view: |scene, widget| {
                        text(format!("• ({:.2}, {:.2})",scene.size.width * widget.position.x, scene.size.height * widget.position.y))
                        .wrapping(text::Wrapping::None)
                        .into()
                    },
                    options: |_, _| {},
                    position: Point { x, y },
                    show_options: false,
                };

                let id = self.widgets.len();
                self.widgets.insert(id, widget);
            },
            Message::WidgetDragEnded(id, position) => {
                println!("Widget {} dragged to {:?}", id, position);
                if let Some(widget) = self.widgets.get_mut(&id) {
                    widget.position = Point {
                        x: position.x / self.size.width,
                        y: position.y / self.size.height,
                    };
                }
            },
            Message::RemoveWidget(id) => {
                self.widgets.remove(&id);
            },
_ => {}
        }
    }

    fn view(&self) -> Element<Message> {
        let edit_window: Option<Element<Message>> = if self.edit_mode {
            let element: Element<Message> = movable_pin( 0,
                container(
                    column![
                        row![
                            text_input("Search...", &self.edit_winow_search_value)
                            .on_input(Message::EditWindowSearchValueChanged)
                            .on_submit(Message::None),
                            horizontal_space(),
                            button(fa_icon_solid("floppy-disk")),
                            button(fa_icon_solid("square-xmark"))
                            .style(button::danger),
                        ],
                        row![
                            button("clock").style(button::text),
                            button("panel").style(button::text),
                            button("widget3").style(button::text),
                            button("widget4").style(button::text),
                            button("widget5").style(button::text),
                            button("widget6").style(button::text),
                            button("widget7").style(button::text),
                        ]
                        .height(Length::Fill)
                        .width(Length::Fill)
                        .align_y(Alignment::Center),
                    ]
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .style(container::rounded_box)
            )
            .position(self.edit_window_bounds.position())
            .width(self.edit_window_bounds.width)
            .height(self.edit_window_bounds.height)
            .on_drag_ended(move |_, position| Message::EditWindowDragEnded(position))
            .into();
            Some(element)
        } else {
            None
        };

        stack![ 
            // widgets
            stack(
                self.widgets.iter().map(|(id, widget)| {
                    let mut element: Element<Message> = (widget.view)(self, widget.clone());
                    
                    element = if self.edit_mode {
movable_pin(*id, 
                            container(                        element)
                            .style(common::container::style::border)
                            .padding(4)
                        )
                        .x(widget.position.x * self.size.width)
                        .y(widget.position.y * self.size.height)
                        .on_drag_ended(Message::WidgetDragEnded)
                        .into()
                    } else {
                        pin(
                            container(element)
.padding(4)
                        )
                    .x(widget.position.x * self.size.width)
                    .y(widget.position.y * self.size.height)
                    .into()
                    };

                    element
                    
                }),
            )
            .height(Length::Fill)
            .width(Length::Fill),
            // hover_area to set edit mode
            container(
                {
                    let element: Element<Message> = if self.edit_mode {
                        container(
                            button(fa_icon_solid("chevron-down"))
                            .style(|_, _| button::Style::default())
                            .on_press(Message::SetEditMode(false))
                        )
                        .height(Length::Fixed(30f32))
                        .into()
                    } else {
                        hover_area(
                            button(fa_icon_solid("chevron-up"))
                            .style(|_, _| button::Style::default())
                            .on_press(Message::SetEditMode(true))
                        )
                        .center_x(Length::Fill)
                        .height(Length::Fixed(30f32))
                        .with_delays(Duration::from_secs(1), Duration::from_secs(2))
                        .into()
                    };
                    element
                }
            )
            .center_x(Length::Fill)
            .align_bottom(Length::Fill)
        ]
        .push_maybe(edit_window)
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    }

    fn subscribe(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            event::listen_with(move |event, _status, _window| match event {
                Event::Window(window::Event::Resized(size)) => {
                    Some(Message::WindowResized(size))
                },
                _ => None,
            }),
        ])
    }
}