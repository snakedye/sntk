use renderer::{
    cosmic_text::{Attrs, Family},
    shader::{rectangle::Fill, Color},
};
use sntk_core::{
    style::{
        identity::{ClassIter, Identifiers, Identity},
        Theme, ThemeProvider,
    },
    widget::{IconStyle, PaddingStyle},
};

use crate::widget::{
    ButtonStyle, DivStyle, ProgressStyle, RadioStyle, SeparatorStyle, SliderStyle, ToggleStyle,
    Unit,
};

mod palette {
    pub const BLUE_1: &str = "#99c1f1";
    pub const BLUE_2: &str = "#62a0ea";
    pub const BLUE_3: &str = "#3584e4";
    pub const BLUE_4: &str = "#1c71d8";
    pub const BLUE_5: &str = "#1a5fb4";

    pub const GREEN_1: &str = "#8ff0a4";
    pub const GREEN_2: &str = "#57e389";
    pub const GREEN_3: &str = "#33d17a";
    pub const GREEN_4: &str = "#2ec27e";
    pub const GREEN_5: &str = "#26a269";

    pub const YELLOW_1: &str = "#f9f06b";
    pub const YELLOW_2: &str = "#f8e45c";
    pub const YELLOW_3: &str = "#f6d32d";
    pub const YELLOW_4: &str = "#f5c211";
    pub const YELLOW_5: &str = "#e5a50a";

    pub const ORANGE_1: &str = "#ffbe6f";
    pub const ORANGE_2: &str = "#ffa348";
    pub const ORANGE_3: &str = "#ff7800";
    pub const ORANGE_4: &str = "#e66100";
    pub const ORANGE_5: &str = "#c64600";
}

pub mod light {
    pub const ACCENT_COLOR: &str = "#1c71d8";
    pub const ACCENT_BG_COLOR: &str = "#3584e4";
    pub const ACCENT_FG_COLOR: &str = "#ffffff";

    pub const DESTRUCTIVE_COLOR: &str = "#c01c28";
    pub const DESTRUCTIVE_BG_COLOR: &str = "#e01b24";
    pub const DESTRUCTIVE_FG_COLOR: &str = "#ffffff";

    pub const SUCCESS_COLOR: &str = "#1b8553";
    pub const SUCCESS_BG_COLOR: &str = "#2ec27e";
    pub const SUCCESS_FG_COLOR: &str = "#ffffff";

    pub const WARNING_COLOR: &str = "#9c6e03";
    pub const WARNING_BG_COLOR: &str = "#e5a50a";
    pub const WARNING_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);

    pub const ERROR_COLOR: &str = "#c01c28";
    pub const ERROR_BG_COLOR: &str = "#e01b24";
    pub const ERROR_FG_COLOR: &str = "#ffffff";

    pub const WINDOW_BG_COLOR: &str = "#fafafa";
    pub const WINDOW_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);

    pub const HEADERBAR_BG_COLOR: &str = "#ffffff";
    pub const HEADERBAR_BORDER_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const HEADERBAR_BACKDROP_COLOR: &str = "#fafafa";
    pub const HEADERBAR_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const HEADERBAR_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.12);

    pub const SIDEBAR_BG_COLOR: &str = "#ebebeb";
    pub const SIDEBAR_BACKDROP_COLOR: &str = "#f2f2f2";
    pub const SIDEBAR_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const SIDEBAR_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.07);
    pub const SIDEBAR_BORDER_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.12);

    pub const SECONDARY_SIDEBAR_BG_COLOR: &str = "#f3f3f3";
    pub const SECONDARY_SIDEBAR_BACKDROP_COLOR: &str = "#f6f6f6";
    pub const SECONDARY_SIDEBAR_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const SECONDARY_SIDEBAR_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.07);
    pub const SECONDARY_SIDEBAR_BORDER_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.07);

    pub const CARD_BG_COLOR: &str = "#ffffff";
    pub const CARD_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const CARD_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.07);

    pub const DIALOG_BG_COLOR: &str = "#fafafa";
    pub const DIALOG_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);

    pub const POPOVER_BG_COLOR: &str = "#ffffff";
    pub const POPOVER_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
    pub const POPOVER_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.07);

    pub const VIEW_BG_COLOR: &str = "#ffffff";
    pub const VIEW_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);
}

pub mod dark {
    pub const ACCENT_COLOR: &str = "#78aeed";
    pub const ACCENT_BG_COLOR: &str = "#3584e4";
    pub const ACCENT_FG_COLOR: &str = "#ffffff";

