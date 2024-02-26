use renderer::{
    cosmic_text::{Attrs, Family},
    shader::Color,
};
use sntk_core::{
    style::{
        identity::{ClassIter, Ident, Identifiers},
        Theme, ThemeProvider,
    },
    widget::PaddingStyle,
};

use crate::widget::{
    ButtonStyle, DivStyle, ProgressStyle, RadioStyle, SeparatorStyle, SliderStyle, ToggleStyle,
    Unit,
};

mod palette {
    const BLUE_1: &'static str = "#99c1f1";
    const BLUE_2: &'static str = "#62a0ea";
    const BLUE_3: &'static str = "#3584e4";
    const BLUE_4: &'static str = "#1c71d8";
    const BLUE_5: &'static str = "#1a5fb4";

    const GREEN_1: &'static str = "#8ff0a4";
    const GREEN_2: &'static str = "#57e389";
    const GREEN_3: &'static str = "#33d17a";
    const GREEN_4: &'static str = "#2ec27e";
    const GREEN_5: &'static str = "#26a269";

    const YELLOW_1: &'static str = "#f9f06b";
    const YELLOW_2: &'static str = "#f8e45c";
    const YELLOW_3: &'static str = "#f6d32d";
    const YELLOW_4: &'static str = "#f5c211";
    const YELLOW_5: &'static str = "#e5a50a";

    const ORANGE_1: &'static str = "#ffbe6f";
    const ORANGE_2: &'static str = "#ffa348";
    const ORANGE_3: &'static str = "#ff7800";
    const ORANGE_4: &'static str = "#e66100";
    const ORANGE_5: &'static str = "#c64600";
}

mod light {
    pub const ACCENT_COLOR: &'static str = "#1c71d8";
    pub const ACCENT_BG_COLOR: &'static str = "#3584e4";
    pub const ACCENT_FG_COLOR: &'static str = "#ffffff";

    pub const DESTRUCTIVE_COLOR: &'static str = "#c01c28";
    pub const DESTRUCTIVE_BG_COLOR: &'static str = "#e01b24";
    pub const DESTRUCTIVE_FG_COLOR: &'static str = "#ffffff";

    pub const SUCCESS_COLOR: &'static str = "#1b8553";
    pub const SUCCESS_BG_COLOR: &'static str = "#2ec27e";
    pub const SUCCESS_FG_COLOR: &'static str = "#ffffff";

    pub const WARNING_COLOR: &'static str = "#9c6e03";
    pub const WARNING_BG_COLOR: &'static str = "#e5a50a";
    pub const WARNING_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);

    pub const ERROR_COLOR: &'static str = "#c01c28";
    pub const ERROR_BG_COLOR: &'static str = "#e01b24";
    pub const ERROR_FG_COLOR: &'static str = "#ffffff";

    pub const WINDOW_BG_COLOR: &'static str = "#fafafa";
    pub const WINDOW_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);

    pub const HEADERBAR_BG_COLOR: &'static str = "#ffffff";
    pub const HEADERBAR_BACKDROP_COLOR: &'static str = "#fafafa";
    pub const HEADERBAR_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const HEADERBAR_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.12);

    pub const CARD_BG_COLOR: &'static str = "#ffffff";
    pub const CARD_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const CARD_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.07);

    pub const POPOVER_BG_COLOR: &'static str = "#ffffff";
    pub const POPOVER_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const POPOVER_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.07);

    pub const VIEW_BG_COLOR: &'static str = "#ffffff";
    pub const VIEW_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
}

/// The default style options for user interface elements.
///
/// # Variants
///
/// - `Light`: Represents a light color scheme or visual style.
/// - `Dark`: (Commented out) Represents a dark color scheme or visual style.
///           This variant is currently not used or implemented.
///
/// # Examples
///
/// ```
/// // Use the light color scheme as the default style.
/// let style = DefaultStyleSheet::Light;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DefaultStyleSheet {
    #[default]
    /// The light theme.
    Light,
    // Dark,
}

