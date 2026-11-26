use pathfinder_color::ColorU;
use pathfinder_geometry::vector::vec2f;
use serde::{Deserialize, Serialize};
use ui_components::tooltip::{Params as TooltipParams, Tooltip as TooltipComponent};
use ui_components::{Component as _, Options as ComponentOptions};
use warp_core::ui::theme::Fill as ThemeFill;
use warpui::elements::{
    Border, ChildAnchor, ConstrainedBox, Container, CornerRadius, Element, Hoverable,
    MouseStateHandle, OffsetPositioning, ParentAnchor, ParentElement, ParentOffsetBounds, Radius,
    Stack,
};
use warpui::platform::Cursor;

use crate::appearance::Appearance;
use crate::ui_components::icons::Icon;

const COLOR_DOT_SIZE: f32 = 16.;

/// Colors a tab or tab group can be given, in picker order.
pub(crate) const TAB_COLOR_OPTIONS: [TabColor; 15] = [
    TabColor::Red,
    TabColor::Orange,
    TabColor::Yellow,
    TabColor::Lime,
    TabColor::Green,
    TabColor::Mint,
    TabColor::Cyan,
    TabColor::Sky,
    TabColor::Blue,
    TabColor::Indigo,
    TabColor::Purple,
    TabColor::Magenta,
    TabColor::Pink,
    TabColor::Brown,
    TabColor::Gray,
];

/// A tab chrome color, deliberately *not* routed through the theme's ANSI palette.
///
/// A tab color identifies a tab at a glance across a long sidebar, which is a different job from
/// coloring terminal output: terminal ANSI colors are tuned to sit quietly behind text, and many
/// themes render them desaturated enough that a tinted row is nearly indistinguishable from an
/// untinted one. Each variant is a fixed hue that looks like its name on both light and dark
/// backgrounds. The ANSI-named variants serialize exactly as the theme's ANSI color names do, so
/// colors stored before this type existed still load.
#[derive(
    Clone,
    Copy,
    Debug,
    Hash,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    settings_value::SettingsValue,
    strum_macros::Display,
    strum_macros::EnumString,
)]
#[schemars(description = "A tab color.", rename_all = "snake_case")]
#[serde(rename_all = "lowercase")]
#[strum(ascii_case_insensitive)]
pub enum TabColor {
    Red,
    Orange,
    Yellow,
    Lime,
    Green,
    Mint,
    Cyan,
    Sky,
    Blue,
    Indigo,
    Purple,
    Magenta,
    Pink,
    Brown,
    Gray,
    /// Not offered in the picker; kept so colors stored from the ANSI palette still load.
    Black,
    /// Not offered in the picker; kept so colors stored from the ANSI palette still load.
    White,
}

impl TabColor {
    pub(crate) fn to_coloru(self) -> ColorU {
        let (r, g, b) = match self {
            TabColor::Red => (229, 83, 75),
            TabColor::Orange => (232, 131, 58),
            TabColor::Yellow => (217, 177, 59),
            TabColor::Lime => (163, 196, 74),
            TabColor::Green => (87, 171, 90),
            TabColor::Mint => (63, 185, 143),
            TabColor::Cyan => (57, 182, 200),
            TabColor::Sky => (79, 163, 224),
            TabColor::Blue => (91, 127, 230),
            TabColor::Indigo => (122, 111, 224),
            TabColor::Purple => (163, 113, 247),
            TabColor::Magenta => (211, 95, 196),
            TabColor::Pink => (224, 108, 159),
            TabColor::Brown => (169, 120, 90),
            TabColor::Gray | TabColor::Black => (139, 148, 158),
            TabColor::White => (230, 232, 235),
        };
        ColorU { r, g, b, a: 255 }
    }

    /// The name shown in the color picker.
    pub(crate) fn label(self) -> &'static str {
        match self {
            TabColor::Red => "Vermelho",
            TabColor::Orange => "Laranja",
            TabColor::Yellow => "Amarelo",
            TabColor::Lime => "Lima",
            TabColor::Green => "Verde",
            TabColor::Mint => "Menta",
            TabColor::Cyan => "Ciano",
            TabColor::Sky => "Céu",
            TabColor::Blue => "Azul",
            TabColor::Indigo => "Índigo",
            TabColor::Purple => "Roxo",
            TabColor::Magenta => "Magenta",
            TabColor::Pink => "Rosa",
            TabColor::Brown => "Marrom",
            TabColor::Gray => "Cinza",
            TabColor::Black => "Preto",
            TabColor::White => "Branco",
        }
    }
}

