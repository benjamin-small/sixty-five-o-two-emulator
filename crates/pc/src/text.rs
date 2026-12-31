//! A PC's letters.

use alloc::string::String;

/// The characters 80 to FF, as the PC's first screens drew them. Code page 437.
const UPPER: &str = "\
ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐\
└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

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
}