fn is_tiled(idents: &Identifiers) -> bool {
    idents
        .identities()
        .filter(|identity| identity.id() == "Window")
        .any(|identity| identity.classes().contains("tiled"))
}

fn and_match(iter: ClassIter, classes: &[&str]) -> bool {
    classes
        .iter()
        .map(|c| iter.contains(c))
        .fold(true, |a, b| a && b)
}

impl DefaultStyleSheet {
    fn radii(&self, idents: &Identifiers) -> Option<[Unit; 4]> {
        idents
            .identities()
            .next()
            .map(|identity| match identity.id() {
                "Button" | "Tab" => {
                    if identity.classes().matches(&["pill", "circular"]) {
                        [Unit::Percent(50.); 4]
                    } else if identity.classes().matches(&["list", "card"]) {
                        [
                            identity
                                .classes()
                                .matches(&["top", "left"])
                                .then_some(Unit::Absolute(10.))
                                .unwrap_or_default(),
                            identity
                                .classes()
                                .matches(&["top", "right"])
                                .then_some(Unit::Absolute(10.))
                                .unwrap_or_default(),
                            identity
                                .classes()
                                .matches(&["bottom", "right"])
                                .then_some(Unit::Absolute(10.))
                                .unwrap_or_default(),
                            identity
                                .classes()
                                .matches(&["bottom", "left"])
                                .then_some(Unit::Absolute(10.))
                                .unwrap_or_default(),
                        ]
                    } else {
                        [Unit::Absolute(10.); 4]
                    }
                }
                "Radio" => [Unit::Percent(50.); 4],
                // Not final
                _ => match identity.element() {
                    "headerbar" => {
                        if is_tiled(idents) {
                            [Unit::Absolute(0.); 4]
                        } else {
                            [
                                Unit::Absolute(10.),
                                Unit::Absolute(10.),
                                Unit::Absolute(0.),
                                Unit::Absolute(0.),
                            ]
                        }
                    }
                    // The window is actually the whole frame an includes the headerbar.
                    "window" | "popover" | "dialog" => {
                        if is_tiled(idents) {
                            [Unit::Absolute(0.); 4]
                        } else {
                            [Unit::Absolute(10.); 4]
                        }
                    }
                    _ => [
                        identity
                            .classes()
                            .matches(&["top", "left"])
                            .then_some(Unit::Absolute(10.))
                            .unwrap_or_default(),
                        identity
                            .classes()
                            .matches(&["top", "right"])
                            .then_some(Unit::Absolute(10.))
                            .unwrap_or_default(),
                        identity
                            .classes()
                            .matches(&["bottom", "right"])
                            .then_some(Unit::Absolute(10.))
                            .unwrap_or_default(),
                        identity
                            .classes()
                            .matches(&["bottom", "left"])
                            .then_some(Unit::Absolute(10.))
                            .unwrap_or_default(),
                    ],
                },
            })
    }
    fn border(&self, idents: &Identifiers) -> Option<Color> {
        idents
            .identities()
            .next()
            .and_then(|identity| {
                identity
                    .classes()
                    .contains("frame")
                    .then(|| self.foreground(idents))
                    .flatten()
            })
            .map(|color| {
                let mut color = color.unwrap();
                color.set_alpha(0.4);
                color.into()
            })
    }
    fn padding(&self, idents: &Identifiers) -> Option<[u32; 4]> {
        idents
            .identities()
            .filter_map(|identity| match identity.element() {
                "button" => Some([10; 4]),
                _ => None,
            })
            .next()
    }
    fn foreground(&self, idents: &Identifiers) -> Option<Color> {
        idents
            .identities()
            .filter_map(|identity| {
                match self {
                    Self::Light => {
                        match identity.element() {
                            "window" => Some(light::WINDOW_FG_COLOR.into()),
                            "popover" => Some(light::POPOVER_FG_COLOR.into()),
                            "headerbar" => Some(light::HEADERBAR_FG_COLOR.into()),
                            "card" => Some(light::CARD_FG_COLOR.into()),
                            "view" => Some(light::VIEW_FG_COLOR.into()),
                            // Doesn't take into account the hover state yet.
                            _ => identity
                                .classes()
                                .filter_map(|class| match class {
                                    "warning" => Some(light::WARNING_FG_COLOR.into()),
                                    "accent" => Some(light::ACCENT_FG_COLOR.into()),
                                    "destructive-action" => {
                                        Some(light::DESTRUCTIVE_FG_COLOR.into())
                                    }
                                    "success" => Some(light::SUCCESS_FG_COLOR.into()),
                                    "error" => Some(light::ERROR_FG_COLOR.into()),
                                    _ => None,
                                })
                                .next()
                                .filter(|_| {
                                    identity
                                        .classes()
                                        .matches(&["hover", "onclick", "release", "raised"])
                                }),
                        }
                    }
                }
            })
            .next()
    }
    fn button_background(&self, idents: &Identifiers) -> Option<Color> {
        let identity = idents.identities().next().unwrap();
        if identity
            .classes()
            .matches(&["hover", "onclick", "release", "raised"])
        {
            identity
                .classes()
                .flat_map(|class| match class {
                    "accent" => Some(light::ACCENT_BG_COLOR),
                    "destructive-action" => Some(light::DESTRUCTIVE_BG_COLOR),
                    "success" => Some(light::SUCCESS_BG_COLOR),
                    "warning" => Some(light::WARNING_BG_COLOR),
                    "error" => Some(light::ERROR_BG_COLOR),
                    _ => None,
                })
                .next()
                .map(Color::from)
                .or(self.background(idents))
                .or(Some((0, 0, 0, 0.12).into()))
        } else if identity.classes().contains("flat") {
            Some(Color::default())
        } else {
            Some("#14000000".into())
        }
    }
    fn background(&self, idents: &Identifiers) -> Option<Color> {
        let mut identities = idents.identities();
        identities
            .next()
            .and_then(|identity| match self {
                Self::Light => match identity.element() {
                    "headerbar" => Some(light::HEADERBAR_BG_COLOR),
                    "view" => Some(light::VIEW_BG_COLOR),
                    "card" => Some(light::CARD_BG_COLOR),
                    "window" => Some(light::WINDOW_BG_COLOR),
                    "popover" => Some(light::POPOVER_BG_COLOR),
                    // "shade" | "separator" => Some("#12000000"),
                    _ => None,
                },
            })
            .filter(|c| !c.is_empty())
            .map(Color::from)
    }
}

