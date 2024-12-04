use iced::advanced::widget::Operation;
use iced::advanced::{layout, mouse, overlay, renderer, widget, Clipboard, Layout, Shell, Widget};
use iced::{window, Element, Event, Length, Pixels, Point, Rectangle, Size, Vector};

#[allow(dead_code)]
pub fn movable_pin<'a, Message, Theme, Renderer>(
    id: usize,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> MovablePin<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    MovablePin::new(id, content)
}

#[allow(missing_debug_implementations)]
pub struct MovablePin<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    id: usize,
    width: Length,
    height: Length,
    position: Point,

    content: Element<'a, Message, Theme, Renderer>,

    on_drag_ended: Option<Box<dyn Fn(usize, Point) -> Message + 'a>>,
}

impl<'a, Message, Theme, Renderer> MovablePin<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    pub fn new(id: usize, content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        let content = content.into();
        let size = content.as_widget().size_hint();

        Self {
            id,
            width: size.width.fluid(),
            height: size.height.fluid(),
            position: Point::ORIGIN,

            content: content.into(),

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

    pub fn on_drag_ended<F>(mut self, f: F) -> Self
    where
        F: 'a + Fn(usize, Point) -> Message,
    {
        self.on_drag_ended = Some(Box::new(f));
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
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
        widget::tree::State::new(State::default())
    }

    fn children(&self) -> Vec<widget::Tree> {
        vec![widget::Tree::new(&self.content)]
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

        let child_node = self.content.as_widget().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, limits.max()),
        );

        layout::Node::with_children(child_node.size(), vec![child_node]).move_to(self.position)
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
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.dragging {
                    state.dragging = false;
                    if let Some(ref on_drag_ended) = self.on_drag_ended {
                        shell.publish((on_drag_ended)(self.id, self.position));
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if state.dragging {
                    self.position = position - state.drag_offset;
                    shell.invalidate_layout();
                    shell.request_redraw(window::RedrawRequest::NextFrame);
                }
            }
            _ => {}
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

        if state.dragging && layout
            .children()
            .next()
            .unwrap()
            .bounds()
            .contains(cursor.position().unwrap_or(Point::ORIGIN))
        {
            mouse::Interaction::Grabbing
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
        if let Some(clipped_viewport) = layout.bounds().intersection(viewport) {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout.children().next().unwrap(),
                cursor,
                &clipped_viewport,
            );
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
