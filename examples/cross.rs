use renderer::{
    shader::rectangle::{self, Fill},
    tiny_skia::Transform,
};
use scene::rect::Rect;
use sntk::{
    platform::{init_client, wayland::TopLevel},
    widget::{DivStyle, Label, Unit::*, WidgetBuilder},
};
use sntk_core::widget::Widget;
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

struct Cross;

impl<T> Widget<T> for Cross {
    fn event(
        &mut self,
        event: &sntk_core::Event,
        cx: &mut sntk_core::context::Context<T>,
        data: &mut T,
    ) -> sntk_core::ChangeFlags {
        sntk_core::ChangeFlags::empty()
    }
    fn update(
        &mut self,
        cx: &mut sntk_core::context::Context<T>,
        data: &T,
    ) -> sntk_core::ChangeFlags {
        sntk_core::ChangeFlags::empty()
    }
    fn layout(
        &mut self,
        bc: &sntk::widget::BoxConstraints,
        cx: &mut sntk_core::context::Context<T>,
    ) -> scene::rect::Size {
        bc.max
    }
    fn lifecycle(
        &mut self,
        event: &sntk_core::LifeCycle,
        idents: &sntk_core::style::identity::Identifiers,
        cx: &mut sntk_core::context::Context<T>,
        data: &T,
    ) -> sntk_core::ChangeFlags {
        sntk_core::ChangeFlags::empty()
    }
    fn paint(&self, rect: &scene::rect::Rect, scene: &mut sntk::widget::Scene) {
        let width = 10.;
        let len = rect.w.max(rect.h);
        scene.push(*rect, sntk_core::shader::Shader::Empty);
        scene.map(|mut scene| {
            let mut group = scene.group();

            let fill = Fill::default().color((0, 0, 0, 1.)).radii([5.; 4]);

            let bar = Rect::new(rect.x, rect.y, width, len);

            let transform = Transform::from_translate((rect.w - width) / 2., (rect.h - len) / 2.);

            let angle = 90. - (rect.h / rect.w).atan() * 180. / std::f32::consts::PI;

            group.push(
                bar,
                sntk_core::shader::Shader::Quad {
                    transform: transform.post_rotate_at(
                        angle,
                        rect.x + (rect.w / 2.),
                        rect.y + rect.h / 2.,
                    ),
                    shader: fill.clone(),
                },
            );
            group.push(
                bar,
                sntk_core::shader::Shader::Quad {
                    transform: transform.post_rotate_at(
                        -angle,
                        rect.x + (rect.w / 2.),
                        rect.y + rect.h / 2.,
                    ),
                    shader: fill.clone(),
                },
            );
        })
    }
}

fn window() -> impl Widget<()> {
    DivStyle::default()
        .background("#ffF65275")
        .border("#ff0080FF")
        .border_width(2.)
        .radii([Absolute(10.); 4])
        .finish(Cross)
}

fn main() {
    let (mut event_loop, mut client) = init_client(());

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
