use super::{TAB_COLOR_OPTIONS, TAB_SHADE_OPTIONS, TabColor, TabShade};
use crate::tab::SelectedTabColor;

#[test]
fn colors_stored_from_the_ansi_palette_still_load() {
    for (stored, expected) in [
        ("black", TabColor::Black),
        ("red", TabColor::Red),
        ("green", TabColor::Green),
        ("yellow", TabColor::Yellow),
        ("blue", TabColor::Blue),
        ("magenta", TabColor::Magenta),
        ("cyan", TabColor::Cyan),
        ("white", TabColor::White),
    ] {
        assert_eq!(serde_yaml::from_str::<TabColor>(stored).unwrap(), expected);
    }
    assert_eq!(
        serde_yaml::from_str::<SelectedTabColor>("!Color magenta").unwrap(),
        SelectedTabColor::Color(TabColor::Magenta)
    );
}

#[test]
fn every_offered_color_round_trips_and_parses_by_name() {
    for color in TAB_COLOR_OPTIONS {
        let stored = serde_yaml::to_string(&SelectedTabColor::Color(color)).unwrap();
        assert_eq!(
            serde_yaml::from_str::<SelectedTabColor>(&stored).unwrap(),
            SelectedTabColor::Color(color)
        );
        let name = color.to_string().to_ascii_lowercase();
        assert_eq!(name.parse::<TabColor>().unwrap(), color);
    }
}

#[test]
fn shades_run_from_lightest_to_darkest_around_the_group_color() {
    let base = TabColor::Blue.to_coloru();
    let brightness = |shade: TabShade| {
        let color = shade.apply(base);
        u32::from(color.r) + u32::from(color.g) + u32::from(color.b)
    };
    assert_eq!(TabShade::Base.apply(base), base);
    assert!(TAB_SHADE_OPTIONS.is_sorted_by(|a, b| brightness(*a) > brightness(*b)));
}
