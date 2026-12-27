//! Reading the text on the screen.

/// The character a screen code shows, as close as plain text gets. `lower` is
/// for when the program has chosen the character set with small letters.
/// Reversed characters give the same as normal ones, and graphics shapes give
/// `·`.
pub fn character(screen_code: u8, lower: bool) -> char {
    let code = screen_code & 0x7F;
    match code {
        0x00 => '@',
        0x01..=0x1A if lower => (b'a' + code - 1) as char,
        0x01..=0x1A => (b'A' + code - 1) as char,
        0x1B => '[',
        0x1C => '£',
        0x1D => ']',
        0x1E => '↑',
        0x1F => '←',
        0x20..=0x3F => code as char,
        0x41..=0x5A if lower => code as char,
        0x60 => ' ',
        _ => '·',
    }
}