/// Shades a tab can take of its group's color, lightest first.
pub(crate) const TAB_SHADE_OPTIONS: [TabShade; 5] = [
    TabShade::Lightest,
    TabShade::Lighter,
    TabShade::Base,
    TabShade::Darker,
    TabShade::Darkest,
];

/// A lighter or darker step of a group's color, so the tabs of one group can be told apart while
/// still reading as that group.
#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TabShade {
    Lightest,
    Lighter,
    #[default]
    Base,
    Darker,
    Darkest,
}

impl TabShade {
    /// `color` in this shade.
    pub(crate) fn apply(self, color: ColorU) -> ColorU {
        let (toward, share) = match self {
            TabShade::Lightest => (255., 0.6),
            TabShade::Lighter => (255., 0.3),
            TabShade::Base => return color,
            TabShade::Darker => (0., 0.3),
            TabShade::Darkest => (0., 0.55),
        };
        let mix = |channel: u8| (f32::from(channel) * (1. - share) + toward * share).round() as u8;
        ColorU {
            r: mix(color.r),
            g: mix(color.g),
            b: mix(color.b),
            a: color.a,
        }
    }

    /// The name shown in the shade picker.
    pub(crate) fn label(self) -> &'static str {
        match self {
            TabShade::Lightest => "Bem mais claro",
            TabShade::Lighter => "Mais claro",
            TabShade::Base => "Cor do grupo",
            TabShade::Darker => "Mais escuro",
            TabShade::Darkest => "Bem mais escuro",
        }
    }
}

/// Renders a hoverable color dot with selection ring, tooltip, and pointer cursor.
/// For the no-color option, pass `is_no_color: true` to show a slash overlay.
/// Returns a `Hoverable` so callers can chain `.on_click(...)` before `.finish()`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_color_dot(
    mouse_state: MouseStateHandle,
    dot_color: ColorU,
    is_selected: bool,
    ring_color: ColorU,
    is_no_color: bool,
    foreground_color: ThemeFill,
    tooltip_text: String,
    appearance: &Appearance,
) -> Hoverable {
    Hoverable::new(mouse_state, move |state| {
        let overlay: Option<Box<dyn Element>> = if is_no_color {
            Some(Icon::SlashCircle.to_warpui_icon(foreground_color).finish())
        } else {
            None
        };

        let dot_element = render_dot_element(dot_color, is_selected, ring_color, overlay);

        if state.is_hovered() {
            let tooltip_element = TooltipComponent.render(
                appearance,
                TooltipParams {
                    label: tooltip_text.clone().into(),
                    options: ComponentOptions::default(appearance),
                },
            );
            Stack::new()
                .with_child(dot_element)
                .with_positioned_child(
                    tooltip_element,
                    OffsetPositioning::offset_from_parent(
                        vec2f(0., -4.),
                        ParentOffsetBounds::Unbounded,
                        ParentAnchor::TopMiddle,
                        ChildAnchor::BottomMiddle,
                    ),
                )
                .finish()
        } else {
            dot_element
        }
    })
    .with_cursor(Cursor::PointingHand)
}

/// Pure visual element: circular dot with optional overlay and selection ring.
fn render_dot_element(
    dot_color: ColorU,
    is_selected: bool,
    ring_color: ColorU,
    overlay: Option<Box<dyn Element>>,
) -> Box<dyn Element> {
    let dot = ConstrainedBox::new(Icon::Ellipse.to_warpui_icon(dot_color.into()).finish())
        .with_width(COLOR_DOT_SIZE)
        .with_height(COLOR_DOT_SIZE)
        .finish();

    let inner = if let Some(overlay_element) = overlay {
        let overlay_sized = ConstrainedBox::new(overlay_element)
            .with_width(COLOR_DOT_SIZE)
            .with_height(COLOR_DOT_SIZE)
            .finish();
        Stack::new()
            .with_child(dot)
            .with_child(overlay_sized)
            .finish()
    } else {
        dot
    };

    let border_color = if is_selected {
        ring_color
    } else {
        ColorU::transparent_black()
    };

    Container::new(inner)
        .with_border(Border::all(2.).with_border_color(border_color))
        .with_corner_radius(CornerRadius::with_all(Radius::Percentage(50.)))
        .finish()
}

#[cfg(test)]
#[path = "color_dot_tests.rs"]
mod tests;
