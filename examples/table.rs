use sntk::{
    platform::{init_client, wayland::TopLevel},
    style::DefaultStyleSheet,
    widget::*,
};
use sntk_core::{
    style::{Theme, ThemeProvider},
    widget::Widget,
};
use vanilla::{shell::toplevel::TopLevelBuilder, ShellBuilder};

pub struct Len(usize);

impl<T> ThemeProvider<T> for Len
where
    DefaultStyleSheet: Theme<T>,
{
    type ThemeType = DefaultStyleSheet;
    fn get_theme(&self) -> Self::ThemeType {
        DefaultStyleSheet::Light
    }
}

pub struct Table<W> {
    list: Vec<Positioner<W>>,
    cb: fn(&Len) -> W,
}

impl<W> Table<W> {
    pub fn new(cb: fn(&Len) -> W) -> Self {
        Self {
            list: Vec::new(),
            cb,
        }
    }
}

impl<W> Widget<Len> for Table<W>
where
    W: Widget<Len>,
{
    fn event(&mut self, event: &Event, cx: &mut Context<Len>, data: &mut Len) -> ChangeFlags {
        self.list
            .iter_mut()
            .fold(ChangeFlags::READ, |acc, w| acc | w.event(event, cx, data))
    }
    fn update(&mut self, cx: &mut Context<Len>, data: &Len) -> ChangeFlags {
        while data.0 > self.list.len() {
            self.list.push(Positioner::new((self.cb)(data)));
        }
        self.list.truncate(data.0);
        self.list
            .iter_mut()
            .fold(ChangeFlags::READ, |acc, w| acc | w.update(cx, data))
    }
    fn lifecycle(
        &mut self,
        event: &LifeCycle,
        idents: &Identifiers,
        cx: &mut Context<Len>,
        data: &Len,
    ) -> ChangeFlags {
        ColumnTable::new(self.list.iter_mut()).lifecycle(event, idents, cx, data)
    }
    fn layout(&mut self, bc: &BoxConstraints, cx: &mut Context<Len>) -> scene::rect::Size {
        let len = self.list.len();
        if len == 0 {
            return bc.max;
        }
        ColumnTable::new(self.list.iter_mut()).layout(len, bc, cx)
    }
    fn paint(&self, rect: &scene::rect::Rect, scene: &mut Scene) {
        for w in &self.list {
            w.paint(rect, scene);
        }
    }
}

fn row_item(data: &Len) -> impl Widget<Len> {
    // Padding::new(Fill::default().color("#ff0000")).padding([10.; 4])
    Label::fixed(format!("item {}", data.0))
        .class("")
        .min_size()
        .button()
        .class("list")
}

fn button() -> impl Widget<Len> {
    Label::fixed("Click Me!")
        .class("bold")
        .padding([10.; 4])
        .button()
        .class("pill")
        .on_left_click(|c: &mut Len, _| c.0 += 1)
        .on_right_click(|c: &mut Len, _| c.0 -= 1)
        .min_size()
}

fn window() -> impl Widget<Len> {
    DivStyle::default()
        .finish(
            Label::new(|c: &Len| format!("{}", c.0))
                .class("bold")
                .min_size()
                .max_size()
                .with_height(Absolute(50.0))
                .row(Alloc::new(Table::new(row_item)).padding([10.; 4]))
                .row(button()),
        )
        .class("window")
        .class("frame")
}

fn main() {
    let (mut event_loop, mut client) = init_client(Len(0));

    client.create_window(
        TopLevelBuilder::new(TopLevel::new(window()))
            .min_size((100, 100))
            .into_any(),
    );

    event_loop.run(None, &mut client, |_| {}).unwrap();
}
