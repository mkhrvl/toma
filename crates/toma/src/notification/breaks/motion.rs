use super::*;
use rune::{Spring, col};
use std::f32::consts::{PI, TAU};

fn spring(t: f32, d: f32, w: f32) -> f32 {
    if t >= 1. {
        return 1.;
    }
    let b = (1. - d * d).sqrt();
    let v = t.max(0.) * w;
    1. - (-d * v).exp() * ((b * v).cos() + d / b * (b * v).sin())
}

#[derive(Debug, PartialEq)]
struct Motion {
    expand: f32,
    scale: f32,
    opacity: f32,
    caption: f32,
    content: f32,
    zoom: f32,
    angle: f32,
    lift: f32,
}

// Keep the small vertical movement in sync with each tilt of the pill.
fn wiggle(t: f32) -> (f32, f32) {
    const POSES: [(f32, f32); 6] = [
        (0., 0.),
        (-1.4, 0.3),
        (1.1, 0.7),
        (-0.55, 0.2),
        (0.2, 0.),
        (0., 0.),
    ];
    let step = t.clamp(0., 1.) * 5.;
    let i = (step as usize).min(4);
    let k = (1. - (PI * (step - i as f32)).cos()) / 2.;
    let (a, y) = POSES[i];
    let (b, z) = POSES[i + 1];
    ((a + k * (b - a)).to_radians(), y + k * (z - y))
}

fn struggle(progress: f32) -> (f32, f32, f32) {
    let turns = 2. * progress + 2.5 * progress * progress;
    let angle = (TAU * turns).sin() * progress * 1.35f32.to_radians();
    (angle, 1.5 * progress, 1. - 0.035 * progress)
}

fn sample(phase: Phase) -> Motion {
    let mut m = Motion {
        expand: 0.,
        scale: 1.,
        opacity: 1.,
        caption: 1.,
        content: 0.,
        zoom: 1.,
        angle: 0.,
        lift: 0.,
    };
    let (elapsed, exit) = match phase {
        Phase::Warning(t) => {
            let r = spring(t.div_duration_f32(ENTRANCE), 0.61, 11.);
            m.scale = 0.42 + 0.58 * r;
            m.opacity = (r * 1.55).min(1.);
            let x = Duration::from_nanos(t.subsec_nanos().into()).div_duration_f32(WIGGLE);
            if t.as_secs() >= 2 && x < 1. {
                (m.angle, m.lift) = wiggle(x);
            }
            return m;
        }
        Phase::Rest { expansion, .. } => (expansion, false),
        Phase::Return(t) => (t, true),
        Phase::Done => unreachable!(),
    };
    // The return runs from full screen to pill. Read that same path
    // backwards for expansion, stopping at full screen for the break.
    let position = if exit {
        elapsed
    } else {
        SPRING.saturating_sub(elapsed)
    };
    let t = position.div_duration_f32(SPRING);
    let raw = spring(t, 0.68, 9.);
    const LANDED: f32 = 0.37;
    let q = if t >= LANDED { 1. } else { raw.clamp(0., 1.) };
    m.expand = 1. - q;
    m.scale = 1. - 0.8 * (raw - 1.).max(0.);
    m.caption = ((t - LANDED) * 4.).clamp(0., 1.);
    m.content = (1. - t * 6.).max(0.);
    m.zoom = 1. - 0.065 * q;
    if exit {
        let fade = elapsed
            .saturating_sub(SPRING + LINGER)
            .div_duration_f32(EXIT)
            .min(1.);
        m.scale *= 1. - 0.55 * fade * fade;
        m.opacity = 1. - fade * fade;
    }
    m
}

fn glide(old: String, new: String, t: f32, font: TextStyle, color: Color) -> El {
    let (value, y, alpha) = if t < 0.48 && old != new {
        let p = t / 0.48;
        (old, -8. * p, 1. - p)
    } else if old != new {
        let p = ((t - 0.48) / 0.52).clamp(0., 1.);
        (new, 8. * (1. - p).powi(2), 1. - (1. - p).powi(2))
    } else {
        (new, 0., 1.)
    };
    text(value)
        .font(font)
        .color(color)
        .motion(Spring::NONE)
        .opacity(alpha)
        .transform_matrix([1., 0., 0., 1., 0., y])
}

// A one-second decrement changes a contiguous suffix, including every
// borrowed place. At 10 -> 9 the entire suffix recenters while invisible.
fn changing_digits<'a>(old: &'a str, new: &'a str) -> (&'a str, &'a str, &'a str) {
    let fixed = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    (&new[..fixed], &old[fixed..], &new[fixed..])
}

fn timer(n: u64, progress: f32, font: TextStyle, color: Color) -> El {
    let previous = (n + 1).to_string();
    let current = n.to_string();
    let (fixed, old, new) = changing_digits(&previous, &current);
    let mut digits = row().motion(Spring::NONE).gap(0.);
    if !fixed.is_empty() {
        digits = digits.child(text(fixed.to_owned()).font(font).color(color));
    }
    digits.child(glide(old.into(), new.into(), progress, font, color))
}

