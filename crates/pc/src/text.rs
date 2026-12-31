//! A PC's letters.

use alloc::string::String;

/// The characters 80 to FF, as the PC's first screens drew them. Code page 437.
const UPPER: &str = "\
ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

/// The pictures for 00 to 1F, which only show where a byte doesn't do something instead.
const LOWER: &str = " ☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼";

/// The character that a byte stands for. The first 128 are ASCII.
pub fn character(byte: u8) -> char {
    match byte {
        0..=0x7F => byte as char,
        _ => UPPER.chars().nth(byte as usize - 0x80).unwrap_or('?'),
    }
}

/// Bytes that a program wrote, as text.
pub fn from_dos(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| character(byte)).collect()
}

/// Bytes that a program printed, as a PC's screen shows them. Beeps, tabs, line ends and going
/// back a letter stay what they are. The rest have pictures, so this is safe to print in a
/// terminal: a program can't send it commands.
pub fn on_screen(bytes: &[u8]) -> String {
    let show = |&byte: &u8| match byte {
        0x07..=0x0A | b'\r' => byte as char,
        _ => picture(byte),
    };
    bytes.iter().map(show).collect()
}

/// The picture that a PC's screen has for a byte. There is one for each.
pub fn picture(byte: u8) -> char {
    match byte {
        0..=0x1F => LOWER.chars().nth(byte as usize).unwrap_or(' '),
        0x7F => '⌂',
        _ => character(byte),
    }
}

/// The byte for a character, if a PC has it.
pub fn byte(character: char) -> Option<u8> {
    if character.is_ascii() {
        return Some(character as u8);
    }
    let index = UPPER.chars().position(|it| it == character)?;
    Some(0x80 + index as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_has_a_character_of_its_own() {
        assert_eq!(UPPER.chars().count(), 128);
        for value in 0..=255 {
            assert_eq!(byte(character(value)), Some(value));
        }
        assert_eq!(from_dos(&[0x82, 0xC4, 0xE1]), "é─ß");
        assert_eq!(byte('語'), None);
    }

    #[test]
    fn a_program_cant_command_a_terminal() {
        assert_eq!(LOWER.chars().count(), 32);
        assert!((0..=255).all(|byte| !picture(byte).is_control()));
        assert_eq!(on_screen(b"\x1B[2J\x0C\x7F"), "←[2J♀⌂");
        assert_eq!(on_screen(b"a\x08b\t\x07\r\n\x82"), "a\x08b\t\x07\r\né");
    }
}
