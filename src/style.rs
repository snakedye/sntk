use renderer::{
    cosmic_text::{Attrs, Family},
    shader::Color,
};
use sntk_core::style::{
    identity::{Ident, Identifiers},
    StyleSheet,
};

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

fn is_tiled(idents: &Identifiers) -> bool {
    idents
        .identities()
        .filter(|identity| identity.id() == "window")
        .any(|identity| identity.classes().contains("tiled"))
}

fn has_window(idents: &Identifiers) -> bool {
    idents
        .identities()
        .any(|identity| identity.id() == "window")
}

impl DefaultStyleSheet {
    fn radii(&self, idents: &Identifiers) -> Option<[Unit; 4]> {
        idents
            .identities()
            .next()
            .map(|identity| match identity.element() {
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
    fn padding(&self, idents: &Identifiers) -> Option<[f32; 4]> {
        idents
            .identities()
            .filter_map(|identity| match identity.element() {
                "button" => Some([10.; 4]),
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
                            // Doesn't take into account the hover state yet.
                            "button" => identity
                                .classes()
                                .filter_map(|class| match class {
                                    "warning" => Some("#cc000000"),
                                    "accent" | "destructive-action" | "success" | "error" => {
                                        Some("#ffffff")
                                    }
                                    _ => None,
                                })
                                .next()
                                .filter(|_| {
                                    identity
                                        .classes()
                                        .matches(&["hover", "onclick", "release", "raised"])
                                })
                                .map(Color::from),
                            "window" => Some((0, 0, 0, 0.8).into()),
                            _ => None,
                        }
                    }
                }
            })
            .next()
    }
    fn background(&self, idents: &Identifiers) -> Option<Color> {
        let mut identities = idents.identities();
        identities
            .next()
            .and_then(|identity| {
                match self {
                    Self::Light => {
                        match identity.element() {
                            "headerbar" | "view" | "card" => Some("#ffffff"),
                            "sidebar" => Some("#ebebeb"),
                            "window" => Some("#fafafa"),
                            "popover" | "dialog" => Some("#cc000000"),
                            "shade" | "separator" => Some("#12000000"),
                            // Doesn't take into account the hover state yet.
                            "button" => {
                                if identity
                                    .classes()
                                    .matches(&["hover", "onclick", "release", "raised"])
                                {
                                    identity
                                        .classes()
                                        .flat_map(|class| match class {
                                            "accent" => Some("#3584e4"),
                                            "destructive-action" => Some("#e01b24"),
                                            "success" => Some("#2ec27e"),
                                            "warning" => Some("#e5a50a"),
                                            "error" => Some("#e01b24"),
                                            "background" => Some("#fafafa"),
                                            "view" => Some("#ffffff"),
                                            "osd" => Some("#cc000000"),
                                            _ => None,
                                        })
                                        .next()
                                        .or(Some("#14000000"))
                                } else if identity.classes().contains("flat") {
                                    Some("#00000000")
                                } else {
                                    Some("#14000000")
                                }
                            }
                            _ => None,
                        }
                    }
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

impl StyleSheet<renderer::shader::rectangle::Fill> for DefaultStyleSheet {
    fn style(&self, idents: &Identifiers) -> Option<renderer::shader::rectangle::Fill> {
        let mut fill = renderer::shader::rectangle::Fill::default();
        if let Some(background) = self.background(idents) {
            fill.color = background;
        }
        if let Some(radii) = self.radii(idents) {
            fill.radii = radii.map(|r| r.to_absolute(0.));
        }
        return  Some(fill);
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

impl StyleSheet<[f32; 4]> for DefaultStyleSheet {
    fn style(&self, idents: &Identifiers) -> Option<[f32; 4]> {
        idents
            .identities()
            .next()
            .and_then(|identity| match identity.id() {
                "Padding" => self.padding(idents),
                _ => None,
            })
    }
}

impl<'a> StyleSheet<Attrs<'a>> for DefaultStyleSheet {
    fn style(&self, idents: &Identifiers) -> Option<Attrs<'a>> {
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