impl Theme<()> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<()> {
        None
    }
}

impl Theme<renderer::shader::rectangle::Fill> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<renderer::shader::rectangle::Fill> {
        let mut fill = renderer::shader::rectangle::Fill::default();
        if let Some(background) = self.background(idents) {
            fill.color = background;
        }
        if let Some(radii) = self.radii(idents) {
            fill.radii = radii.map(|r| r.to_absolute(0.));
        }
        return Some(fill);
    }
}

impl Theme<DivStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<DivStyle> {
        let mut div = DivStyle::default();
        if let Some(background) = self.background(idents) {
            div.background = background;
        }
        if let Some(border_color) = self.border(idents) {
            div.border_width = 1.;
            div.border = border_color;
        }
        if let Some(identity) = idents.identities().next() {
            let border_width = match identity.element() {
                "window" => identity
                    .classes()
                    .contains("frame")
                    .then_some(2.)
                    .unwrap_or_default(),
                _ => identity
                    .classes()
                    .contains("frame")
                    .then_some(1.)
                    .unwrap_or_default(),
            };
            div.border_width = border_width;
        }
        if let Some(radii) = self.radii(idents) {
            div.radii = radii;
        }
        Some(div)
    }
}

impl Theme<ButtonStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<ButtonStyle> {
        let mut div = DivStyle::default();
        if let Some(background) = self.button_background(idents) {
            div.background = background;
        }
        if let Some(border_color) = self.border(idents) {
            div.border_width = 1.;
            div.border = border_color;
        }
        if let Some(radii) = self.radii(idents) {
            div.radii = radii;
        }
        Some(ButtonStyle(div))
    }
}

