# Windows overlay verification

Record the commit, Rune revision, release build, display count, scaling, refresh rates and power mode. Repeat under the same conditions after changes.

## Notification preview

Build with `cargo build --release --locked`. In PowerShell, run the following command, then switch to an editor on the display you want to test during the delay.

```powershell
Start-Sleep -Seconds 5
Start-Process .\target\release\toma.exe -ArgumentList '--preview-notification' -WindowStyle Hidden
```

Type across the moment the notification appears. Check that the caret stays in the editor, every character arrives, and clicks through the pill reach the editor. The pill should be centered horizontally within the work area, below any top taskbar. Check that the pill fades in, counts down once per second and fades out by the one-minute deadline. Repeat at 100% and 150% scaling. The automated placement test covers the coordinates at both scales but cannot verify native rendering or keyboard focus.

## Full timer

1. Build with `cargo build --release --locked`. Start the executable directly. Record process CPU time, private bytes, handle count and GPU usage after warm-up.
2. Leave focus hidden for ten minutes. Compare CPU time against elapsed time and look for sustained GPU activity. Check for unnecessary timer wake-ups or frame requests.
3. Type in another window as the notification appears. Verify input stays there. Check placement on displays with different scaling.
4. Exercise at least 100 accelerated notification, break and countdown cycles. Sample at the same hidden point every ten cycles. Investigate continuing private memory, GPU memory or handle growth after warm-up. A stable cache can retain memory.
5. Check lock, resume and display disconnects. Confirm the overlay exits and the timer advances at most once per completed interval.

Automated schedule tests cannot establish rendering performance. Record observations before claiming an improvement.

References for implementation work include [Rune's Rust practices](https://github.com/anomalyco/rune/blob/dev/docs/rust-best-practices.md) and [overlay example](https://github.com/anomalyco/rune/tree/dev/examples/overlay-lab). Prioritize idle work, ownership and measured allocation costs.
