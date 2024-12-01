#[macro_use]
mod common;

use common::font_awesome::fa_icon_solid;
use common::{hover_area, HoverArea};

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use iced::{alignment, mouse, Length, Rectangle};
use iced::widget::{container, pin, stack, text, button};
use iced::{event, window, Element, Event, Point, Size, Subscription, Task, Theme};

fn main() -> iced::Result {
    iced::application(Scene::title, Scene::update, Scene::view)
        .subscription(Scene::subscribe)
        .theme(Scene::theme)
        .run()
}

#[derive(Debug)]
struct Scene<'a> {
    size: Size,
    mouse_position: Option<Point>,

    theme: Theme,
    edit_mode: bool,

    widgets: HashMap<Arc<container::Id>, Widget<'a>>,
    drag_widget: Option<(Arc<container::Id>, Point)>,
}

impl Default for Scene<'_> {
    fn default() -> Self {
        Scene {
            size: Size::new(0f32, 0f32),
            mouse_position: None,

            theme: Theme::default(),
            edit_mode: false,

            widgets: HashMap::new(),
            drag_widget: None,
        }
    }
    
}

#[derive(Debug, Clone)]
struct Widget<'a> {
    view: fn(&Scene<'a>, Widget<'a>) -> Element<'a, Message>,
    options: fn(&Scene<'a>, Widget<'a>),

    bounds: Rectangle,
    show_options: bool,
}

#[derive(Debug, Clone)]
enum Message {
    SetEditMode(bool),

    WindowResized(Size),
    MouseMoved(Point),
    MouseButtonPressed(mouse::Button),
    MouseButtonReleased(mouse::Button),

    AddWidget,
    SetWidgetSize(Arc<container::Id>, Option<Rectangle>),
    RemoveWidget(Arc<container::Id>),
}

impl<'a> Scene<'a> {
    fn title(&self) -> String {
        String::from("Scene 1")
    }

    fn theme(&self) -> Theme {
        self.theme.clone()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetEditMode(edit_mode) => {
                self.edit_mode = edit_mode;

                if !edit_mode {
                    self.drag_widget = None;
                }

                Task::none()
            },

            Message::WindowResized(size) => {
                self.size = size;

                Task::batch(self.widgets.keys().cloned().map(|id| {
                    container::visible_bounds((*id).clone()).map(move |bounds|{
                        Message::SetWidgetSize(id.clone(), bounds)
                    })
                }))
            },
            Message::MouseButtonPressed(button) => {
                if !self.edit_mode || self.mouse_position == None {
                    return Task::none();
                }

                if let Some(mouse_position) = self.mouse_position {
                    if button == mouse::Button::Left {
                        self.drag_widget = self.widgets.iter().find_map(|(id, widget)| {
                            let widget_bounds = Rectangle {
                                x: widget.bounds.x * self.size.width,
                                y: widget.bounds.y * self.size.height,
                                width: widget.bounds.width,
                                height: widget.bounds.height,
                            };
                            
                            if widget_bounds.contains(mouse_position) {
                                let relative_x = mouse_position.x / self.size.width - widget.bounds.x;
                                let relative_y = mouse_position.y / self.size.height - widget.bounds.y;
        
                                Some((id.clone(), Point::new(relative_x, relative_y)))
                            } else {
                                None
                            }
                        });
                    }
                }

                Task::none()
            },
            Message::MouseMoved(position) => {
                self.mouse_position = Some(position);

                if let Some((ref id, relative_position)) = self.drag_widget {
                    if let Some(widget) = self.widgets.get_mut(id) {
                        let x = position.x / self.size.width - relative_position.x;
                        let y = position.y / self.size.height - relative_position.y;
                        
                        widget.bounds.x = x;
                        widget.bounds.y = y;
                    }
                }
                
                Task::none()
            },
            Message::MouseButtonReleased(button) => {
                if !self.edit_mode {
                    return Task::none();
                }
                
                if button == mouse::Button::Left {
                    self.drag_widget = None;
                }

                Task::none()
            },

            Message::AddWidget => {
                let x = rand::random::<f32>();
                let y = rand::random::<f32>();
                let widget = Widget {
                    view: |scene, widget| {
                        text(format!("• ({:.2}, {:.2}, {:.2}, {:.2})", scene.size.width * widget.bounds.x, scene.size.height * widget.bounds.y, widget.bounds.width, widget.bounds.height))
                            .wrapping(text::Wrapping::None)
                            .into()
                    },
                    options: |_, _| {},
                    bounds: Rectangle { x, y, width: 0f32, height: 0f32 },
                    show_options: false,
                };

                let id = Arc::new(container::Id::unique());
                self.widgets.insert(id.clone(), widget);

                container::visible_bounds((*id.clone()).clone()).map(move |bounds|{
                    Message::SetWidgetSize(id.clone(), bounds)
                })
            },
            Message::SetWidgetSize(id, size) => {
                if let Some(widget) = self.widgets.get_mut(&id) {
                    widget.bounds.width = size.map(|size| size.width).unwrap_or(0f32);
                    widget.bounds.height = size.map(|size| size.height).unwrap_or(0f32);
                }

                Task::none()
            },
            Message::RemoveWidget(id) => {
                self.widgets.remove(&id);

                Task::none()
            },
        }
    }

    fn view(&self) -> Element<Message> {
        stack![ 
            // widgets
            stack(
                self.widgets.iter().map(|(id, widget)| {
                    let mut element: Element<Message> = (widget.view)(self, widget.clone());

                    // wrap to show bounds
                    element = if self.edit_mode {
                        element
                    } else {
                        element
                    };
                    
                    pin(container(element)
                        .id((*id.clone()).clone()))
                        .x(widget.bounds.x * self.size.width)
                        .y(widget.bounds.y * self.size.height)
                        .into()
                }
            ))
            .height(Length::Fill)
            .width(Length::Fill),
            // hover_area to set edit mode
            container(
                {
                    let element: Element<Message> = if self.edit_mode {
                        button(fa_icon_solid("chevron-down"))
                            .style(|_, _| button::Style::default())
                            .on_press(Message::SetEditMode(false))
                            .into()
                    } else {
                        hover_area(
                            button(fa_icon_solid("chevron-up"))
                                .style(|_, _| button::Style::default())
                                .on_press(Message::SetEditMode(true))
                        )
                        .center_x(Length::Fixed(0.7 * self.size.width))
                        .height(Length::Fixed(0.02 * self.size.height))
                        .with_delays(Duration::from_secs(2), Duration::from_secs(2))
                        .into()
                    };
                    element
                }
            )
            .center_x(Length::Fill)
            .align_bottom(Length::Fill)
        ]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()


        // HoverArea::new(text("Hello, I appear on hover!"))
        //     .width(Length::Fill)
        //     .height(Length::Fixed(100f32))
        //     .into()
    }

    fn subscribe(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            event::listen_with(move |event, _status, _window| match event {
                Event::Window(window::Event::Resized(size)) => {
                    Some(Message::WindowResized(size))
                },
                Event::Mouse(mouse::Event::CursorMoved { position }) => {
                    Some(Message::MouseMoved(position))
                },
                Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                    Some(Message::MouseButtonPressed(button))
                },
                Event::Mouse(mouse::Event::ButtonReleased(button)) => {
                    Some(Message::MouseButtonReleased(button))
                },
                Event::Mouse(mouse::Event::CursorLeft) => {
                    Some(Message::MouseButtonReleased(mouse::Button::Left))
                },
                _ => None,
            }),
        ])
    }
}