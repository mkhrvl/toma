# Toma architecture

One Windows executable, two Cargo packages.

## Ownership

- `crates/toma-core` owns session rules. Its schedule counts completed focus periods and resets at the long break. Nonzero rounds are enforced by the type. Production and build dependencies are checked through Cargo metadata. Tests exercise the public interface.
- `crates/toma` owns the application event loop, Windows integration and the pinned Rune dependency. Keep the test-only `rune-host` dependency at the same revision so placement tests exercise the renderer's geometry code.

## Timing

Pass monotonic time into core transitions so tests can advance a whole day without sleeping. Compute remaining time from a deadline. The app schedules the next visible change or deadline, whichever comes first. Recheck the current phase after waking so delayed events cannot double-count a round.

The standalone notification preview uses a windowless Rune app and a CPU-rendered, input-transparent overlay. It selects the foreground window's monitor at launch and falls back to the primary display. Rune positions the pill within the work area. The preview owns its one-minute deadline until session timing is connected.

In the break previews, one Rune overlay owns the monotonic preview clock. It draws the click-through pill on a full-screen surface on the foreground monitor. At break time it enables input and drives dimmers on the other monitors. Each dimmer forwards pointer holds to the active overlay. The clock stays local to the app until session timing is connected. The last five seconds belong to the break. On expiry or deliberate skip, release input and restore the previous workspace before animating the return pill. Refresh pill placement when display geometry changes. End the preview when a monitor is added or removed.

The break previews use Rune's DX12 renderer for the full-screen surfaces. Keep `layer-effects` enabled so Rune composites the pill and skip control with their children rotated together. During motion a zero-duration poll wake requests the next display refresh. Settled views sleep until the next visible change.

Expansion and contraction each last 560 ms. Expansion plays the contraction spring in reverse, including the pill bounce and caption fade. Rune prepares hidden secondary surfaces at startup. The expansion clock starts after requesting dimmer visibility and keyboard focus. Those requests are asynchronous. The break deadline and numeral glides use the original preview clock. Motion is sampled from elapsed time so a delayed frame doesn't extend a phase. The 700 ms return pill pause and 200 ms exit are cosmetic.

Keep the initial design minimal with charcoal surfaces, configurable accents and restrained motion.
