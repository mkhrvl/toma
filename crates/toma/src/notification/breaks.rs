//! One preview clock drives the active overlay and the passive dimmers.
mod desktop;
mod motion;
use super::*;
use rune::{Key, OverlayHandle};
use std::cell::OnceCell;
use toma_core::Break;

const WARNING: Duration = Duration::from_secs(5);
const ENTRANCE: Duration = Duration::from_millis(335);
const WARNING_GLIDE: Duration = Duration::from_millis(185);
const WIGGLE: Duration = Duration::from_millis(390);
const TITLE_GLIDE: Duration = Duration::from_millis(360);
const TIMER_GLIDE: Duration = Duration::from_millis(210);
const SPRING: Duration = Duration::from_millis(560);
const LINGER: Duration = Duration::from_millis(700);
const EXIT: Duration = Duration::from_millis(200);
const HOLD: Duration = Duration::from_secs(1);
const SECOND: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Warning(Duration),
    Rest {
        elapsed: Duration,
        expansion: Duration,
        left: Duration,
    },
    Return(Duration),
    Done,
}

fn phase(elapsed: Duration, end: Duration, expansion: Duration) -> Phase {
    if elapsed < WARNING {
        Phase::Warning(elapsed)
    } else if elapsed < end {
        Phase::Rest {
            elapsed: elapsed - WARNING,
            expansion,
            left: end - elapsed,
        }
    } else if elapsed < end + SPRING + LINGER + EXIT {
        Phase::Return(elapsed - end)
    } else {
        Phase::Done
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Escape,
    Pointer,
}

#[derive(Default)]
struct SkipHold {
    pressed: Option<(Source, Instant)>,
    progress: f32,
}

impl SkipHold {
    fn press(&mut self, source: Source, down: bool, now: Instant) {
        if down {
            self.pressed.get_or_insert((source, now));
        } else if self.pressed.is_some_and(|(key, _)| key == source) {
            self.cancel();
        }
    }

    fn cancel(&mut self) {
        self.pressed = None;
        self.progress = 0.;
    }

    fn advance(&mut self, now: Instant) -> bool {
        let Some((_, start)) = self.pressed else {
            return false;
        };
        let held = now - start;
        self.progress = held.div_duration_f32(HOLD).min(1.);
        held >= HOLD
    }
}

// Rune returns the handle only after it takes ownership of the overlay state.
#[derive(Clone, Default)]
struct Active(Rc<OnceCell<OverlayHandle<Preview>>>);

impl Active {
    fn handle(&self) -> &OverlayHandle<Preview> {
        self.0
            .get()
            .expect("active overlay registered before the event loop")
    }
}

struct Dimmer {
    active: Active,
    system_accent: bool,
    phase: Phase,
}

impl Dimmer {
    fn pointer(&mut self, down: bool, _: &mut Tx) {
        self.active
            .handle()
            .update(move |s, tx| s.pointer(down, tx));
    }
}

struct Preview {
    app: AppHandle<()>,
    active: Active,
    dimmers: Vec<OverlayHandle<Dimmer>>,
    failed: Rc<Cell<bool>>,
    appearance: crate::Appearance,
    layout: Layout,
    kind: Break,
    monitor: NativeDisplayId,
    workspace: desktop::Workspace,
    start: OnceCell<Instant>,
    expansion: Option<Instant>,
    end: Duration,
    phase: Phase,
    hold: SkipHold,
    last_seconds: u64,
    // Offset of the work area's top center from the full display's top center.
    anchor: (f32, f32),
}

pub(super) fn run(appearance: crate::Appearance, kind: Break) -> Result<(), String> {
    let mut others = desktop::monitors().into_iter();
    let Some(id) = others.next() else {
        return Err("No display available".into());
    };
    let failed = Rc::new(Cell::new(false));
    let status = failed.clone();
    rune::try_run_windows_with_args(RunOptions::default(), [], move |_| {
        let mut app = App::new(AppSpec::new("Toma", (1., 1.), || (), |_, _| el())).windowless();
        let active = Active::default();
        let mut dimmers = Vec::with_capacity(others.len());
        for other in others {
            let spec = OverlaySpec::new("Toma dimmer", (1., 1.), motion::dimmer)
                .options(OverlayOptions {
                    display: DisplayTarget::Native(NativeDisplayId::Windows(other)),
                    placement: Some(OverlayPlacement::FullScreen),
                    keys: KeyPolicy::None,
                    input: OverlayInput::All,
                    // Create hidden surfaces before the five-second warning starts.
                    prewarm: true,
                    ..Default::default()
                })
                .renderer(RendererKind::Gpu)
                .on_availability(|s, a, _| {
                    if a == Availability::Unavailable {
                        s.active.handle().update(|s, _| s.fail());
                    }
                });
            dimmers.push(app.overlay(
                spec,
                Dimmer {
                    active: active.clone(),
                    system_accent: appearance.system_accent,
                    phase: Phase::Warning(Duration::ZERO),
                },
            ));
        }
        let monitor = NativeDisplayId::Windows(id);
        let layout = layout(appearance.font_size.into());
        let spec = OverlaySpec::new("Toma break", layout.size, motion::view)
            .options(OverlayOptions {
                display: DisplayTarget::Native(monitor),
                placement: Some(OverlayPlacement::FullScreen),
                keys: KeyPolicy::OnDemand,
                input: OverlayInput::None,
                ..Default::default()
            })
            .renderer(RendererKind::Gpu)
            .font_smoothing(rune::FontSmoothing::DirectWrite)
            .on_displays(|s, event, _, _| match event {
                rune::DisplayEvent::Changed(_) => s.locate_pill(),
                rune::DisplayEvent::Removed(_) | rune::DisplayEvent::Added(_) => {
                    s.workspace.restore();
                    s.app.quit();
                }
            })
            .on_availability(|s, a, _| {
                if a == Availability::Unavailable {
                    s.fail();
                }
            })
            // GPU setup can consume the whole entrance before the first draw.
            .on_frame_drawn(|rt| {
                rt.state.start.get_or_init(Instant::now);
            })
            .poll(poll)
            .on_focus(|s, focused, tx| {
                if !focused && matches!(s.phase, Phase::Rest { .. }) {
                    s.hold.cancel();
                    tx.wake_after(Duration::ZERO);
                }
            })
            .on_key(|s, event, tx| {
                if event.key == Key::Escape {
                    s.press(Source::Escape, true, tx);
                }
                true
            });
        let handle = app.overlay(
            spec,
            Preview {
                app: app.handle(),
                active: active.clone(),
                dimmers,
                failed: status.clone(),
                appearance,
                layout,
                kind,
                monitor,
                workspace: Default::default(),
                start: OnceCell::new(),
                expansion: None,
                end: WARNING
                    + Duration::from_secs(match kind {
                        Break::Short => 12,
                        Break::Long => 30,
                    }),
                phase: Phase::Warning(Duration::ZERO),
                hold: SkipHold::default(),
                last_seconds: 1,
                anchor: (0., 16.),
            },
        );
        active.0.get_or_init(|| handle).show();
        [WindowSpec::from_app("toma", app)]
    })?;
    if failed.get() {
        return Err("Rune could not show the break overlay".into());
    }
    Ok(())
}

impl Preview {
    fn fail(&mut self) {
        self.failed.set(true);
        self.workspace.restore();
        self.app.quit();
    }

    fn pointer(&mut self, down: bool, tx: &mut Tx) {
        self.press(Source::Pointer, down, tx);
    }

    fn press(&mut self, source: Source, down: bool, tx: &mut Tx) {
        if !matches!(self.phase, Phase::Rest { .. }) {
            return;
        }
        self.hold.press(source, down, Instant::now());
        tx.wake_after(Duration::ZERO);
    }

    fn locate_pill(&mut self) {
        if let Some(d) = rune::displays()
            .into_iter()
            .find(|d| d.native_id() == Some(self.monitor))
        {
            let ((x, y), (w, _)) = d.work_area();
            let scale = d.scale as f32;
            self.anchor = (
                ((x - d.position.0) as f32 + (w as f32 - d.size.0 as f32) / 2.) / scale,
                16. + (y - d.position.1) as f32 / scale,
            );
        }
    }

    fn open(&mut self) {
        self.workspace.save();
        let active = self.active.handle();
        desktop::intercept_clicks(active, true);
        for other in &self.dimmers {
            other.show();
        }
        active.request_keys();
    }

    fn close(&mut self) {
        // Windows releases keyboard focus by restoring the foreground window.
        self.workspace.restore();
        desktop::intercept_clicks(self.active.handle(), false);
        for handle in &self.dimmers {
            desktop::intercept_clicks(handle, false);
        }
        // Keep the completed fill visible while the hint fades.
        self.hold.pressed = None;
    }
}

fn poll(s: &mut Preview, _: f64, tx: &mut Tx) -> bool {
    // Motion already samples the clock. Do not animate between samples again.
    tx.instant();
    let now = Instant::now();
    if s.start.get().is_none() {
        s.locate_pill();
    }
    let elapsed = now - s.start.get().copied().unwrap_or(now);
    if matches!(s.hold.pressed, Some((Source::Escape, _))) && !desktop::escape_down() {
        s.hold.cancel();
    }
    if s.hold.advance(now) {
        s.end = s.end.min(elapsed);
    }
    let expansion = s.expansion.map_or(Duration::ZERO, |start| now - start);
    let next = phase(elapsed, s.end, expansion);
    if let Phase::Rest { left, .. } = next {
        s.last_seconds = countdown(left).unwrap().0;
    }
    if matches!(s.phase, Phase::Warning(_)) && matches!(next, Phase::Rest { .. }) {
        s.open();
        s.expansion = Some(Instant::now());
    }
    if matches!(s.phase, Phase::Rest { .. }) && !matches!(next, Phase::Rest { .. }) {
        s.close();
    }
    if next == Phase::Done {
        s.app.quit();
        return false;
    }
    // Secondary displays only change while fading in or out.
    if dimming_changed(s.phase, next) {
        for other in &s.dimmers {
            other.update(move |state, _| state.phase = next);
        }
    }
    s.phase = next;
    tx.wake_after(wake(next, s.hold.pressed.is_some()));
    true
}

fn dimming_changed(before: Phase, after: Phase) -> bool {
    let settled = |phase| match phase {
        Phase::Rest { expansion, .. } if expansion >= SPRING => Some(true),
        Phase::Warning(_) => Some(false),
        Phase::Return(t) if t >= SPRING => Some(false),
        _ => None,
    };
    settled(after).is_none() || settled(before) != settled(after)
}

fn wake(phase: Phase, holding: bool) -> Duration {
    // Rune paces zero-duration poll wakes to the display's next refresh.
    // A fixed delay can miss that refresh, especially on fast displays.
    match phase {
        Phase::Warning(t) => {
            let tick = SECOND - Duration::from_nanos(t.subsec_nanos().into());
            let animation = match t.as_secs() {
                0 => ENTRANCE,
                1 => WARNING_GLIDE,
                _ => WIGGLE.max(WARNING_GLIDE),
            };
            if SECOND - tick < animation {
                Duration::ZERO
            } else {
                tick
            }
        }
        Phase::Rest {
            expansion, left, ..
        } if !holding && expansion >= SPRING => {
            let (seconds, tick) = countdown(left).unwrap();
            let glide = if seconds == 5 {
                TITLE_GLIDE.max(TIMER_GLIDE)
            } else {
                TIMER_GLIDE
            };
            if SECOND - tick < glide {
                Duration::ZERO
            } else {
                tick
            }
        }
        Phase::Return(t) if (SPRING..SPRING + LINGER).contains(&t) => SPRING + LINGER - t,
        _ => Duration::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_five_seconds_belong_to_the_break() {
        for duration in [12, 30] {
            let end = WARNING + Duration::from_secs(duration);
            assert!(matches!(
                phase(WARNING - FRAME, end, Duration::ZERO),
                Phase::Warning(_)
            ));
            for n in 1..=duration {
                let Phase::Rest { left, .. } =
                    phase(end - Duration::from_secs(n) + FRAME, end, SPRING)
                else {
                    panic!("expected a break")
                };
                assert_eq!(countdown(left).unwrap().0, n);
            }
            assert_eq!(
                phase(end, end, Duration::ZERO),
                Phase::Return(Duration::ZERO)
            );
            assert_eq!(
                phase(end + SPRING + LINGER + EXIT, end, Duration::ZERO),
                Phase::Done
            );
            assert_eq!(
                phase(end + Duration::from_secs(3600), end, Duration::ZERO),
                Phase::Done
            );
        }
    }

    #[test]
    fn hold_requires_one_uninterrupted_second() {
        let mut hold = SkipHold::default();
        let now = Instant::now();
        hold.press(Source::Pointer, true, now);
        assert!(!hold.advance(now + HOLD / 2));
        assert_eq!(hold.progress, 0.5);
        hold.press(Source::Pointer, false, now + HOLD / 2);
        assert!(!hold.advance(now + HOLD));
        assert_eq!(hold.progress, 0.);

        hold.press(Source::Escape, true, now + HOLD);
        hold.cancel(); // Focus lost.
        assert!(!hold.advance(now + HOLD * 2));
        hold.press(Source::Escape, true, now + HOLD * 2);
        hold.press(Source::Escape, true, now + HOLD * 2 + FRAME);
        hold.press(Source::Pointer, false, now + HOLD * 2 + FRAME);
        assert!(!hold.advance(now + HOLD * 3 - FRAME));
        assert!(hold.advance(now + HOLD * 3));
        assert_eq!(hold.progress, 1.);
    }

    #[test]
    fn poll_until_each_animation_settles() {
        let ms = Duration::from_millis(1);
        for (start, duration) in [
            (Duration::ZERO, ENTRANCE),
            (SECOND, WARNING_GLIDE),
            (SECOND * 2, WIGGLE),
        ] {
            assert_eq!(
                wake(Phase::Warning(start + duration - ms), false),
                Duration::ZERO
            );
            assert_eq!(
                wake(Phase::Warning(start + duration), false),
                SECOND - duration
            );
        }
        for (seconds, duration) in [(5, TITLE_GLIDE), (6, TIMER_GLIDE)] {
            let rest = |age| Phase::Rest {
                elapsed: SECOND * (12 - seconds) + age,
                expansion: SPRING,
                left: SECOND * seconds - age,
            };
            assert_eq!(wake(rest(duration - ms), false), Duration::ZERO);
            assert_eq!(wake(rest(duration), false), SECOND - duration);
        }
    }

    #[test]
    fn settled_overlays_sleep_until_the_next_change() {
        let rest = Phase::Rest {
            elapsed: Duration::from_millis(2500),
            expansion: SPRING,
            left: Duration::from_millis(9500),
        };
        assert_eq!(wake(rest, false), Duration::from_millis(500));
        assert_eq!(wake(rest, true), Duration::ZERO);
        assert_eq!(wake(Phase::Warning(SECOND * 2), false), Duration::ZERO);
        assert_eq!(wake(Phase::Return(SPRING / 2), false), Duration::ZERO);
        assert!(!dimming_changed(rest, rest));
        assert!(dimming_changed(rest, Phase::Return(Duration::ZERO)));
        assert_eq!(wake(Phase::Return(SPRING), false), LINGER);
    }
}
