use sntk_core::{LensRef, Memoize};
use vanilla::shell::Command;

use super::*;

/// A switcher which toggles the visibility or state of its underlying content.
pub struct Switcher<L, W> {
    /// Memoized lens to manage and store the boolean state indicating visibility or toggled state.
    lens: Memoize<L, bool>,
    /// The underlying widget whose visibility or state is controlled by the switcher.
    widget: Layer<W>,
}

impl<L, W> Switcher<L, W> {
    /// Creates a new `Switcher` widget with the specified lens and underlying widget.
    pub fn new<T>(lens: L, widget: W) -> Self
    where
        L: LensRef<T, bool>,
    {
        Switcher {
            lens: Memoize::new(lens),
            widget: Layer::new(widget),
        }
    }
}

impl<L, W, T> Widget<T> for Switcher<L, W>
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
                if !*ok {
                    self.widget
                        .callback_queue
                        .get()
                        .unwrap()
                        .request(Command::Unmap);
                }
                self.widget.update(cx, data) | ChangeFlags::PAINT | ChangeFlags::LAYOUT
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
            self.widget.paint(rect, scene)
        }
    }
}
