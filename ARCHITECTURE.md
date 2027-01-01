# Toma architecture

One Windows executable, two Cargo packages.

## Ownership

- `crates/toma-core` owns session rules. Its schedule counts completed focus periods and resets at the long break. Nonzero rounds are enforced by the type. Production and build dependencies are checked through Cargo metadata. Tests exercise the public interface.
- `crates/toma` owns the application event loop. Add Rune here with a pinned Git revision. Keep Windows integration, settings and theme choices here. Introduce modules as behavior arrives.

## Timing

Pass monotonic time into core transitions so tests can advance a whole day without sleeping. Compute remaining time from a deadline. The app schedules the next visible change or deadline, whichever comes first. Recheck the current phase after waking so delayed events cannot double-count a round.

Show the warning without activating a window during the final minute. Use a dimmed full-screen overlay for breaks. Switch its content for the last five seconds, including those seconds in the break. Restore the desktop when focus begins. Preserve a deliberate skip action.

Keep the initial design minimal with charcoal surfaces, configurable accents and restrained motion.
