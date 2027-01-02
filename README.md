# Toma

Windows focus timer written in Rust. The prototype includes native notification and break previews and a console demo of the break schedule.

## Preview a full-screen break

On Windows, run either command from the repository root.

```powershell
cargo run --locked -- --preview-break
cargo run --locked -- --preview-long-break
```

The top-center pill counts down five seconds on the foreground display. It expands into a 12-second short break or a 30-second long break. Other displays dim. The last five seconds show **Back to focus**, then the overlay shrinks into the pill and disappears. These accelerated previews exit after one cycle.

Hold **Esc** or hold the left mouse button anywhere on any break overlay for one second to end the break early. Windows can deny keyboard focus, in which case click the overlay first. The overlay intercepts ordinary clicks during breaks. Windows system shortcuts remain available. Connecting or disconnecting a monitor ends the preview.

Both commands accept the appearance options below.

## Preview the break notification

On Windows, run this from the repository root.

```powershell
cargo run --locked -- --preview-notification
```

The preview shows the last minute of focus in a pill at the top center of the active display's work area. Keep typing in the foreground app while it counts down. The pill ignores clicks and closes automatically at the end of the minute. Run the command again to repeat it.

The notification defaults to Catppuccin Mocha with a mauve countdown. Enable the Windows accent option to derive the background, rim, label and countdown from your system color. This palette uses a darker, less transparent glass surface to keep the text readable over bright windows. The pill fits the measured text at the selected size.

Command-line options override environment settings for one run.

| Setting | Default | Options |
| --- | --- | --- |
| `TOMA_GLASS` | `true` | `--glass` or `--no-glass` |
| `TOMA_SYSTEM_ACCENT` | `false` | `--system-accent` or `--no-system-accent` |
| `TOMA_FONT_SIZE` | `12` | `--font-size` followed by a whole number from 8 to 32 |

```powershell
cargo run --locked -- --preview-notification --system-accent
cargo run --locked -- --preview-notification --font-size 14 --no-glass
```

## Local development

Use native Windows PowerShell and rustup. For MSVC, install the Visual Studio C++ build tools and Windows SDK. For GNU Rust, put a complete MinGW toolchain on PATH, including a compatible linker and `dlltool.exe`. Rune needs it to generate Windows import libraries.

The first build downloads the pinned Rune revision from GitHub. From the repository root run

```powershell
.\scripts\check.ps1
# If cargo is missing from this shell's PATH
$env:Path = "$HOME\.cargo\bin;$env:Path"
cargo run --locked
cargo test --locked -p toma-core
```

The check script verifies the core dependency policy, formatting, Clippy warnings, workspace tests and executable build. The local pre-commit hook runs it on the working tree, including unstaged edits. To enable it in another Windows checkout run `git config --local core.hooksPath .githooks`.

GitHub Actions runs the workspace checks on Windows for pushes to main and pull requests.

Use Conventional Commits such as `feat(timer): add pause and resume`. The local commit-msg hook checks the subject and allows Git merge, revert and autosquash subjects.

See [architecture](ARCHITECTURE.md) and [performance checks](docs/performance.md).