fn break_tick(left: Duration, elapsed: Duration) -> (u64, Duration) {
    let (n, tick) = countdown(left).unwrap();
    // The initial number has no previous tick to glide from.
    (
        n,
        if elapsed < SECOND {
            SECOND
        } else {
            SECOND - tick
        },
    )
}

fn warning_time(phase: Phase) -> Option<Duration> {
    match phase {
        Phase::Warning(t) => Some(t),
        // Freeze the final warning tick while it fades into the break.
        Phase::Rest { .. } => Some(WARNING - Duration::from_nanos(1)),
        _ => None,
    }
}

pub(super) fn dimmer(s: &Dimmer, cx: &mut Cx<Dimmer>) -> El {
    let base = if s.system_accent {
        Palette::from_accent(cx.accent()).base
    } else {
        Palette::mocha().base
    };
    let root = el()
        .w_full()
        .h_full()
        .motion(Spring::NONE)
        .fill(base.alpha(0.91 * sample(s.phase).expand));
    if matches!(s.phase, Phase::Rest { .. }) {
        root.hit()
            .on_press(|_: &mut Dimmer| {})
            .pressing_tracks_bounds()
            .on_pressing_change(Dimmer::pointer)
    } else {
        root
    }
}

pub(super) fn view(s: &Preview, cx: &mut Cx<Preview>) -> El {
    let (w, h) = cx.window_size();
    let m = sample(s.phase);
    let p = if s.appearance.system_accent {
        Palette::from_accent(cx.accent())
    } else {
        Palette::mocha()
    };
    let mut root = el().w_full().h_full().motion(Spring::NONE);
    if matches!(s.phase, Phase::Rest { .. }) {
        // Rune tracks press ownership only on actionable elements.
        root = root
            .hit()
            .on_press(|_: &mut Preview| {})
            .pressing_tracks_bounds()
            .on_pressing_change(Preview::pointer);
    }
    let (pw, ph) = s.layout.size;
    let a = m.expand;
    let (dx, top) = s.anchor;
    let width = pw + (w - pw) * a;
    let height = ph + (h - ph) * a;
    let mut bg = el()
        .motion(Spring::NONE)
        .absolute((w - width) / 2. + dx * (1. - a), top * (1. - a) - m.lift)
        .size(width, height)
        .radius(ph / 2. * (1. - a) + 24. * (PI * a).sin().max(0.))
        // Composite the pill at its native text size throughout the spring.
        .transform_matrix([m.scale, 0., 0., m.scale, 0., 0.])
        .rotate(m.angle);
    bg = if s.appearance.glass {
        let (light, dark) = p.glass;
        bg.gradient(light.alpha(0.65 + a * 0.21), dark.alpha(0.78 + a * 0.16))
            .border(1. - a, p.glass_rim)
    } else {
        bg.fill(p.base).border(1. - a, p.rim)
    };
    if m.caption > 0. {
        let font = s.layout.font;
        let mut caption = row()
            .motion(Spring::NONE)
            .size(pw, ph)
            .center()
            .gap(s.layout.gap)
            .pt(2. * s.layout.offset.max(0.))
            .pb(2. * (-s.layout.offset).max(0.));
        caption = if let Some(t) = warning_time(s.phase) {
            let (n, tick) = countdown(WARNING - t).unwrap();
            let progress = if n == 5 {
                1.
            } else {
                (SECOND - tick).div_duration_f32(WARNING_GLIDE)
            };
            caption
                .child(text(LABEL).font(font).color(p.label))
                .child(timer(n, progress, font, p.countdown))
        } else {
            caption.child(text("Back to focus").font(font).color(p.label))
        };
        bg = bg.center().child(caption.dim(m.caption));
    }
    root = root.child(bg.dim(m.opacity));
    if m.content <= 0. {
        return root;
    }
    let (n, age) = match s.phase {
        Phase::Rest { left, elapsed, .. } => break_tick(left, elapsed),
        _ => (s.last_seconds, SECOND),
    };
    let label = match s.kind {
        Break::Short => "Short break",
        Break::Long => "Long break",
    };
    let title = if n <= 5 { "Back to focus" } else { label };
    let font = |size| {
        TextStyle::new(size, 400.)
            .family(Family::Named("Segoe UI"))
            .features("'tnum' 1")
    };
    let size = (h * 0.14).clamp(48., 112.);
    let content = col()
        .absolute(0., 0.)
        .size(w, h)
        .motion(Spring::NONE)
        .center()
        .opacity(m.content)
        .scale(m.zoom)
        .child(glide(
            if n == 5 { label } else { title }.into(),
            title.into(),
            age.div_duration_f32(TITLE_GLIDE),
            font(20.),
            p.label,
        ))
        .child(timer(
            n,
            age.div_duration_f32(TIMER_GLIDE),
            font(size),
            p.countdown,
        ));
    const WIDTH: f32 = 160.;
    const HEIGHT: f32 = 40.;
    let k = s.hold.progress;
    let (angle, lift, scale) = struggle(k);
    let skip = el()
        .key("skip")
        .absolute((w - WIDTH) / 2., h * 0.88 - HEIGHT / 2. - lift)
        .size(WIDTH, HEIGHT)
        .motion(Spring::NONE)
        .center()
        .radius(HEIGHT / 2.)
        .clip_rounded(HEIGHT / 2.)
        .border(1., p.glass_rim)
        .opacity(m.content)
        .scale(scale)
        .rotate(angle)
        .fill(p.base.alpha(0.48))
        .child(
            el().absolute(0., 0.)
                .motion(Spring::NONE)
                .size(WIDTH * k, HEIGHT)
                .fill(p.skip_fill()),
        )
        .child(
            row()
                .center()
                .gap(6.)
                .child(text("Hold").font(font(14.)).color(p.label))
                .child(
                    el().size(34., 22.)
                        .center()
                        .radius(5.)
                        .fill(p.base.alpha(0.42))
                        .border(1., p.glass_rim)
                        .child(text("Esc").font(font(13.)).color(p.label)),
                )
                .child(text("to skip").font(font(14.)).color(p.label)),
        );
    root.child(content).child(skip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changed_places_glide() {
        assert_eq!(changing_digits("20", "19"), ("", "20", "19"));
        assert_eq!(changing_digits("19", "18"), ("1", "9", "8"));
        assert_eq!(changing_digits("10", "9"), ("", "10", "9"));
        assert_eq!(changing_digits("120", "119"), ("1", "20", "19"));
    }

    #[test]
    fn delayed_expansion_does_not_restart_the_first_glide() {
        let delay = Duration::from_millis(80);
        for ms in 900..=1250 {
            let age = Duration::from_millis(ms);
            let Phase::Rest {
                left,
                elapsed,
                expansion,
            } = phase(WARNING + age, WARNING + SECOND * 12, age - delay)
            else {
                panic!("expected a break")
            };
            assert_eq!(expansion, age - delay);
            let expected = if age < SECOND {
                (12, SECOND)
            } else {
                (11, age - SECOND)
            };
            assert_eq!(break_tick(left, elapsed), expected);
        }
    }

    #[test]
    fn warning_stays_on_one_until_the_caption_fades() {
        for ms in 0..=560 {
            let phase = Phase::Rest {
                elapsed: Duration::from_millis(ms),
                expansion: Duration::from_millis(ms),
                left: SECOND,
            };
            if sample(phase).caption > 0. {
                let t = warning_time(phase).expect("warning replaced during expansion");
                assert_eq!(countdown(WARNING - t).unwrap().0, 1);
            }
        }
    }

    #[test]
    fn spring_joins_pill_and_break_without_overshooting_display_bounds() {
        for ms in 0..=560 {
            let elapsed = Duration::from_millis(ms);
            let enter = sample(Phase::Rest {
                elapsed,
                expansion: elapsed,
                left: SECOND,
            });
            let exit = sample(Phase::Return(SPRING - elapsed));
            assert_eq!(enter, exit, "at {ms} ms");
            assert!((0.0..=1.0).contains(&enter.expand));
            if ms == 0 {
                assert_eq!((enter.expand, enter.caption), (0., 1.));
            } else if ms == 560 {
                assert_eq!(enter.expand, 1.);
            }
            // The returning label must never chase the shrinking backdrop.
            assert!(exit.caption == 0. || exit.expand == 0.);
        }
        assert_eq!(
            sample(Phase::Rest {
                elapsed: SECOND,
                expansion: SECOND,
                left: SECOND
            }),
            sample(Phase::Return(Duration::ZERO))
        );
        let pill = sample(Phase::Return(SPRING));
        assert_eq!((pill.expand, pill.caption, pill.scale), (0., 1., 1.));
        assert_eq!(sample(Phase::Return(SPRING + LINGER)).opacity, 1.);
        assert_eq!(sample(Phase::Return(SPRING + LINGER + EXIT)).opacity, 0.);
    }

    #[test]
    fn gestures_tilt_both_ways_and_reset() {
        assert!(wiggle(0.2).0 < 0. && wiggle(0.4).0 > 0.);
        assert_eq!(wiggle(1.), (0., 0.));
        assert_eq!(struggle(0.), (0., 0., 1.));
        assert!(struggle(0.5).0 < 0. && struggle(0.6).0 > 0.);
        assert!(struggle(0.8).2 < struggle(0.2).2);
    }

    #[test]
    fn wiggle_only_on_final_three_ticks() {
        for n in 0..5 {
            let motion = sample(Phase::Warning(Duration::from_millis(1000 * n + 50)));
            assert_eq!(motion.angle != 0., n >= 2);
        }
    }
}
