use super::{layout, placement};
use rune::{Align, ScreenEdge};
use rune_host::overlay::{Placement, placement::position_in_with_pointer_policy};

#[test]
fn centers_above_the_foreground_app_at_two_display_scales() {
    // The secondary monitor is left of the primary, with a top-docked taskbar.
    let display = ((-1920, 0), (1920, 1080));
    let work_area = ((-1920, 40), (1920, 1040));
    let bounds = Placement {
        size: layout(12.0).size,
        edge: ScreenEdge::Top,
        margin: 0.0,
        align: Align::Start,
        inset: 0.0,
    };
    for (scale, expected) in [(1.0, 56), (1.5, 64)] {
        let origin = position_in_with_pointer_policy(
            display,
            work_area,
            scale,
            bounds,
            Some(placement()),
            None,
            rune::PointerEdgePolicy::Clamp,
        );
        assert_eq!(origin.y, expected);
        let width = (f64::from(bounds.size.0) * scale).round() as i32;
        assert!((2 * origin.x + width + 1920).abs() <= 1);
    }
}

#[test]
fn pill_grows_with_font_size() {
    let small = layout(10.0);
    let large = layout(16.0);
    assert!(large.size.0 > small.size.0 && large.size.1 > small.size.1);
}
