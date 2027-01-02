use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use rune::{
    Align, App, AppHandle, AppSpec, Availability, Color, Cx, DisplayTarget, El, Family, KeyPolicy,
    NativeDisplayId, OverlayInput, OverlayOptions, OverlayPlacement, OverlaySpec, RendererKind,
    RunOptions, ScreenEdge, TextStyle, Tx, WindowSpec, el, row, text,
};

mod breaks;

const PREVIEW_DURATION: Duration = Duration::from_secs(60);
const FADE: Duration = Duration::from_millis(240);
const FRAME: Duration = Duration::from_millis(16);
const LABEL: &str = "Focus ends in";

struct Layout {
    font: TextStyle,
    size: (f32, f32),
    gap: f32,
    offset: f32,
}

fn layout(px: f32) -> Layout {
    let font = TextStyle::new(px, 400.0)
        .family(Family::Named("Segoe UI"))
        .features("'tnum' 1");
    let (label, height) = rune::text::measure(LABEL, &[], font, None);
    let (timer, _) = rune::text::measure("60s", &[], font, None);
    let gap = (px * 0.4).round();
    let width = label + gap + timer + 2.4 * px;
    let offset =
        rune::text::ink(LABEL, font).map_or(0.0, |ink| (height / 2.0 - ink.centre()[1]).round());
    Layout {
        font,
        size: (
            (width / 2.0).ceil() * 2.0,
            (height / 2.0 + px * 0.55).ceil() * 2.0,
        ),
        gap,
        offset,
    }
}

struct Notification {
    appearance: crate::Appearance,
    layout: Layout,
    app: AppHandle<()>,
    deadline: Option<Instant>,
    seconds: u64,
    opacity: f32,
    unavailable: Rc<Cell<bool>>,
}

pub fn run(appearance: crate::Appearance, kind: Option<toma_core::Break>) -> Result<(), String> {
    if let Some(root) = std::env::var_os("WINDIR") {
        let face = std::path::PathBuf::from(root).join("Fonts/segoeui.ttf");
        if let Ok(bytes) = std::fs::read(face) {
            rune::text::add_font(bytes);
        }
    }
    if let Some(kind) = kind {
        return breaks::run(appearance, kind);
    }
    let unavailable = Rc::new(Cell::new(false));
    let status = unavailable.clone();
    rune::try_run_windows_with_args(RunOptions::default(), [], move |_| {
        let layout = layout(f32::from(appearance.font_size));
        let mut app = App::new(AppSpec::new("Toma", layout.size, || (), |_, _| el())).windowless();
        let options = OverlayOptions {
            display: foreground_monitor(),
            placement: Some(placement()),
            keys: KeyPolicy::None,
            input: OverlayInput::None,
            ..Default::default()
        };
        let notification = OverlaySpec::new("Toma break notification", layout.size, view)
            .options(options)
            .font_smoothing(rune::FontSmoothing::DirectWrite)
            .renderer(RendererKind::Cpu)
            .poll(poll)
            .on_availability(|state, availability, _| {
                if availability == Availability::Unavailable {
                    state.unavailable.set(true);
                    state.app.quit();
                }
            });
        let overlay = app.overlay(
            notification,
            Notification {
                appearance,
                layout,
                app: app.handle(),
                deadline: None,
                seconds: PREVIEW_DURATION.as_secs(),
                opacity: 0.0,
                unavailable: status,
            },
        );
        overlay.show();
        [WindowSpec::from_app("toma", app)]
    })?;
    if unavailable.get() {
        return Err("Rune could not show the notification overlay".into());
    }
    Ok(())
}

fn placement() -> OverlayPlacement {
    OverlayPlacement::Edge {
        edge: ScreenEdge::Top,
        margin: 16.0,
        align: Align::Center,
        inset: 0.0,
    }
}

#[allow(unsafe_code)]
fn foreground_monitor() -> DisplayTarget {
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromWindow};
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    // SAFETY: Both queries use opaque handles without dereferencing or taking ownership.
    let monitor = unsafe { MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY) };
    if monitor.is_null() {
        DisplayTarget::Primary
    } else {
        DisplayTarget::Native(NativeDisplayId::Windows(monitor as isize))
    }
}

fn poll(state: &mut Notification, _: f64, tx: &mut Tx) -> bool {
    let now = Instant::now();
    let deadline = *state.deadline.get_or_insert(now + PREVIEW_DURATION);
    let remaining = deadline.saturating_duration_since(now);
    let Some((seconds, tick)) = countdown(remaining) else {
        state.app.quit();
        return false;
    };
    let (opacity, wake_after) = fade(remaining, tick);
    tx.wake_after(wake_after);
    let changed = state.seconds != seconds || state.opacity != opacity;
    state.seconds = seconds;
    state.opacity = opacity;
    changed
}

fn fade(remaining: Duration, tick: Duration) -> (f32, Duration) {
    let elapsed = PREVIEW_DURATION - remaining;
    if elapsed >= FADE && remaining > FADE {
        return (1.0, tick.min(remaining - FADE));
    }
    let progress = elapsed.min(remaining).div_duration_f32(FADE);
    let opacity = progress * progress * (3.0 - 2.0 * progress);
    (opacity, tick.min(FRAME))
}

fn countdown(remaining: Duration) -> Option<(u64, Duration)> {
    if remaining.is_zero() {
        return None;
    }
    let seconds = remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0);
    Some((seconds, remaining - Duration::from_secs(seconds - 1)))
}

struct Palette {
    base: Color,
    glass: (Color, Color),
    glass_rim: Color,
    rim: Color,
    label: Color,
    countdown: Color,
}

