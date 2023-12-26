use renderer::{
    cosmic_text::{Attrs, Family},
    shader::Color,
};
use sntk_core::style::{identity::Identifiers, StyleSheet};

use crate::widget::{DivStyle, Unit};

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

impl DefaultStyleSheet {
    fn radii(&self, idents: &Identifiers) -> Option<[Unit; 4]> {
        idents
            .identities()
            .next()
            .map(|identity| match identity.element() {
                "headerbar" => {
                    if identity.classes().matches(&[
                        "tiled_top",
                        "tiled_right",
                        "tiled_bottom",
                        "tiled_left",
                    ]) {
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
                "window" => {
                    if identity.classes().matches(&[
                        "tiled_top",
                        "tiled_right",
                        "tiled_bottom",
                        "tiled_left",
                    ]) {
                        [Unit::Absolute(0.); 4]
                    } else {
                        [Unit::Absolute(10.); 4]
                    }
                }
                "button" | "tab" => match identity.classes().next().unwrap_or_default() {
                    "pill" | "circular" => [Unit::Percent(50.); 4],
                    _ => [Unit::Percent(10.); 4],
                },
                // Not final
                _ => [Unit::Percent(10.); 4],
            })
    }
    fn border(&self, idents: &Identifiers) -> Option<Color> {
        idents
            .identities()
            .next()
            .and_then(|identity| identity.classes().contains("frame").then_some("#4d000000"))
            .map(Color::from)
    }
    fn foreground(&self, idents: &Identifiers) -> Option<Color> {
        idents
            .identities()
            .filter_map(|identity| {
                match identity.element() {
                    // Doesn't take into account the hover state yet.
                    "button" => identity
                        .classes()
                        .filter_map(|class| match self {
                            Self::Light => match class {
                                "warning" => Some("#cc000000"),
                                "accent" | "destructive-action" | "success" | "error" => {
                                    Some("#ffffff")
                                }
                                _ => None,
                            },
                        })
                        .next()
                        .map(Color::from),
                    _ => None,
                }
            })
            .next()
    }
    fn background(&self, idents: &Identifiers) -> Option<Color> {
        let mut identities = idents.identities();
        identities
            .next()
            .and_then(|identity| {
                match identity.element() {
                    "headerbar" | "view" => Some("#ffffff"),
                    "sidebar" => Some("#ebebeb"),
                    "window" => Some("#fafafa"),
                    // Doesn't take into account the hover state yet.
                    "button" => {
                        if identity.classes().matches(&["hover", "onclick", "release"]) {
                            identity
                                .classes()
                                .filter_map(|class| match self {
                                    Self::Light => match class {
                                        "accent" => Some("#3584e4"),
                                        "destructive-action" => Some("#e01b24"),
                                        "success" => Some("#2ec27e"),
                                        "warning" => Some("#e5a50a"),
                                        "error" => Some("#e01b24"),
                                        "background" => Some("#fafafa"),
                                        "view" => Some("#ffffff"),
                                        "osd" => Some("#cc000000"),
                                        _ => None,
                                    },
                                })
                                .next()
                        } else {
                            Some("#33000000")
                        }
                    }
                    _ => None,
                }
            })
            .filter(|c| !c.is_empty())
            .map(Color::from)
    }
}

impl StyleSheet<()> for DefaultStyleSheet {
    fn style(&self, idents: &Identifiers) -> Option<()> {
        None
    }
}

impl StyleSheet<DivStyle> for DefaultStyleSheet {
    fn style(&self, idents: &Identifiers) -> Option<DivStyle> {
        let mut div = DivStyle::default();
        if let Some(background) = self.background(idents) {
            div.background = background;
        }
        if let Some(border_color) = self.border(idents) {
            div.border_width = 1.;
            div.border = border_color;
        }
        if let Some(radii) = self.radii(idents) {
            div.radii = radii;
        }
        Some(div)
    }
}

impl StyleSheet<Attrs<'static>> for DefaultStyleSheet {
    fn style(&self, idents: &Identifiers) -> Option<Attrs<'static>> {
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
