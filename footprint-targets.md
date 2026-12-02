# Footprint targets

Desired values, not hard limits; `cargo xtask footprint` and `cargo xtask size-report` read them from this file and only warn on a miss.

Targets: release binary ~20 MB; installer ~25 MB; RSS ~50 MB with no window open, ~100 MB with the main window open, each measured 10 s after reaching that state; ~0 % CPU when idle.