impl Theme<PaddingStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<PaddingStyle> {
        idents
            .identities()
            .next()
            .and_then(|_| self.padding(idents))
            .map(|padding| PaddingStyle(padding))
    }
}

impl Theme<SeparatorStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<SeparatorStyle> {
        idents.identities().next().map(|_| SeparatorStyle {
            thickness: 1,
            color: "#12000000".into(),
        })
    }
}

impl Theme<ProgressStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<ProgressStyle> {
        idents.identities().next().map(|identity| {
            let color = match identity.classes().next().unwrap_or_default() {
                "accent" => light::ACCENT_COLOR,
                "warning" => light::WARNING_COLOR,
                "error" => light::ERROR_COLOR,
                "success" => light::SUCCESS_COLOR,
                _ => light::ACCENT_BG_COLOR,
            };
            let radii = if identity.classes().contains("osd") {
                [Unit::default(); 4]
            } else {
                [Unit::Percent(50.); 4]
            };
            match self {
                Self::Light => ProgressStyle {
                    throught: Color::from(color),
                    background: Color::from((0, 0, 0, 0.12)),
                    radii,
                },
            }
        })
    }
}

impl Theme<SliderStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<SliderStyle> {
        let progress: Option<ProgressStyle> = self.get_style(idents);

        progress.map(|progress| SliderStyle {
            throught: progress.throught,
            background: progress.background,
            radii: progress.radii,
            handle: Color::default(),
        })
    }
}

impl Theme<ToggleStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<ToggleStyle> {
        idents.identities().next().map(|identity| match self {
            Self::Light => {
                let background: Color;
                let handle = "#ffffff";
                let radii = [Unit::Percent(50.); 4];
                if identity.classes().contains("activated") {
                    match identity.classes().nth(1).unwrap_or_default() {
                        "warning" => background = light::WARNING_BG_COLOR.into(),
                        "error" => background = light::ERROR_BG_COLOR.into(),
                        "success" => background = light::SUCCESS_BG_COLOR.into(),
                        "destructive" => background = light::DESTRUCTIVE_BG_COLOR.into(),
                        "accent" | _ => background = light::ACCENT_BG_COLOR.into(),
                    }
                } else {
                    background = (0, 0, 0, 0.08).into()
                }
                ToggleStyle {
                    padding: [2; 4],
                    background: DivStyle::default().background(background).radii(radii),
                    handle: DivStyle::default()
                        .background(handle)
                        .border((0, 0, 0, 0.2))
                        .border_width(2.)
                        .radii(radii),
                }
            }
        })
    }
}

impl Theme<RadioStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<RadioStyle> {
        idents
            .identities()
            .next()
            .map(|identity| {
                let radii = self.radii(idents).unwrap();
                let style = DivStyle::default().radii(radii);
                match self {
                    Self::Light => {
                        if identity.classes().contains("selected") {
                            style
                                .border(light::ACCENT_COLOR)
                                .background(light::ACCENT_FG_COLOR)
                                .border_width(6.)
                        } else {
                            style.border((0, 0, 0, 0.12)).border_width(2.)
                        }
                    }
                }
            })
            .map(|style| RadioStyle(style))
    }
}

impl<'a> Theme<Attrs<'a>> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<Attrs<'a>> {
        let mut attrs = Attrs::new();
        if let Some(color) = self.foreground(idents).map(|c| c.unwrap().to_color_u8()) {
            attrs.color_opt = Some(renderer::cosmic_text::Color::rgba(
                color.red(),
                color.green(),
                color.blue(),
                color.alpha(),
            ));
        }
        attrs.family = Family::Name("Cantarell");
        Some(attrs)
    }
}

impl<T> ThemeProvider<T> for DefaultStyleSheet
where
    DefaultStyleSheet: Theme<T>,
{
    type ThemeType = Self;

    fn get_theme(&self) -> Self::ThemeType {
        *self
    }
}
