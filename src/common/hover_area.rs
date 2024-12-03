use std::time::{Duration, Instant};
use std::marker::PhantomData;

use iced::advanced::widget::Operation;
use iced::{
    alignment, window, Alignment, Element, Event, Length, Padding, Rectangle, Size, Vector
};
use iced::advanced::{layout, overlay, renderer, Clipboard, Layout, Shell, Widget};
use iced::advanced::widget::tree::{self, Tree};
use iced::mouse;

pub struct HoverArea<'a, Message, Theme, Renderer> {
    padding: Padding,
    width: Length,
    height: Length,
    max_width: f32,
    max_height: f32,
    horizontal_alignment: alignment::Horizontal,
    vertical_alignment: alignment::Vertical,

    content: Element<'a, Message, Theme, Renderer>,
    show_delay: Duration,
    hide_delay: Duration,

    _marker: PhantomData<Message>,
}

#[allow(dead_code)]
pub fn hover_area<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> HoverArea<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    HoverArea::new(content)
}

impl Default for HoverState {
    fn default() -> Self {
        Self {
            is_hovered: false,
            hover_start: None,
            is_visible: false,
            hide_start: None,
        }
    }
}

impl<'a, Message, Theme, Renderer> HoverArea<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    /// Creates a [`HoverArea`] with the given content.
    pub fn new(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Self {
        let content = content.into();
        let size = content.as_widget().size_hint();

        Self {
            padding: Padding::ZERO,
            width: size.width.fluid(),
            height: size.height.fluid(),
            max_width: f32::INFINITY,
            max_height: f32::INFINITY,
            horizontal_alignment: alignment::Horizontal::Left,
            vertical_alignment: alignment::Vertical::Top,

            content,
            show_delay: Duration::from_millis(500),
            hide_delay: Duration::from_millis(500),

            _marker: PhantomData,
        }
    }
    /// Sets the [`Padding`] of the [`HoverArea`].
    pub fn padding<P: Into<Padding>>(mut self, padding: P) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the width of the [`HoverArea`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height of the [`HoverArea`].
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the width of the [`HoverArea`] and centers its contents horizontally.
    pub fn center_x(self, width: impl Into<Length>) -> Self {
        self.width(width).align_x(alignment::Horizontal::Center)
    }

    /// Sets the height of the [`HoverArea`] and centers its contents vertically.
    pub fn center_y(self, height: impl Into<Length>) -> Self {
        self.height(height).align_y(alignment::Vertical::Center)
    }

    /// Centers the contents in both the horizontal and vertical axes of the
    /// [`HoverArea`].
    ///
    /// This is equivalent to chaining [`center_x`] and [`center_y`].
    ///
    /// [`center_x`]: Self::center_x
    /// [`center_y`]: Self::center_y
    pub fn center(self, length: impl Into<Length>) -> Self {
        let length = length.into();

        self.center_x(length).center_y(length)
    }

    /// Aligns the contents of the [`HoverArea`] to the left.
    pub fn align_left(self, width: impl Into<Length>) -> Self {
        self.width(width).align_x(alignment::Horizontal::Left)
    }

    /// Aligns the contents of the [`HoverArea`] to the right.
    pub fn align_right(self, width: impl Into<Length>) -> Self {
        self.width(width).align_x(alignment::Horizontal::Right)
    }

    /// Aligns the contents of the [`HoverArea`] to the top.
    pub fn align_top(self, height: impl Into<Length>) -> Self {
        self.height(height).align_y(alignment::Vertical::Top)
    }

    /// Aligns the contents of the [`HoverArea`] to the bottom.
    pub fn align_bottom(self, height: impl Into<Length>) -> Self {
        self.height(height).align_y(alignment::Vertical::Bottom)
    }

    /// Sets the content alignment for the horizontal axis of the [`HoverArea`].
    pub fn align_x(
        mut self,
        alignment: impl Into<alignment::Horizontal>,
    ) -> Self {
        self.horizontal_alignment = alignment.into();
        self
    }

    /// Sets the content alignment for the vertical axis of the [`HoverArea`].
    pub fn align_y(
        mut self,
        alignment: impl Into<alignment::Vertical>,
    ) -> Self {
        self.vertical_alignment = alignment.into();
        self
    }

    /// Sets the delays before showing and hiding the content.
    pub fn with_delays(mut self, show_delay: Duration, hide_delay: Duration) -> Self {
        self.show_delay = show_delay;
        self.hide_delay = hide_delay;
        self
    }

}

struct HoverState {
    is_hovered: bool,
    hover_start: Option<Instant>,
    is_visible: bool,
    hide_start: Option<Instant>,
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for HoverArea<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<HoverState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(HoverState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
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
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::positioned(
            &limits.max_width(self.max_width).max_height(self.max_height),
            self.width,
            self.height,
            self.padding,
            |limits| self.content.as_widget().layout(&mut tree.children[0], renderer, &limits.loose()),
            |content, size| {
                content.align(
                    Alignment::from(self.horizontal_alignment),
                    Alignment::from(self.vertical_alignment),
                    size,
                )
            },
        )
    }

    fn operate(
        &self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget().operate(
            tree,
            layout.children().next().unwrap(),
            renderer,
            operation,
        );
    }

    fn on_event(
            &mut self,
            tree: &mut Tree,
            event: Event,
            layout: Layout<'_>,
            cursor: iced::advanced::mouse::Cursor,
            renderer: &Renderer,
            clipboard: &mut dyn Clipboard,
            shell: &mut Shell<'_, Message>,
            viewport: &Rectangle,
        ) -> iced::advanced::graphics::core::event::Status {
            let bounds = layout.bounds();
            let is_over = cursor.is_over(bounds);

            let state = tree.state.downcast_mut::<HoverState>();

            let now = Instant::now();

            match event {
                Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                    if is_over && !state.is_hovered {
                        state.is_hovered = true;
                        state.hover_start = Some(now);
                        shell.request_redraw(window::RedrawRequest::At(now + self.show_delay + Duration::from_millis(1)));
                    } else if !is_over && state.is_hovered {
                        state.is_hovered = false;
                        state.hide_start = Some(now);
                        shell.request_redraw(window::RedrawRequest::At(now + self.hide_delay + Duration::from_millis(1)));
                    } else if !state.is_visible && !state.is_hovered {
                        state.hover_start = None;
                        state.hide_start = None;
                    } else if state.is_visible && state.is_hovered {
                        state.hover_start = None;
                        state.hide_start = None;
                    }
                },
                Event::Mouse(mouse::Event::CursorLeft { .. }) => {
                    if state.is_hovered {
                        if let Some(start) = state.hover_start {
                            if  !state.is_visible && now.duration_since(start) >= self.show_delay {
                                state.is_visible = true;
                                state.hover_start = None;
                            }
                        }
                    } else {
                        if let Some(start) = state.hide_start {
                            if state.is_visible && now.duration_since(start) >= self.hide_delay {
                                state.is_visible = false;
                                state.hide_start = None;
                            }
                        }
                    }
                },
                _ => {}
            }

            if state.is_visible {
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
            } else {
                iced::advanced::graphics::core::event::Status::Ignored
            }        
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<HoverState>();

        if state.is_visible {
            self.content.as_widget().mouse_interaction(
                &tree.children[0],
                layout.children().next().unwrap(),
                cursor,
                viewport,
                renderer,
            )
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<HoverState>();

        if state.is_visible {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout.children().next().unwrap(),
                cursor,
                viewport,
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            tree,
            layout.children().next().unwrap(),
            renderer,
            translation,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<HoverArea<'a, Message, Theme, Renderer>> for Element<'a, Message, Theme, Renderer>
where
    Renderer: 'a + renderer::Renderer,
    Message: 'a,
    Theme: 'a,
{
    fn from(hover_area: HoverArea<'a, Message, Theme, Renderer>) -> Self {
        Self::new(hover_area)
    }
}
