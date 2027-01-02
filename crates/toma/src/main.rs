use std::num::NonZeroU32;
use std::process::ExitCode;
use toma_core::Schedule;

#[cfg(windows)]
mod notification;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let Some(command) = args.next() else {
        sample_schedule();
        return ExitCode::SUCCESS;
    };
    let kind = match command.to_str() {
        Some("--preview-notification") => None,
        Some("--preview-break") => Some(toma_core::Break::Short),
        Some("--preview-long-break") => Some(toma_core::Break::Long),
        _ => return usage(),
    };
    let Some(appearance) = Appearance::parse(args, |key| std::env::var_os(key)) else {
        return usage();
    };
    preview_notification(appearance, kind)
}

fn usage() -> ExitCode {
    eprintln!(
        "Usage: toma [--preview-notification | --preview-break | --preview-long-break] [--glass | --no-glass] [--system-accent | --no-system-accent] [--font-size 8..32]"
    );
    ExitCode::FAILURE
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Appearance {
    glass: bool,
    system_accent: bool,
    font_size: u8,
}

impl Appearance {
    fn parse(
        mut args: impl Iterator<Item = std::ffi::OsString>,
        env: impl Fn(&str) -> Option<std::ffi::OsString>,
    ) -> Option<Self> {
        let mut glass = None;
        let mut accent = None;
        let mut size = None;
        while let Some(arg) = args.next() {
            match arg.to_str()? {
                flag @ ("--glass" | "--no-glass") if glass.is_none() => {
                    glass = Some(flag == "--glass")
                }
                flag @ ("--system-accent" | "--no-system-accent") if accent.is_none() => {
                    accent = Some(flag == "--system-accent")
                }
                "--font-size" if size.is_none() => size = Some(args.next()?),
                _ => return None,
            }
        }
        let toggle = |flag: Option<bool>, key, default| match (flag, env(key)) {
            (Some(value), _) => Some(value),
            (None, Some(value)) => value.to_str()?.parse().ok(),
            (None, None) => Some(default),
        };
        let font_size = match size.or_else(|| env("TOMA_FONT_SIZE")) {
            Some(value) => value.to_str()?.parse().ok()?,
            None => 12,
        };
        if !(8..=32).contains(&font_size) {
            return None;
        }
        Some(Self {
            glass: toggle(glass, "TOMA_GLASS", true)?,
            system_accent: toggle(accent, "TOMA_SYSTEM_ACCENT", false)?,
            font_size,
        })
    }
}

#[cfg(windows)]
fn preview_notification(appearance: Appearance, kind: Option<toma_core::Break>) -> ExitCode {
    match notification::run(appearance, kind) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Toma notification preview: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn preview_notification(_appearance: Appearance, _kind: Option<toma_core::Break>) -> ExitCode {
    eprintln!("The Toma notification preview requires Windows.");
    ExitCode::FAILURE
}

#[test]
fn appearance_flags_override_configuration_independently() {
    let parse = |args: &str| {
        Appearance::parse(args.split_whitespace().map(Into::into), |key| match key {
            "TOMA_GLASS" => Some("false".into()),
            "TOMA_SYSTEM_ACCENT" => Some("true".into()),
            _ => None,
        })
    };
    assert_eq!(
        parse(""),
        Some(Appearance {
            glass: false,
            system_accent: true,
            font_size: 12
        })
    );
    assert_eq!(
        parse("--glass --font-size 14 --no-system-accent"),
        Some(Appearance {
            glass: true,
            system_accent: false,
            font_size: 14
        })
    );
    for invalid in [
        "--unknown",
        "--glass --no-glass",
        "--font-size",
        "--font-size 0",
        "--font-size 35",
    ] {
        assert!(parse(invalid).is_none());
    }
}

fn sample_schedule() {
    let rounds = NonZeroU32::new(4).unwrap();
    let mut schedule = Schedule::new(rounds);
    println!("Toma | Sample break schedule");
    for round in 1..=rounds.get() {
        println!("After focus {round}: {:?} break", schedule.complete_focus());
    }
}
