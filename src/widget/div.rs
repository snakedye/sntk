use super::*;
use renderer::shader::{rectangle, Color};
use sntk_core::style::Themeable;

/// A container element.
pub struct Div<W> {
    /// Underlying widget contained within the div.
    widget: W,
    /// Style properties for the div.
    style: DivStyle,
}

#[derive(Debug, Clone, Copy)]
pub struct DivRef<'a, W> {
    /// Underlying widget contained within the div.
    widget: &'a W,
    /// Style properties for the div.
    style: &'a DivStyle,
}

/// Style properties for the Div widget.
#[derive(Debug, Clone, Copy, Default)]
pub struct DivStyle {
    /// Background color of the div.
    pub background: Color,
    /// Border color of the div.
    pub border: Color,
    /// Border width of the div.
    pub border_width: f32,
    /// Radii for the corners of the div.
    pub radii: [Unit; 4],
}

impl DivStyle {
    /// Set the background color of the div.
    pub fn background(mut self, color: impl Into<Color>) -> Self {
        self.background = color.into();
        self
    }
    /// Set the border color of the div.
    pub fn border(mut self, color: impl Into<Color>) -> Self {
        self.border = color.into();
        self
    }
    /// Set the border width of the div.
    pub fn border_width(mut self, width: f32) -> Self {
        self.border_width = width;
        self
    }
    /// Set the radii for the corners of the div.
    pub fn radii(mut self, radii: [Unit; 4]) -> Self {
        self.radii = radii;
        self
    }
    pub fn to_ref<'a, W>(&'a self, widget: &'a W) -> DivRef<'a, W> {
        DivRef {
            widget,
            style: self,
        }
    }
    /// Finish the style configuration and return the div widget.
    pub fn finish<W>(self, widget: W) -> Div<W> {
        Div {
            widget,
            style: self,
        }
    }
}

impl<'a, W> DivRef<'a, W> {
    pub fn paint<T>(&self, rect: &Rect, scene: &mut Scene)
    where
        W: Widget<T>,
    {
        let border_rect = rect.pad(self.style.border_width / 2.);
        let background_rect = rect.pad(self.style.border_width);
        let border = rectangle::Border::default()
            .color(self.style.border)
            .width(self.style.border_width)
            .radii(
                self.style
                    .radii
                    .map(|r| r.to_absolute(border_rect.w.min(border_rect.h))),
            );
        let background = rectangle::Fill::default()
            .color(self.style.background)
            .radii(
                self.style
                    .radii
                    .map(|r| r.to_absolute(background_rect.w.min(background_rect.h))),
            );
        scene.add(border_rect, border.into());
        scene.build(|mut builder| {
            builder.add(background_rect, background.into());
            self.widget.paint(&background_rect, &mut builder.children())
        });
    }
}

impl<W> Div<W> {
    fn get_ref(&self) -> DivRef<W> {
        DivRef {
            widget: &self.widget,
            style: &self.style,
        }
    }
}

impl<W> Themeable for Div<W> {
    type Style<'a> = DivStyle;

    fn id(&self) -> &'static str {
        "Div"
    }
    fn style(&mut self, style: Self::Style<'_>) {
        self.style = style;
    }
}

impl<T, W> Widget<T> for Div<W>
where
    W: Widget<T>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        let event = event
            .pointer()
            .map(|(point, pointer)| {
                Event::Pointer(
                    point - Vec2D::new(self.style.border_width, self.style.border_width),
                    pointer,
                )
            })
            .unwrap_or(*event);
        self.widget.event(&event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.widget.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        let Size { w, h } = self.widget.layout(
            &bc.crop(2. * self.style.border_width, 2. * self.style.border_width),
            cx,
        );
        Size::new(
            w + 2. * self.style.border_width,
            h + 2. * self.style.border_width,
        )
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        self.get_ref().paint(rect, scene);
    }
}
