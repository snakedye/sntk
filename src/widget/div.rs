use super::*;
use renderer::shader::{rectangle, Color};
use sntk_core::style::Styleable;

/// A container element.
pub struct Div<W> {
    /// Underlying widget contained within the div.
    widget: W,
    /// Style properties for the div.
    style: DivStyle,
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
    pub fn background(mut self, color: impl Into<Color>) -> Self {
        self.background = color.into();
        self
    }
    pub fn border(mut self, color: impl Into<Color>) -> Self {
        self.border = color.into();
        self
    }
    pub fn border_width(mut self, width: f32) -> Self {
        self.border_width = width;
        self
    }
    pub fn radii(mut self, radii: [Unit; 4]) -> Self {
        self.radii = radii;
        self
    }
    pub fn finish<W>(self, widget: W) -> Div<W> {
        Div {
            widget,
            style: self,
        }
    }
}

impl<W> Styleable for Div<W> {
    type Style<'a> = DivStyle;

    fn id(&self) -> &'static str {
        "Div"
    }
    fn style<'a>(&mut self, style: Self::Style<'a>) {
        self.style = style;
    }
}

impl<T, W> Widget<T> for Div<W>
where
    T: Application,
    W: Widget<T>,
{
    fn event(
        &mut self,
        event: &Event,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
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
    fn update(
        &mut self,
        flags: &<T as Application>::Flags,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
        self.widget.update(flags, cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &mut T,
    ) -> Flags<<T as Application>::Flags> {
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
        let border = rectangle::Border::default()
            .color(self.style.border)
            .width(self.style.border_width)
            .radii(
                self.style
                    .radii
                    .map(|r| r.to_absolute(rect.w.min(rect.h)) + self.style.border_width),
            );
        let background = rectangle::Fill::default()
            .color(self.style.background)
            .radii(self.style.radii.map(|r| r.to_absolute(rect.w.min(rect.h))));
        scene.insert(*rect, border.into());
        scene.map(|mut builder| {
            let rect = rect.pad(self.style.border_width);
            builder.insert(rect, background.into());
            self.widget.paint(&rect, &mut builder.fork())
        });
    }
}
