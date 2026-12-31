//! What the guide says that the BIOS does is what it does.

mod common;

use common::pc_with;
use emu6502_pc::{Request, Stop};

#[test]
fn the_guide_lists_every_request_of_the_bios() {
    let guide = include_str!("../../../docs/dos.md");
    for interrupt in [0x10, 0x16, 0x1A] {
        for number in 0..=255 {
            // INT; HLT
            let mut pc = pc_with(&[0xCD, interrupt, 0xF4], "");
            // Mode 3, or something else that all of them have.
            pc.cpu.set_ax((number as u16) << 8 | 3);
            pc.cpu.set_bx(0x10);
            pc.interrupts.masked = 0xFF;
            pc.run(100);
            let is_there = !matches!(pc.stopped, Some(Stop::Unknown { .. }));
            let row = format!("| `INT {interrupt:02X}h`, {number:02X}h | ");
            assert_eq!(guide.contains(&row), is_there, "{row}");
            let request = Request { interrupt, number };
            if is_there {
                let name = request.name().unwrap();
                let has_name = guide
                    .to_lowercase()
                    .contains(&format!("{row}{name} |").to_lowercase());
                assert!(has_name, "{row}{name}");
            }
        }
    }
}