    pub const DESTRUCTIVE_COLOR: &str = "#ff7b63";
    pub const DESTRUCTIVE_BG_COLOR: &str = "#c01c28";
    pub const DESTRUCTIVE_FG_COLOR: &str = "#ffffff";

    pub const SUCCESS_COLOR: &str = "#8ff0a4";
    pub const SUCCESS_BG_COLOR: &str = "#26a269";
    pub const SUCCESS_FG_COLOR: &str = "#ffffff";

    pub const WARNING_COLOR: &str = "#f8e45c";
    pub const WARNING_BG_COLOR: &str = "#cd9309";
    pub const WARNING_FG_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.8);

    pub const ERROR_COLOR: &str = "#ff7b63";
    pub const ERROR_BG_COLOR: &str = "#c01c28";
    pub const ERROR_FG_COLOR: &str = "#ffffff";

    pub const WINDOW_BG_COLOR: &str = "#242424";
    pub const WINDOW_FG_COLOR: &str = "#ffffff";

    pub const VIEW_BG_COLOR: &str = "#1e1e1e";
    pub const VIEW_FG_COLOR: &str = "#ffffff";

    pub const HEADERBAR_BG_COLOR: &str = "#303030";
    pub const HEADERBAR_FG_COLOR: &str = "#ffffff";
    pub const HEADERBAR_BORDER_COLOR: &str = "#111111";
    pub const HEADERBAR_BACKDROP_COLOR: &str = "#242424";
    pub const HEADERBAR_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.36);

    pub const SIDEBAR_BG_COLOR: &str = "#303030";
    pub const SIDEBAR_FG_COLOR: &str = "#ffffff";
    pub const SIDEBAR_BACKDROP_COLOR: &str = "#2a2a2a";
    pub const SIDEBAR_BORDER_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.36);
    pub const SIDEBAR_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.25);

    pub const SECONDARY_SIDEBAR_BG_COLOR: &str = "#2a2a2a";
    pub const SECONDARY_SIDEBAR_FG_COLOR: &str = "#ffffff";
    pub const SECONDARY_SIDEBAR_BACKDROP_COLOR: &str = "#272727";
    pub const SECONDARY_SIDEBAR_BORDER_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.36);
    pub const SECONDARY_SIDEBAR_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.25);

    pub const CARD_BG_COLOR: &str = "#ffffff14";
    pub const CARD_FG_COLOR: &str = "#ffffff";
    pub const CARD_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.36);

    pub const DIALOG_BG_COLOR: &str = "#383838";
    pub const DIALOG_FG_COLOR: &str = "#ffffff";

    pub const POPOVER_BG_COLOR: &str = "#383838";
    pub const POPOVER_FG_COLOR: &str = "#ffffff";
    pub const POPOVER_SHADE_COLOR: (u8, u8, u8, f32) = (0, 0, 0, 0.25);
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
    /// The dark theme.
    Dark,
}

fn is_tiled(idents: &Identifiers) -> bool {
    idents
        .identities()
        .filter(|identity| identity.id() == "Window")
        .any(|identity| identity.classes().any(|class| class.starts_with("TILED")))
}

fn window_is(idents: &Identifiers, class: &str) -> bool {
    idents
        .identities()
        .filter(|identity| identity.id() == "Window")
        .any(|identity| identity.classes().contains(class))
}

fn and_match(iter: ClassIter, classes: &[&str]) -> bool {
    classes.iter().map(|c| iter.contains(c)).all(|b| b)
}

