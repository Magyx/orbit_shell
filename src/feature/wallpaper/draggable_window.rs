use std::iter;

use iced::advanced::graphics::core::event;
use iced::advanced::overlay::Group;
use iced::advanced::renderer::Quad;
use iced::advanced::widget::Operation;
use iced::advanced::{layout, mouse, overlay, renderer, widget, Clipboard, Layout, Shell, Widget};
use iced::border::Radius;
use iced::{
    window, Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Shadow,
    Size, Vector,
};

#[allow(dead_code)]
pub fn draggable_window<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    bar_left: Option<impl Into<Element<'a, Message, Theme, Renderer>>>,
    bar_center: Option<impl Into<Element<'a, Message, Theme, Renderer>>>,
    bar_right: Option<impl Into<Element<'a, Message, Theme, Renderer>>>,
) -> DraggableWindow<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
    Message: 'a,
{
    DraggableWindow::new(content, bar_left, bar_center, bar_right)
}

#[allow(missing_debug_implementations)]
pub struct DraggableWindow<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    width: Length,
    height: Length,
    bar_height: Length,
    position: Point,

    border: Border,
    shadow: Shadow,

    content: Element<'a, Message, Theme, Renderer>,
    bar_content: Vec<(usize, Element<'a, Message, Theme, Renderer>)>,

    on_drag_ended: Option<Box<dyn Fn(Point) -> Message + 'a>>,
}

