use sntk_core::{LensRef, Memoize};

use super::*;

/// The assistant widget of the [`Switcher`].
pub struct Switcher<L, W> {
    /// Memoized lens to manage and store the boolean state indicating visibility or toggled state.
    lens: Memoize<L, bool>,
    /// The underlying widget whose visibility or state is controlled by the switcher.
    widget: Layer<SwitcherInner<L, W>>,
}

impl<L, W, T> Widget<T> for Switcher<L, W>
where
    W: Widget<T> + 'static,
    L: LensRef<T, bool> + 'static,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        self.lens.read(data);
        self.widget.event(event, cx, data)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens.read(data);
        self.widget.update(cx, data)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        self.lens.read(data);
        self.widget.lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.widget.layout(bc, cx)
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        if self.lens.cache() {
            scene.push(*rect, SntkShader::empty());
            scene.map(|mut scene| self.widget.paint(rect, &mut scene))
        } else {
            self.widget.paint(rect, scene);
        }
    }
}

/// A switcher which toggles the visibility or state of its underlying content.
struct SwitcherInner<L, W> {
    /// Memoized lens to manage and store the boolean state indicating visibility or toggled state.
    lens: Memoize<L, bool>,
    /// The underlying widget whose visibility or state is controlled by the switcher.
    widget: W,
}

impl<L, W> Switcher<L, W> {
    /// Creates a new `Switcher` widget with the specified lens and underlying widget.
    pub fn new<T>(lens: L, widget: W) -> Switcher<L, W>
    where
        L: Clone,
        L: LensRef<T, bool>,
    {
        Switcher {
            lens: Memoize::new(lens.clone()),
            widget: Layer::new(SwitcherInner {
                lens: Memoize::new(lens),
                widget,
            }),
        }
    }
}

impl<L, W, T> Widget<T> for SwitcherInner<L, W>
where
    W: Widget<T> + 'static,
    L: LensRef<T, bool>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<T>, data: &mut T) -> ChangeFlags {
        // Find a way trigger update at the beginning to map the correct surface
        self.lens
            .cache()
            .then(|| self.widget.event(event, cx, data))
            .unwrap_or(ChangeFlags::READ)
    }
    fn update(&mut self, cx: &mut Context<T>, data: &T) -> ChangeFlags {
        self.lens
            .with(data, |ok| {
                if let Some(subsurface) = cx.subsurface().filter(|_| !*ok) {
                    subsurface.hide();
                    return ChangeFlags::empty();
                }
                self.widget.update(cx, data)
                    | ChangeFlags::PAINT
                    | ChangeFlags::LAYOUT
                    | ChangeFlags::READ
            })
            .unwrap_or(ChangeFlags::READ)
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<T>,
        data: &T,
    ) -> ChangeFlags {
        if let LifeCycle::WidgetAdded = event {
            self.lens.with(data, |_| ());
            self.widget.lifecycle(event, idents, cx, data)
        } else {
            self.lens
                .with(data, |ok| {
                    ok.then(|| self.widget.lifecycle(event, idents, cx, data))
                })
                .flatten()
                .unwrap_or(ChangeFlags::READ)
        }
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<T>) -> Size {
        self.lens
            .cache()
            .then(|| self.widget.layout(bc, cx))
            .unwrap_or_default()
    }
    fn paint(&self, rect: &Rect, scene: &mut Scene) {
        if self.lens.cache() {
            self.widget.paint(rect, scene);
        }
    }
}
