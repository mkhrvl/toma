# Windows overlay verification

Run after the Rune prototype exists. Record the commit, Rune revision, release build, display count, scaling, refresh rates and power mode. Repeat under the same conditions after changes.

1. Build with `cargo build --release --locked`. Start the executable directly. Record process CPU time, private bytes, handle count and GPU usage after warm-up.
2. Leave focus hidden for ten minutes. Compare CPU time against elapsed time and look for sustained GPU activity. Check for unnecessary timer wake-ups or frame requests.
3. Type in another window as the warning appears. Verify input stays there. Check placement on displays with different scaling.
4. Exercise at least 100 accelerated warning, break and countdown cycles. Sample at the same hidden point every ten cycles. Investigate continuing private memory, GPU memory or handle growth after warm-up. A stable cache can retain memory.
5. Check lock, resume and display disconnects. Confirm the overlay exits and the timer advances at most once per completed interval.

Automated schedule tests cannot establish rendering performance. Record observations before claiming an improvement.

References for implementation work include [Rune's Rust practices](https://github.com/anomalyco/rune/blob/dev/docs/rust-best-practices.md) and [overlay example](https://github.com/anomalyco/rune/tree/dev/examples/overlay-lab). Prioritize idle work, ownership and measured allocation costs.