impl Palette {
    fn skip_fill(&self) -> Color {
        // Keep the accent hue without letting desktop brightness change the fill.
        let [_, a, b, _] = self.countdown.to_oklab();
        Color::from_oklab_mapped([0.47, a, b, 1.0])
    }

    fn mocha() -> Self {
        Self {
            base: Color::srgb(0x1e1e2e),
            glass: (
                Color::srgb(0x45475a).alpha(0.38),
                Color::srgb(0x1e1e2e).alpha(0.58),
            ),
            glass_rim: Color::srgb(0xcdd6f4).alpha(0.3),
            rim: Color::srgb(0x45475a),
            label: Color::srgb(0xcdd6f4),
            countdown: Color::srgb(0xcba6f7),
        }
    }

    fn from_accent(accent: Color) -> Self {
        let [_, a, b, _] = accent.to_oklab();
        let chroma = a.hypot(b).max(0.001);
        let tone = |lightness, limit: f32| {
            let scale = (limit / chroma).min(1.0);
            Color::from_oklab_mapped([lightness, a * scale, b * scale, 1.0])
        };
        let base = tone(0.22, 0.045);
        let rim = tone(0.56, 0.10);
        Self {
            base,
            glass: (tone(0.30, 0.075).alpha(0.76), base.alpha(0.84)),
            glass_rim: rim.alpha(0.75),
            rim,
            label: tone(0.97, 0.015),
            countdown: tone(0.89, 0.13),
        }
    }
}

fn view(state: &Notification, cx: &mut Cx<Notification>) -> El {
    let layout = &state.layout;
    let time = format!("{}s", state.seconds);
    let pill = row()
        .motion(rune::Spring::NONE)
        .opacity(state.opacity)
        .w_full()
        .h_full()
        .center()
        .gap(layout.gap)
        .pt(2.0 * layout.offset.max(0.0))
        .pb(2.0 * (-layout.offset).max(0.0))
        .radius(layout.size.1 / 2.0);
    let palette = if state.appearance.system_accent {
        Palette::from_accent(cx.accent())
    } else {
        Palette::mocha()
    };
    let pill = if state.appearance.glass {
        let (top, bottom) = palette.glass;
        pill.gradient(top, bottom).border(1.0, palette.glass_rim)
    } else {
        pill.fill(palette.base).border(1.0, palette.rim)
    };
    pill.child(text(LABEL).font(layout.font).color(palette.label))
        .child(text(time).font(layout.font).color(palette.countdown))
}

#[cfg(test)]
mod placement_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_label_stays_readable_over_progress() {
        let accents = [
            0x000000, 0xffffff, 0xff0000, 0x00ff00, 0x0000ff, 0xffff00, 0x00ffff, 0xff00ff,
        ];
        for palette in std::iter::once(Palette::mocha())
            .chain(accents.map(|rgb| Palette::from_accent(Color::srgb(rgb))))
        {
            assert!(palette.label.contrast(palette.skip_fill()) >= 4.5);
        }
    }

    #[test]
    fn accent_text_contrasts_with_solid_and_glass_surfaces() {
        for rgb in [
            0x000000, 0xffffff, 0x808080, 0x414369, 0xff0000, 0x00ff00, 0x0000ff, 0xffff00,
        ] {
            let palette = Palette::from_accent(Color::srgb(rgb));
            let (top, bottom) = palette.glass;
            for surface in [palette.base, top, bottom] {
                // Windows blends the layered window's premultiplied sRGB pixels.
                let [r, g, b, alpha] = surface.premul_srgb(1.0);
                for desktop in [0.0, 1.0] {
                    let channel = |v: f32| ((v + desktop * (1.0 - alpha)) * 255.0).round() as u8;
                    let background = Color::srgb_u8(channel(r), channel(g), channel(b));
                    for text in [palette.label, palette.countdown] {
                        assert!(text.contrast(background) >= 4.5, "accent {rgb:06x}");
                    }
                }
            }
        }
    }

    #[test]
    fn accent_tints_the_background_and_countdown() {
        let red = Palette::from_accent(Color::srgb(0xff0000));
        let blue = Palette::from_accent(Color::srgb(0x0000ff));
        assert!(red.base.r > red.base.b && red.countdown.r > red.countdown.b);
        assert!(blue.base.b > blue.base.r && blue.countdown.b > blue.countdown.r);
    }

    #[test]
    fn fades_only_at_the_edges_of_the_minute() {
        let second = Duration::from_secs(1);
        assert_eq!(fade(PREVIEW_DURATION, second), (0.0, FRAME));
        assert_eq!(fade(PREVIEW_DURATION - FADE / 2, second), (0.5, FRAME));
        assert_eq!(fade(second * 30, second), (1.0, second));
        assert_eq!(fade(second, second), (1.0, second - FADE));
        assert_eq!(fade(FADE, FADE), (1.0, FRAME));
        assert_eq!(fade(FADE / 2, FADE / 2), (0.5, FRAME));
        let last = Duration::from_millis(3);
        assert_eq!(fade(last, last).1, last);
    }

    #[test]
    fn countdown_wakes_at_visible_boundaries() {
        assert_eq!(
            countdown(Duration::from_secs(60)),
            Some((60, Duration::from_secs(1)))
        );
        assert_eq!(
            countdown(Duration::from_millis(57_250)),
            Some((58, Duration::from_millis(250)))
        );
        assert_eq!(
            countdown(Duration::from_millis(350)),
            Some((1, Duration::from_millis(350)))
        );
        assert_eq!(countdown(Duration::ZERO), None);
    }
}
