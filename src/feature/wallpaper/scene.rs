use crate::common::font_awesome::fa_icon_solid;
use crate::common::{self, hover_area, movable_pin, pin};
use super::draggable_window;

use std::collections::HashMap;
use std::time::Duration;

use iced::{
    event, window, Alignment, Element, Event, Length, Point, Rectangle, Size, Subscription, Task
};
use iced::widget::{
    button, column, container, horizontal_space, row, stack, text, text_input
};

#[derive(Debug, Clone)]
pub struct Scene {
    size: Size,

    edit_mode: bool,

    edit_window_bounds: Rectangle,
    edit_winow_search_value: String,

    widgets: HashMap<usize, Widget>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            size: Size::default(),

            edit_mode: false,

            edit_window_bounds: Rectangle::default(),
            edit_winow_search_value: String::new(),

            widgets: HashMap::from([
                (0, Widget {
                    view: |widget| {
                        text(format!("• ({:.2}, {:.2})", widget.position.x, widget.position.y))
                        .wrapping(text::Wrapping::None)
                        .into()
                    },
                    options: |_| {},
                    position: Point { x: 0.0, y: 0.0 },
                    show_options: false,
                }),
                (1, Widget {
                    view: |widget| {
                        text(format!("• ({:.2}, {:.2})", widget.position.x, widget.position.y))
                        .wrapping(text::Wrapping::None)
                        .into()
                    },
                    options: |_| {},
                    position: Point { x: 0.1, y: 0.1 },
                    show_options: false,
                }),
                (2, Widget {
                    view: |widget| {
                        text(format!("• ({:.2}, {:.2})", widget.position.x, widget.position.y))
                        .wrapping(text::Wrapping::None)
                        .into()
                    },
                    options: |_| {},
                    position: Point { x: 0.2, y: 0.2 },
                    show_options: false,
                })
            ]),
        }
    }
    
}

#[derive(Debug, Clone)]
struct Widget {
    view: fn(Widget) -> Element<'static, Message>,
    options: fn(Widget),

    position: Point,
    show_options: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    SetEditMode(bool),

    WindowResized(Size),

    EditWindowDragEnded(Point),
    EditWindowSearchValueChanged(String),

    AddWidget,
    WidgetDragEnded(usize, Point),
    RemoveWidget(usize),

    None,
}

impl Scene {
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

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetEditMode(edit_mode) => {
                self.edit_mode = edit_mode;

                if !edit_mode {
                    self.reset_edit_window_bounds();
                }

                Task::none()
            },

            Message::WindowResized(size) => {
                self.size = size;

                if !self.edit_mode {
                    self.reset_edit_window_bounds();
                }

                Task::none()
            },

            Message::EditWindowDragEnded(position) => {
                println!("EditWindowDragEnded: {:?}", position);
                self.edit_window_bounds = Rectangle::new(
                    position,
                    self.edit_window_bounds.size(),
                );
                
                Task::none()
            },
            Message::EditWindowSearchValueChanged(value) => {
                self.edit_winow_search_value = value;
                
                Task::none()
            }

            Message::AddWidget => {
                let x = rand::random::<f32>();
                let y = rand::random::<f32>();
                let widget = Widget {
                    view: |widget| {
                        text(format!("• ({:.2}, {:.2})", widget.position.x, widget.position.y))
                        .wrapping(text::Wrapping::None)
                        .into()
                    },
                    options: |_| {},
                    position: Point { x, y },
                    show_options: false,
                };

                let id = self.widgets.len();
                self.widgets.insert(id, widget);
                
                Task::none()
            },
            Message::WidgetDragEnded(id, position) => {
                if let Some(widget) = self.widgets.get_mut(&id) {
                    widget.position = Point {
                        x: position.x / self.size.width,
                        y: position.y / self.size.height,
                    };
                }
                
                Task::none()
            },
            Message::RemoveWidget(id) => {
                self.widgets.remove(&id);
                
                Task::none()
            },
            _ => {Task::none()}
        }
    }

    pub fn view(&self) -> Element<'static, Message> {
        stack![ 
            // widgets
            stack(
                self.widgets.iter().map(|(id, widget)| {
                    let mut element: Element<Message> = (widget.view)(widget.clone());

                    let x = widget.position.x * self.size.width;
                    let y = widget.position.y * self.size.height;

                    element = if self.edit_mode {
                        movable_pin(*id, 
                            container(element)
                            .style(common::container::style::border)
                            .padding(4)
                        )
                        .x(x)
                        .y(y)
                        .on_drag_ended(Message::WidgetDragEnded)
                        .into()
                    } else {
                        pin(container(element)
                            .padding(4)
                        )
                        .x(x)
                        .y(y)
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
        .push_maybe(if self.edit_mode {
            Some(
                draggable_window(
                row![
                    text("clock"),
                    text("panel"),
                    text("widget3"),
                    text("widget4"),
                    text("widget5"),
                    text("widget6"),
                    text("widget7"),
                ],
                None::<Element<Message>>,
                None::<Element<Message>>,
                None::<Element<Message>>,
                // text_input(&self.edit_winow_search_value, "Search").into(),
                // text("Edit Window").into(),
                // text("X").into(),
                )
                .position(self.edit_window_bounds.position())
                .height(self.edit_window_bounds.size().height)
                .width(self.edit_window_bounds.size().width)
                .on_drag_ended(Message::EditWindowDragEnded)
            )
        } else {
            None
        })
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    }

    pub fn subscribe() -> Subscription<crate::Message> {
        Subscription::batch(vec![
            event::listen_with(move |event, _status, _window| match event {
                Event::Window(window::Event::Resized(size)) => {
                    Some(crate::Message::WallpaperMessage(_window.to_string().parse().unwrap(), Message::WindowResized(size)))
                },
                _ => None,
            }),
        ])
    }
}