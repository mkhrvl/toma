# Toma

Windows focus timer written in Rust. Run the console demo to print a sample four-round schedule.

## Local development

Use native Windows PowerShell and rustup. The workspace pins Rust, Clippy and rustfmt. From the repository root run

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