fn corners(idents: &Identifiers) -> [Unit; 4] {
    let identity = idents.identities().next().unwrap();
    [
        ["top", "left", "single"]
            .contains(&identity.element())
            .then_some(Unit::Absolute(10.))
            .unwrap_or_default(),
        ["top", "right", "single"]
            .contains(&identity.element())
            .then_some(Unit::Absolute(10.))
            .unwrap_or_default(),
        ["bottom", "right", "single"]
            .contains(&identity.element())
            .then_some(Unit::Absolute(10.))
            .unwrap_or_default(),
        ["bottom", "left", "single"]
            .contains(&identity.element())
            .then_some(Unit::Absolute(10.))
            .unwrap_or_default(),
    ]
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
                        corners(&idents)
                    } else {
                        [Unit::Absolute(10.); 4]
                    }
                }
                "Radio" => [Unit::Percent(50.); 4],
                // Not final
                _ => {
                    identity
                        .classes()
                        .filter_map(|class| match class {
                            "headerbar" => Some({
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
                            }),
                            "sidebar" => Some(if is_tiled(idents) {
                                [Unit::Absolute(0.); 4]
                            } else {
                                match identity.element() {
                                    "left" => [
                                        Unit::Absolute(10.),
                                        Unit::Absolute(0.),
                                        Unit::Absolute(0.),
                                        Unit::Absolute(10.),
                                    ],
                                    "right" => [
                                        Unit::Absolute(0.),
                                        Unit::Absolute(10.),
                                        Unit::Absolute(10.),
                                        Unit::Absolute(0.),
                                    ],
                                    _ => Default::default(),
                                }
                            }),
                            // The window is actually the whole frame an includes the headerbar.
                            "window" | "popover" | "dialog" => Some({
                                if is_tiled(idents) {
                                    [Unit::Absolute(0.); 4]
                                } else {
                                    [Unit::Absolute(10.); 4]
                                }
                            }),
                            _ => None,
                        })
                        .next()
                        .unwrap_or_else(|| corners(&idents))
                }
            })
    }
    fn border(&self, idents: &Identifiers) -> Option<Color> {
        idents.identities().next().and_then(|identity| {
            if !identity.classes().contains("frame") {
                return None;
            }
            identity
                .classes()
                .filter_map(|class| match self {
                    Self::Light => match class {
                        "card" => Some(light::CARD_SHADE_COLOR.into()),
                        "headerbar" => Some(light::HEADERBAR_BORDER_COLOR.into()),
                        "window" => Some({
                            if is_tiled(idents) {
                                light::HEADERBAR_BORDER_COLOR.into()
                            } else {
                                light::HEADERBAR_SHADE_COLOR.into()
                            }
                        }),
                        "popover" => Some(light::POPOVER_SHADE_COLOR.into()),
                        "sidebar" => Some(light::SIDEBAR_BORDER_COLOR.into()),
                        "secondary-sidebar" => Some(light::SECONDARY_SIDEBAR_BORDER_COLOR.into()),
                        _ => None,
                    },
                    Self::Dark => match class {
                        "card" => Some(dark::CARD_SHADE_COLOR.into()),
                        "headerbar" => Some(dark::HEADERBAR_BORDER_COLOR.into()),
                        "window" => Some({
                            if is_tiled(idents) {
                                dark::HEADERBAR_BORDER_COLOR.into()
                            } else {
                                dark::HEADERBAR_SHADE_COLOR.into()
                            }
                        }),
                        "popover" => Some(dark::POPOVER_SHADE_COLOR.into()),
                        "sidebar" => Some(dark::SIDEBAR_BORDER_COLOR.into()),
                        "secondary-sidebar" => Some(dark::SECONDARY_SIDEBAR_BORDER_COLOR.into()),
                        _ => None,
                    },
                })
                .next()
        })
    }
    fn padding(&self, idents: &Identifiers) -> Option<[u32; 4]> {
        idents
            .identities()
            .filter_map(|identity| match identity.id() {
                "Button" => Some([10; 4]),
                _ => None,
            })
            .next()
    }
    fn foreground(&self, idents: &Identifiers) -> Color {
        idents
            .identities()
            .filter_map(|identity| match self {
                Self::Light => identity
                    .classes()
                    .filter_map(|class| match class {
                        "window" => Some(light::WINDOW_FG_COLOR.into()),
                        "popover" => Some(light::POPOVER_FG_COLOR.into()),
                        "headerbar" => Some(light::HEADERBAR_FG_COLOR.into()),
                        "dialog" => Some(light::DIALOG_FG_COLOR.into()),
                        "sidebar" => Some(light::SIDEBAR_FG_COLOR.into()),
                        "secondary-sidebar" => Some(light::SECONDARY_SIDEBAR_FG_COLOR.into()),
                        "card" => Some(light::CARD_FG_COLOR.into()),
                        "view" => Some(light::VIEW_FG_COLOR.into()),
                        "warning" => Some(light::WARNING_FG_COLOR.into()),
                        "accent" => Some(light::ACCENT_FG_COLOR.into()),
                        "destructive-action" => Some(light::DESTRUCTIVE_FG_COLOR.into()),
                        "success" => Some(light::SUCCESS_FG_COLOR.into()),
                        "error" => Some(light::ERROR_FG_COLOR.into()),
                        _ => None,
                    })
                    .next()
                    .filter(|_| !identity.classes().contains("flat")),
                Self::Dark => identity
                    .classes()
                    .filter_map(|class| match class {
                        "window" => Some(dark::WINDOW_FG_COLOR.into()),
                        "popover" => Some(dark::POPOVER_FG_COLOR.into()),
                        "headerbar" => Some(dark::HEADERBAR_FG_COLOR.into()),
                        "dialog" => Some(dark::DIALOG_FG_COLOR.into()),
                        "sidebar" => Some(dark::SIDEBAR_FG_COLOR.into()),
                        "secondary-sidebar" => Some(dark::SECONDARY_SIDEBAR_FG_COLOR.into()),
                        "card" => Some(dark::CARD_FG_COLOR.into()),
                        "view" => Some(dark::VIEW_FG_COLOR.into()),
                        "warning" => Some(dark::WARNING_FG_COLOR.into()),
                        "accent" => Some(dark::ACCENT_FG_COLOR.into()),
                        "destructive-action" => Some(dark::DESTRUCTIVE_FG_COLOR.into()),
                        "success" => Some(dark::SUCCESS_FG_COLOR.into()),
                        "error" => Some(dark::ERROR_FG_COLOR.into()),
                        _ => None,
                    })
                    .next()
                    .filter(|_| !identity.classes().contains("flat")),
            })
            .next()
            .unwrap_or_else(|| {
                if self == &Self::Light {
                    light::WINDOW_FG_COLOR.into()
                } else {
                    dark::WINDOW_FG_COLOR.into()
                }
            })
    }
    fn accent_color_background(&self, identity: &Identity) -> Option<Color> {
        identity
            .classes()
            .flat_map(|class| match self {
                Self::Light => match class {
                    "accent" => Some(light::ACCENT_BG_COLOR),
                    "destructive-action" => Some(light::DESTRUCTIVE_BG_COLOR),
                    "success" => Some(light::SUCCESS_BG_COLOR),
                    "warning" => Some(light::WARNING_BG_COLOR),
                    "error" => Some(light::ERROR_BG_COLOR),
                    _ => None,
                },
                Self::Dark => match class {
                    "accent" => Some(dark::ACCENT_BG_COLOR),
                    "destructive-action" => Some(dark::DESTRUCTIVE_BG_COLOR),
                    "success" => Some(dark::SUCCESS_BG_COLOR),
                    "warning" => Some(dark::WARNING_BG_COLOR),
                    "error" => Some(dark::ERROR_BG_COLOR),
                    _ => None,
                },
            })
            .next()
            .map(Color::from)
    }
    fn button_background(&self, idents: &Identifiers) -> Option<Color> {
        let identity = idents.identities().next().unwrap();

        self.accent_color_background(&identity)
            .or_else(|| match self {
                Self::Light => Some((0, 0, 0, 0.08).into()),
                Self::Dark => Some((u8::MAX, u8::MAX, u8::MAX, 0.08).into()),
            })
            .or(self.palette(idents))
            .map(|color| {
                if identity.classes().matches(&["hover", "onclick", "release"]) {
                    let ts_color = color.unwrap();
                    Color::new(
                        renderer::tiny_skia::Color::from_rgba(
                            ts_color.red() * 0.92,
                            ts_color.green() * 0.92,
                            ts_color.blue() * 0.92,
                            (ts_color.alpha() * 1.5).clamp(0., 1.),
                        )
                        .unwrap(),
                    )
                } else if identity.classes().contains("flat") {
                    Color::default()
                } else {
                    color
                }
            })
    }
    fn palette(&self, idents: &Identifiers) -> Option<Color> {
        let mut identities = idents.identities();

        identities
            .next()
            .and_then(|identity| {
                identity
                    .classes()
                    .filter_map(|class| match class {
                        "blue_1" => Some(palette::BLUE_1),
                        "blue_2" => Some(palette::BLUE_2),
                        "blue_3" => Some(palette::BLUE_3),
                        "blue_4" => Some(palette::BLUE_4),
                        "blue_5" => Some(palette::BLUE_5),
                        "green_1" => Some(palette::GREEN_1),
                        "green_2" => Some(palette::GREEN_2),
                        "green_3" => Some(palette::GREEN_3),
                        "green_4" => Some(palette::GREEN_4),
                        "green_5" => Some(palette::GREEN_5),
                        "yellow_1" => Some(palette::YELLOW_1),
                        "yellow_2" => Some(palette::YELLOW_2),
                        "yellow_3" => Some(palette::YELLOW_3),
                        "yellow_4" => Some(palette::YELLOW_4),
                        "yellow_5" => Some(palette::YELLOW_5),
                        "orange_1" => Some(palette::ORANGE_1),
                        "orange_2" => Some(palette::ORANGE_2),
                        "orange_3" => Some(palette::ORANGE_3),
                        "orange_4" => Some(palette::ORANGE_4),
                        "orange_5" => Some(palette::ORANGE_5),
                        "accent" => Some(light::ACCENT_COLOR),
                        "destructive" => Some(light::DESTRUCTIVE_COLOR),
                        "warning" => Some(light::WARNING_COLOR),
                        "success" => Some(light::SUCCESS_COLOR),
                        "error" => Some(light::ERROR_COLOR),
                        // "shade" | "separator" => Some("#12000000"),
                        _ => match self {
                            Self::Light => match class {
                                "headerbar" => Some(if window_is(idents, "activated") {
                                    light::HEADERBAR_BG_COLOR
                                } else {
                                    light::HEADERBAR_BACKDROP_COLOR
                                }),
                                "dialog" => Some(light::DIALOG_BG_COLOR),
                                "view" => Some(light::VIEW_BG_COLOR),
                                "card" => Some(light::CARD_BG_COLOR),
                                "window" => Some(light::WINDOW_BG_COLOR),
                                "popover" => Some(light::POPOVER_BG_COLOR),
                                "sidebar" => Some(if window_is(idents, "activated") {
                                    light::SIDEBAR_BG_COLOR
                                } else {
                                    light::SIDEBAR_BACKDROP_COLOR
                                }),
                                "secondary-sidebar" => Some(light::SECONDARY_SIDEBAR_BG_COLOR),
                                _ => None,
                            },
                            Self::Dark => match class {
                                "headerbar" => Some(if window_is(idents, "activated") {
                                    dark::HEADERBAR_BG_COLOR
                                } else {
                                    dark::HEADERBAR_BACKDROP_COLOR
                                }),
                                "dialog" => Some(dark::DIALOG_BG_COLOR),
                                "view" => Some(dark::VIEW_BG_COLOR),
                                "card" => Some(dark::CARD_BG_COLOR),
                                "window" => Some(dark::WINDOW_BG_COLOR),
                                "popover" => Some(dark::POPOVER_BG_COLOR),
                                "sidebar" => Some(if window_is(idents, "activated") {
                                    dark::SIDEBAR_BG_COLOR
                                } else {
                                    dark::SIDEBAR_BACKDROP_COLOR
                                }),
                                "secondary-sidebar" => Some(dark::SECONDARY_SIDEBAR_BG_COLOR),
                                _ => None,
                            },
                        },
                    })
                    .next()
            })
            .filter(|c| !c.is_empty())
            .map(Color::from)
    }
}