impl<'a, Message, Theme, Renderer> DraggableWindow<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
    Message: 'a,
{
    pub fn new(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        bar_left: Option<impl Into<Element<'a, Message, Theme, Renderer>>>,
        bar_center: Option<impl Into<Element<'a, Message, Theme, Renderer>>>,
        bar_right: Option<impl Into<Element<'a, Message, Theme, Renderer>>>,
    ) -> Self {
        let content = content.into();
        let size = content.as_widget().size_hint();
        let bar_content: Vec<(usize, Element<'a, Message, Theme, Renderer>)> = [
            bar_left.map(|x| (0, x.into())),
            bar_center.map(|x| (1, x.into())),
            bar_right.map(|x| (2, x.into())),
        ]
        .into_iter()
        .flatten()
        .collect();

        let bar_height = if bar_content.is_empty() {
            Length::Fixed(40.0)
        } else {
            Length::Shrink
        };

        Self {
            width: size.width.fluid(),
            height: size.height.fluid(),
            bar_height,
            position: Point::ORIGIN,

            border: Border {
                radius: Radius::new(10),
                ..Default::default()
            },
            shadow: Shadow {
                offset: Vector::new(0.0, 0.0),
                blur_radius: 10.0,
                color: Color::BLACK,
            },

            content,
            bar_content,

            on_drag_ended: None,
        }
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    pub fn bar_height(mut self, bar_height: impl Into<Length>) -> Self {
        self.bar_height = bar_height.into();
        self
    }

    pub fn position(mut self, position: impl Into<Point>) -> Self {
        self.position = position.into();
        self
    }

    pub fn x(mut self, x: impl Into<Pixels>) -> Self {
        self.position.x = x.into().0;
        self
    }

    pub fn y(mut self, y: impl Into<Pixels>) -> Self {
        self.position.y = y.into().0;
        self
    }

    pub fn border(mut self, border: Border) -> Self {
        self.border = border;
        self
    }

    pub fn shadow(mut self, shadow: Shadow) -> Self {
        self.shadow = shadow;
        self
    }

    pub fn on_drag_ended<F>(mut self, f: F) -> Self
    where
        F: 'a + Fn(Point) -> Message,
    {
        self.on_drag_ended = Some(Box::new(f));
        self
    }
}

impl<'a, Message, Theme, Renderer> DraggableWindow<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
    Message: 'a,
{
    fn get_children(&self) -> Vec<&Element<'a, Message, Theme, Renderer>> {
        vec![&self.content]
            .into_iter()
            .chain(self.bar_content.iter().map(|(_, bar)| bar))
            .collect()
    }

    fn is_cursor_over_drag_area(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        if let Some(cursor_position) = cursor.position() {
            let bar_layout = layout.children().next().unwrap();
            let bar_bounds = bar_layout.bounds();

            if bar_bounds.contains(cursor_position) {
                for (id, _) in &self.bar_content {
                    let child_layout = bar_layout.children().nth(*id).unwrap();
                    if child_layout.bounds().contains(cursor_position) {
                        return false;
                    }
                }
                return true;
            }
        }
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct State {
    dragging: bool,
    drag_offset: Vector,
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for DraggableWindow<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<State>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(State::default())
    }

    fn children(&self) -> Vec<widget::Tree> {
        vec![widget::Tree::new(&self.content)]
            .into_iter()
            .chain(
                self.bar_content
                    .iter()
                    .map(|(_, bar)| widget::Tree::new(bar)),
            )
            .collect()
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    fn layout(
        &self,
        tree: &mut widget::Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.width(self.width).height(self.height);

        let (bar_height, bar_children) = {
            let mut children = Vec::new();
            let mut height = match self.bar_height {
                Length::Fixed(height) => height,
                _ => 0.0,
            };

            for (id, bar) in self.bar_content.iter() {
                let child_node = bar
                    .as_widget()
                    .layout(
                        &mut tree.children[id + 1],
                        renderer,
                        &layout::Limits::new(Size::ZERO, limits.max()),
                    )
                    .align(
                        match id {
                            0 => iced::Alignment::Start,
                            1 => iced::Alignment::Center,
                            2 => iced::Alignment::End,
                            _ => unreachable!(),
                        },
                        iced::Alignment::Center,
                        limits.max(),
                    );
                if child_node.size().height > height {
                    height = child_node.size().height;
                }
                children.push(child_node);
            }

            (height, children)
        };

        let content_node = self.content.as_widget().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, limits.max()),
        )
        .translate(Vector::new(0.0, bar_height));

        let bar_node = layout::Node::with_children(
            Size::new(content_node.size().width, bar_height),
            bar_children,
        );

        layout::Node::with_children(
            Size::new(
                content_node.size().width,
                content_node.size().height + bar_height,
            ),
            vec![bar_node, content_node],
        )
        .move_to(self.position)
    }

    fn operate(
        &self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds(), &mut |operation| {
            self.get_children()
                .iter()
                .zip(&mut tree.children)
                .zip(layout.children())
                .for_each(|((child, state), layout)| {
                    child
                        .as_widget()
                        .operate(state, layout, renderer, operation);
                });
        });
    }

    fn on_event(
        &mut self,
        tree: &mut widget::Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> event::Status {
        let state = tree.state.downcast_mut::<State>();

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if self.is_cursor_over_drag_area(layout, cursor) {
                    if let Some(cursor_position) = cursor.position() {
                        let state = tree.state.downcast_mut::<State>();
                        state.dragging = true;
                        state.drag_offset = cursor_position - self.position;
                        return iced::advanced::graphics::core::event::Status::Captured;
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.dragging {
                    state.dragging = false;
                    if let Some(ref on_drag_ended) = self.on_drag_ended {
                        shell.publish((on_drag_ended)(self.position));
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if state.dragging {
                    self.position = position - state.drag_offset;
                    shell.invalidate_layout();
                    shell.request_redraw(window::RedrawRequest::NextFrame);
                    return event::Status::Captured;
                }
            }
            _ => {}
        }

        self.bar_content
            .iter_mut()
            .map(|(_, bar)| bar.as_widget_mut())
            .zip(&mut tree.children)
            .zip(layout.children())
            .map(|((child, state), layout)| {
                child.on_event(
                    state,
                    event.clone(),
                    layout,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                )
            })
            .fold(event::Status::Ignored, event::Status::merge)
            .merge(self.content.as_widget_mut().on_event(
                &mut tree.children[0],
                event,
                layout.children().next().unwrap(),
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            ))
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();

        if state.dragging && self.is_cursor_over_drag_area(layout, cursor) {
            mouse::Interaction::Grabbing
        } else {
            self.get_children()
                .iter()
                .zip(&tree.children)
                .zip(layout.children())
                .map(|((child, state), layout)| {
                    child
                        .as_widget()
                        .mouse_interaction(state, layout, cursor, viewport, renderer)
                })
                .max()
                .unwrap_or_default()
        }
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        renderer.fill_quad(
            Quad {
                bounds: layout.bounds(),
                border: self.border,
                shadow: self.shadow,
            },
            Background::Color(Color::WHITE),
        );
        // renderer.fill_quad(
        //     Quad {
        //         bounds: layout.children().nth(0).unwrap().bounds(),
        //         ..Default::default()
        //     },
        //     Background::Color(Color::from_rgba(1.0, 0.0, 0.0, 0.5)),
        // );
        // renderer.fill_quad(
        //     Quad {
        //         bounds: layout.children().nth(1).unwrap().bounds(),
        //         ..Default::default()
        //     },
        //     Background::Color(Color::from_rgba(0.0, 1.0, 0.0, 0.5)),
        // );

        if let Some(clipped_viewport) = layout.bounds().intersection(viewport) {
            self.content.as_widget().draw(
                &tree.children.last().unwrap(),
                renderer,
                theme,
                style,
                layout.children().last().unwrap(),
                cursor,
                &clipped_viewport,
            );

            let bar_tree = &tree.children[0];
            for ((child, state), layout) in self.bar_content
                .iter()
                .map(|(_, bar)| bar)
                .zip(&tree.children)
                .zip(layout.children())
            {
                renderer.fill_quad(
                    Quad {
                        bounds: layout.bounds(),
                        ..Default::default()
                    },
                    Background::Color(Color::from_rgba(1.0, 0.0, 0.0, 0.25)),
                );

                child.as_widget().draw(
                    state,
                    renderer,
                    theme,
                    style,
                    layout,
                    cursor,
                    &clipped_viewport,
                );
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next().unwrap(),
            renderer,
            translation,
        )

        // let children = self
        //     .get_children()
        //     .iter_mut()
        //     .zip(&mut tree.children)
        //     .zip(layout.children())
        //     .filter_map(|((content, state), layout)| {
        //         content.as_widget_mut().overlay(state, layout, renderer, translation)
        //     })
        //     .collect::<Vec<_>>();

        // (!children.is_empty()).then(|| Group::with_children(children).overlay())
    }
}

impl<'a, Message, Theme, Renderer> From<DraggableWindow<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    fn from(
        pin: DraggableWindow<'a, Message, Theme, Renderer>,
    ) -> Element<'a, Message, Theme, Renderer> {
        Element::new(pin)
    }
}
