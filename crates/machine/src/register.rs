//! What a chip's register holds.

/// One register of a chip, from [`Machine::register_at`](crate::Machine::register_at).
///
/// Storing in a register and reading it back don't always go to the same place. On a C64, reading
/// `$D012` gives the line that is being drawn, and storing there sets the one to interrupt at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register {
    /// What reading it gives. `None` if it can only be told things, as with most of a sound chip:
    /// reading those gives whatever is left on the wires.
    pub reads: Option<u8>,
    /// What the chip was last told there, by a program or an app, as far as that is known.
    /// `None` if nothing is kept, as when storing only clears something, or passes a byte on.
    pub stored: Option<u8>,
}
