# Toma architecture

One Windows executable, two Cargo packages.

## Ownership

- `crates/toma-core` owns session rules. Its schedule counts completed focus periods and resets at the long break. Nonzero rounds are enforced by the type. Production and build dependencies are checked through Cargo metadata. Tests exercise the public interface.
- `crates/toma` owns the application event loop, Windows integration and the pinned Rune dependency. Keep the test-only `rune-host` dependency at the same revision so placement tests exercise the renderer's geometry code.

## Timing

Pass monotonic time into core transitions so tests can advance a whole day without sleeping. Compute remaining time from a deadline. The app schedules the next visible change or deadline, whichever comes first. Recheck the current phase after waking so delayed events cannot double-count a round.

The standalone notification preview uses a windowless Rune app and a CPU-rendered, input-transparent overlay. It selects the foreground window's monitor at launch and falls back to the primary display. Rune positions the pill within the work area. The preview owns its one-minute deadline until session timing is connected.

Use a dimmed full-screen overlay for breaks. Switch its content for the last five seconds, including those seconds in the break. Restore the desktop when focus begins. Preserve a deliberate skip action.

Keep the initial design minimal with charcoal surfaces, configurable accents and restrained motion.
