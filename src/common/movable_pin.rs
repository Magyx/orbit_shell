use std::marker::PhantomData;

use iced::advanced::widget::Operation;
use iced::advanced::{
    layout, mouse, overlay, renderer, widget, Clipboard, Layout, Shell, Widget
};
use iced::{
    window, Element, Event, Length, Pixels, Point, Rectangle, Size, Vector
};

/// A widget that positions its contents at some fixed coordinates inside of its boundaries.
///
/// By default, a [`MovablePin`] widget will try to fill its parent.
///
/// # Example
/// ```no_run
/// # mod iced { pub mod widget { pub use iced_widget::*; } pub use iced_widget::core::Length::Fill; }
/// # pub type State = ();
/// # pub type Element<'a, Message> = iced_widget::core::Element<'a, Message, iced_widget::Theme, iced_widget::Renderer>;
/// use iced::widget::pin;
/// use iced::Fill;
///
/// enum Message {
///     // ...
/// }
///
/// fn view(state: &State) -> Element<'_, Message> {
///     pin("This text is displayed at coordinates (50, 50)!")
///         .x(50)
///         .y(50)
///         .into()
/// }
/// ```
#[allow(missing_debug_implementations)]
pub struct MovablePin<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    id: usize,
    content: Element<'a, Message, Theme, Renderer>,
    width: Length,
    height: Length,
    position: Point,
    on_drag_ended: Option<Box<dyn Fn(usize, Point) -> Message + 'a>> ,

    _marker: PhantomData<Theme>,
}

#[allow(dead_code)]
/// Creates a new [`MovablePin`] widget.
pub fn movable_pin<'a, Message, Theme, Renderer>(
    id: usize,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> MovablePin<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    MovablePin::new(id, content)
}

impl<'a, Message, Theme, Renderer> MovablePin<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    /// Creates a [`MovablePin`] widget with the given content.
    pub fn new(
        id: usize,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Self {
        Self {
            id,
            content: content.into(),
            width: Length::Fill,
            height: Length::Fill,
            position: Point::ORIGIN,
            on_drag_ended: None,
            _marker: PhantomData,
        }
    }

    /// Sets the width of the [`MovablePin`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height of the [`MovablePin`].
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the position of the [`MovablePin`]; where the pinned widget will be displayed.
    pub fn position(mut self, position: impl Into<Point>) -> Self {
        self.position = position.into();
        self
    }

    /// Sets the X coordinate of the [`MovablePin`].
    pub fn x(mut self, x: impl Into<Pixels>) -> Self {
        self.position.x = x.into().0;
        self
    }

    /// Sets the Y coordinate of the [`MovablePin`].
    pub fn y(mut self, y: impl Into<Pixels>) -> Self {
        self.position.y = y.into().0;
        self
    }

    /// Sets the message to be produced when the position changes.
    pub fn on_drag_ended<F>(mut self, f: F) -> Self
    where
        F: 'a + Fn(usize, Point) -> Message,
    {
        self.on_drag_ended = Some(Box::new(f));
        self
    }
}

// Define the state for dragging
struct State {
    dragging: bool,
    drag_offset: Vector,
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for MovablePin<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<State>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(State {
            dragging: false,
            drag_offset: Vector::default(),
        })
    }

    fn children(&self) -> Vec<widget::Tree> {
        vec![widget::Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(&[self.content.as_widget()]);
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
    
        let available = limits.max();
    
        let child_tree = &mut tree.children[0];
        let child_node = self
            .content
            .as_widget()
            .layout(child_tree, renderer, &layout::Limits::new(Size::ZERO, available))
            .translate(Vector::new(self.position.x, self.position.y));
    
        let total_width = self.position.x + child_node.size().width;
        let total_height = self.position.y + child_node.size().height;
        let size = limits.resolve(
            total_width,
            total_height,
            child_node.size()
        );
    
        layout::Node::with_children(size, vec![child_node])
    }

    fn operate(
        &self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget().operate(
            &mut tree.children[0],
            layout.children().next().unwrap(),
            renderer,
            operation,
        );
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
        ) -> iced::advanced::graphics::core::event::Status {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.children().next().unwrap().bounds();

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(cursor_position) = cursor.position() {
                    if bounds.contains(cursor_position) {
                        state.dragging = true;
                        state.drag_offset = cursor_position - self.position;
                        return iced::advanced::graphics::core::event::Status::Captured;
                    }
                }
            },
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.dragging {
                    state.dragging = false;
                    if let Some(ref on_drag_ended) = self.on_drag_ended {
                        shell.publish((on_drag_ended)(self.id, self.position));
                    }
                }
            },
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if state.dragging {
                    self.position = position - state.drag_offset;
                    shell.invalidate_layout();
                    shell.request_redraw(window::RedrawRequest::NextFrame);
                }
            },
            _ => {},
        }

        // Update the child widget
        self.content.as_widget_mut().on_event(
            &mut tree.children[0],
            event,
            layout.children().next().unwrap(),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        )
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

        if layout.children().next().unwrap().bounds().contains(cursor.position().unwrap_or(Point::ORIGIN)) {
            if state.dragging {
                mouse::Interaction::Grabbing
            } else {
                mouse::Interaction::default()
            }
        } else {
            self.content.as_widget().mouse_interaction(
                &tree.children[0],
                layout.children().next().unwrap(),
                cursor,
                viewport,
                renderer,
            )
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout.children().next().unwrap(),
            cursor,
            &viewport,
        );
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
    }
}

impl<'a, Message, Theme, Renderer> From<MovablePin<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    fn from(
        pin: MovablePin<'a, Message, Theme, Renderer>,
    ) -> Element<'a, Message, Theme, Renderer> {
        Element::new(pin)
    }
}