impl Theme<()> for DefaultStyleSheet {
    fn get_style(&self, _idents: &Identifiers) -> Option<()> {
        None
    }
}

impl Theme<Fill> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<Fill> {
        let mut fill = Fill::default();

        if let Some(background) = self.palette(idents) {
            fill.color = background;
        }
        if let Some(radii) = self.radii(idents) {
            fill.radii = radii.map(|r| r.to_absolute(0.));
        }
        Some(fill)
    }
}

impl Theme<DivStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<DivStyle> {
        let mut div = DivStyle::default();
        if let Some(background) = self.palette(idents) {
            div.background = background;
        }
        if let Some(border_color) = self.border(idents) {
            div.border = border_color;
        }
        if let Some(identity) = idents.identities().next() {
            if identity.classes().contains("frame") {
                div.border_width = if window_is(idents, "maximized") {
                    0.
                } else {
                    2.
                };
            }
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

impl Theme<IconStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<IconStyle> {
        Some(IconStyle(self.foreground(idents)))
    }
}

impl Theme<PaddingStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<PaddingStyle> {
        idents
            .identities()
            .next()
            .and_then(|_| self.padding(idents))
            .map(PaddingStyle)
    }
}

impl Theme<SeparatorStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<SeparatorStyle> {
        idents.identities().next().map(|identity| {
            let color = match self {
                Self::Light => identity
                    .classes()
                    .filter_map(|class| match class {
                        "headerbar" => Some(light::HEADERBAR_SHADE_COLOR),
                        "card" => Some(light::CARD_SHADE_COLOR),
                        "popover" => Some(light::POPOVER_SHADE_COLOR),
                        "sidebar" => Some(light::SIDEBAR_BORDER_COLOR),
                        "secondary-sidebar" => Some(light::SECONDARY_SIDEBAR_BORDER_COLOR),
                        _ => None,
                    })
                    .next()
                    .unwrap_or(light::CARD_SHADE_COLOR),
                Self::Dark => identity
                    .classes()
                    .filter_map(|class| match class {
                        "headerbar" => Some(dark::HEADERBAR_SHADE_COLOR),
                        "card" => Some(dark::CARD_SHADE_COLOR),
                        "popover" => Some(dark::POPOVER_SHADE_COLOR),
                        "sidebar" => Some(dark::SIDEBAR_BORDER_COLOR),
                        "secondary-sidebar" => Some(dark::SECONDARY_SIDEBAR_BORDER_COLOR),
                        _ => None,
                    })
                    .next()
                    .unwrap_or((255, 255, 255, 0.15)),
            };
            SeparatorStyle::Color(color.into())
        })
    }
}

