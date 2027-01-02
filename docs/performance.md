# Windows overlay verification

Record the commit, Rune revision, release build, display count, scaling, refresh rates and power mode. Repeat under the same conditions after changes.

## Notification preview

Build with `cargo build --release --locked`. In PowerShell, run the following command, then switch to an editor on the display you want to test during the delay.

```powershell
Start-Sleep -Seconds 5
Start-Process .\target\release\toma.exe -ArgumentList '--preview-notification' -WindowStyle Hidden
```

Type across the moment the notification appears. Check that the caret stays in the editor, every character arrives, and clicks through the pill reach the editor. The pill should be centered horizontally within the work area, below any top taskbar. Check that the pill fades in, counts down once per second and fades out by the one-minute deadline. Repeat at 100% and 150% scaling. The automated placement test covers the coordinates at both scales but cannot verify native rendering or keyboard focus.

## Break previews

Repeat the delayed launch above with `--preview-break` and `--preview-long-break`. The warning lasts five seconds. The short and long breaks last 12 and 30 seconds respectively. Check the following on Windows.

1. Type through the pill entrance and the subtle wiggle on 3, 2 and 1. Check the expansion starts at the same position on monitors with different taskbar locations and scales.
2. Check that all monitors dim, only the foreground monitor has controls, and clicks during the break do not reach the editor. Verify the label changes at five seconds remaining.
3. Release Escape early, then hold it for one second. Repeat with the left mouse button over the hint, away from it, and on a secondary monitor. A short click should reset the fill and leave the break running. Watch for the button and text tilting together as the progress fill advances. Confirm that input returns as the overlay shrinks, before the return pill disappears.
4. Let a break expire without interaction. Repeat with a display connection, a secondary display disconnect and an active display disconnect in separate runs. Verify the preview exits without leaving any overlays or intercepting clicks.
5. Change scaling or move the taskbar during the warning. Check the return pill is centered in the updated work area.
6. With multiple displays, check that the secondary windows stay hidden during the warning. Compare cold starts and watch for a pause when the pill expands. During a hold, switch apps and confirm that a fresh hold is needed to skip.

### Partial redraw comparison

Tested the working tree based on `76692df` with Rune `1f4754c`, release builds, one 1920 ? 1080 display at 100% and 120 Hz, Balanced power mode. Ran `--preview-break` to completion on an inactive Windows desktop. Compared the default build against `cargo build --release --locked --features rune/partial-damage`. Sampled Windows process and GPU counters every 250 ms. GPU time sums engine running times for the process.

| Run order | Wall time (s) | CPU time (s) | GPU time (ms) | Peak private (MiB) | Peak GPU committed (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Default | 22.73 | 9.38 | 631 | 141.6 | 86.5 |
| Partial | 22.59 | 9.25 | 497 | 140.5 | 95.6 |
| Partial | 19.18 | 2.34 | 731 | 134.7 | 87.5 |
| Default | 19.12 | 1.98 | 646 | 132.5 | 87.5 |

The first launch of each executable took longer. GPU results changed direction between pairs. Partial redraws added 897,536 bytes to the executable. Leave the feature disabled pending repeatable savings on visible displays. These counters do not measure visible frame pacing.

## Full timer

1. Build with `cargo build --release --locked`. Start the executable directly. Record process CPU time, private bytes, handle count and GPU usage after warm-up.
2. Leave focus hidden for ten minutes. Compare CPU time against elapsed time and look for sustained GPU activity. Check for unnecessary timer wake-ups or frame requests.
3. Type in another window as the notification appears. Verify input stays there. Check placement on displays with different scaling.
4. Exercise at least 100 accelerated notification, break and countdown cycles. Sample at the same hidden point every ten cycles. Investigate continuing private memory, GPU memory or handle growth after warm-up. A stable cache can retain memory.
5. Check lock, resume and display disconnects. Confirm the overlay exits and the timer advances at most once per completed interval.

Automated schedule tests cannot establish rendering performance. Record observations before claiming an improvement.

References for implementation work include [Rune's Rust practices](https://github.com/anomalyco/rune/blob/dev/docs/rust-best-practices.md) and [overlay example](https://github.com/anomalyco/rune/tree/dev/examples/overlay-lab). Prioritize idle work, ownership and measured allocation costs.