impl Theme<ProgressStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<ProgressStyle> {
        idents.identities().next().map(|identity| {
            let color = self
                .accent_color_background(&identity)
                .unwrap_or_else(|| match self {
                    Self::Light => light::ACCENT_BG_COLOR.into(),
                    Self::Dark => dark::ACCENT_BG_COLOR.into(),
                });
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
                Self::Dark => ProgressStyle {
                    throught: Color::from(color),
                    background: Color::from((255, 255, 255, 0.12)),
                    radii,
                },
            }
        })
    }
}

impl Theme<SliderStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<SliderStyle> {
        let progress: Option<ProgressStyle> = self.get_style(idents);
        let handle = DivStyle::default().radii([Unit::Percent(50.); 4]);

        progress.map(|progress| SliderStyle {
            throught: progress.throught,
            background: progress.background,
            radii: progress.radii,
            handle: handle
                .background((255, 255, 255, 1.))
                .border_width(2.)
                .border((0, 0, 0, 0.12)),
        })
    }
}

impl Theme<ToggleStyle> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<ToggleStyle> {
        idents.identities().next().map(|identity| {
            let background: Color;
            let handle = "#ffffff";
            let radii = [Unit::Percent(50.); 4];
            match self {
                Self::Light => {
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
                }
                Self::Dark => {
                    if identity.classes().contains("activated") {
                        match identity.classes().nth(1).unwrap_or_default() {
                            "warning" => background = dark::WARNING_BG_COLOR.into(),
                            "error" => background = dark::ERROR_BG_COLOR.into(),
                            "success" => background = dark::SUCCESS_BG_COLOR.into(),
                            "destructive" => background = dark::DESTRUCTIVE_BG_COLOR.into(),
                            "accent" | _ => background = dark::ACCENT_BG_COLOR.into(),
                        }
                    } else {
                        background = (255, 255, 255, 0.08).into()
                    }
                }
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
                    Self::Dark => {
                        if identity.classes().contains("selected") {
                            style
                                .border(dark::ACCENT_COLOR)
                                .background(dark::ACCENT_FG_COLOR)
                                .border_width(6.)
                        } else {
                            style.border((255, 255, 255, 0.12)).border_width(2.)
                        }
                    }
                }
            })
            .map(RadioStyle)
    }
}

impl<'a> Theme<Attrs<'a>> for DefaultStyleSheet {
    fn get_style(&self, idents: &Identifiers) -> Option<Attrs<'a>> {
        let mut attrs = Attrs::new();
        let color = self.foreground(idents).unwrap().to_color_u8();
        attrs.color_opt = Some(renderer::cosmic_text::Color::rgba(
            color.red(),
            color.green(),
            color.blue(),
            color.alpha(),
        ));
        if let Some(identity) = idents.identities().next() {
            if identity.classes().contains("italic") {
                attrs = attrs.style(renderer::cosmic_text::Style::Italic)
            }
            if identity.classes().contains("bold") {
                attrs = attrs.weight(renderer::cosmic_text::Weight::BOLD)
            } else if identity.classes().contains("medium") {
                attrs = attrs.weight(renderer::cosmic_text::Weight::MEDIUM)
            } else if identity.classes().contains("thin") {
                attrs = attrs.weight(renderer::cosmic_text::Weight::THIN)
            }
        }
        attrs.family = Family::Name("Inter");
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
