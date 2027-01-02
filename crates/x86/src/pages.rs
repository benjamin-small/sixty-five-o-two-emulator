//! Pages: with them, a program's address is looked up in tables to find the memory behind it.

use crate::bus::Bus;
use crate::cpu::{Cpu, Fault};
use crate::instruction::Size;

/// How many pages the processor remembers.
pub(crate) const REMEMBERED: usize = 256;

/// CR0's bit that switches pages on.
pub(crate) const PAGING: u32 = 1 << 31;

/// The bits of an entry in the tables.
const PRESENT: u32 = 1;
const WRITABLE: u32 = 1 << 1;
const FOR_RING_3: u32 = 1 << 2;
const USED: u32 = 1 << 5;
const WRITTEN: u32 = 1 << 6;

/// The part of an address that says which page it is on.
const PAGE: u32 = !0xFFF;

/// A page that the processor remembers, so that it needn't look in the tables each time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Page {
    /// Its address for the program. The low bits are those of its entry in the table: 1 that it
    /// is there, 2 that ring 3 may write it, 4 that ring 3 may read it, and 40h that it
    /// was written. All of it is 0 if nothing is remembered.
    pub linear: u32,
    /// Its address in memory.
    pub physical: u32,
}

impl Cpu {
    /// Whether addresses go through pages.
    #[inline(always)]
    pub fn has_pages(&self) -> bool {
        self.control[0] & PAGING != 0
    }

    /// Find the address in memory behind one that a program uses, as the processor does to read
    /// or write there: it marks the page as used, and remembers it. Without pages, both are the
    /// same.
    #[inline(always)]
    pub fn translate<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        to_write: bool,
    ) -> Result<u32, Fault> {
        if !self.has_pages() {
            return Ok(linear);
        }
        self.translate_for(bus, linear, to_write, self.ring() == 3)
    }

    /// The same for the processor itself, which may use every page.
    fn translate_inside<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        to_write: bool,
    ) -> Result<u32, Fault> {
        if !self.has_pages() {
            return Ok(linear);
        }
        self.translate_for(bus, linear, to_write, false)
    }

    #[inline(always)]
    fn translate_for<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        to_write: bool,
        in_ring_3: bool,
    ) -> Result<u32, Fault> {
        let needs = match (to_write, in_ring_3) {
            (false, false) => PRESENT,
            (false, true) => PRESENT | FOR_RING_3,
            (true, false) => PRESENT | WRITTEN,
            (true, true) => PRESENT | WRITTEN | FOR_RING_3 | WRITABLE,
        };
        let page = self.pages[(linear >> 12) as usize % REMEMBERED];
        if page.linear & (PAGE | needs) == linear & PAGE | needs {
            return Ok(page.physical | linear & !PAGE);
        }
        self.look_up(bus, linear, to_write, in_ring_3)
    }

    /// Find a page in the tables. CR3 says where the first one is, each entry there leads to one
    /// of 1,024 others, and each entry in those to a page.
    #[cold]
    #[inline(never)]
    fn look_up<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        to_write: bool,
        in_ring_3: bool,
    ) -> Result<u32, Fault> {
        let first_at = (self.control[3] & PAGE) + (linear >> 22) * 4;
        bus.uses(None);
        let first = bus.read_dword(first_at);
        let second_at = (first & PAGE) + (linear >> 12 & 0x3FF) * 4;
        let second = if first & PRESENT != 0 {
            bus.uses(None);
            bus.read_dword(second_at)
        } else {
            0
        };
        let both = first & second;
        let is_there = second & PRESENT != 0;
        let is_allowed =
            !in_ring_3 || both & FOR_RING_3 != 0 && (!to_write || both & WRITABLE != 0);
        if !is_there || !is_allowed {
            self.control[2] = linear;
            return Err(Fault::Page(
                is_there as u16 | (to_write as u16) << 1 | (in_ring_3 as u16) << 2,
            ));
        }

        let mut mark = |at, old, new| {
            if new != old {
                bus.uses(None);
                bus.write_dword(at, new);
            }
        };
        mark(first_at, first, first | USED);
        let marked = second | USED | if to_write { WRITTEN } else { 0 };
        mark(second_at, second, marked);
        let physical = second & PAGE;
        self.pages[(linear >> 12) as usize % REMEMBERED] = Page {
            linear: linear & PAGE | both & (PRESENT | WRITABLE | FOR_RING_3) | marked & WRITTEN,
            physical,
        };
        Ok(physical | linear & !PAGE)
    }

    /// Say which address is used next, if that isn't where it is.
    fn tell<B: Bus + ?Sized>(&self, bus: &mut B, linear: u32) {
        if self.has_pages() {
            bus.uses(Some(linear));
        }
    }

    /// Where an address that a program uses is in memory, or `None` if its page isn't there.
    /// This only looks. It leaves no marks, and doesn't ask whether the program may use it. A page that
    /// the processor remembers is where it was then, even if the tables have changed.
    pub fn physical(&self, linear: u32, peek: impl Fn(u32) -> u8) -> Option<u32> {
        if !self.has_pages() {
            return Some(linear);
        }
        let within = linear & !PAGE;
        let page = self.pages[(linear >> 12) as usize % REMEMBERED];
        if page.linear & (PAGE | PRESENT) == linear & PAGE | PRESENT {
            return Some(page.physical | within);
        }
        let entry = |table: u32, place: u32| {
            let at = (table & PAGE) + (place & 0x3FF) * 4;
            let entry = u32::from_le_bytes([0, 1, 2, 3].map(|byte| peek(at + byte)));
            (entry & PRESENT != 0).then_some(entry)
        };
        let first = entry(self.control[3], linear >> 22)?;
        let second = entry(first, linear >> 12)?;
        Some(second & PAGE | within)
    }

    /// Forget the pages that are remembered, as loading CR3 does. Call it after changing the
    /// tables from outside.
    pub fn forget_pages(&mut self) {
        self.pages = [Page::default(); REMEMBERED];
    }

    /// Where the second page starts, if some bytes are on two.
    fn next_page(linear: u32, bytes: u32) -> Option<u32> {
        let last = linear.wrapping_add(bytes - 1);
        ((linear ^ last) & PAGE != 0).then_some(last & PAGE)
    }

    /// Make sure that some bytes can be written, without writing them.
    pub(crate) fn check_pages<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        bytes: u32,
    ) -> Result<(), Fault> {
        self.translate(bus, linear, true)?;
        if let Some(second) = Self::next_page(linear, bytes) {
            self.translate(bus, second, true)?;
        }
        Ok(())
    }

    /// Apart from the rest, as most programs have no pages and run faster without this in the way.
    #[inline(never)]
    pub(crate) fn read_through_pages<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        size: Size,
    ) -> Result<u32, Fault> {
        if Self::next_page(linear, size.bytes()).is_some() {
            return self.read_two_pages(bus, linear, size);
        }
        let address = self.translate(bus, linear, false)?;
        bus.uses(Some(linear));
        Ok(match size {
            Size::Byte => bus.read(address) as u32,
            Size::Word => bus.read_word(address) as u32,
            Size::Dword => bus.read_dword(address),
        })
    }

    /// Apart from the rest, as most programs have no pages and run faster without this in the way.
    #[inline(never)]
    pub(crate) fn write_through_pages<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        value: u32,
        size: Size,
    ) -> Result<(), Fault> {
        if Self::next_page(linear, size.bytes()).is_some() {
            return self.write_two_pages(bus, linear, value, size);
        }
        let address = self.translate(bus, linear, true)?;
        bus.uses(Some(linear));
        match size {
            Size::Byte => bus.write(address, value as u8),
            Size::Word => bus.write_word(address, value as u16),
            Size::Dword => bus.write_dword(address, value),
        }
        Ok(())
    }

    #[cold]
    fn read_two_pages<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        size: Size,
    ) -> Result<u32, Fault> {
        let mut value = 0;
        for byte in 0..size.bytes() {
            let linear = linear.wrapping_add(byte);
            let address = self.translate(bus, linear, false)?;
            bus.uses(Some(linear));
            value |= (bus.read(address) as u32) << (byte * 8);
        }
        Ok(value)
    }

    #[cold]
    fn write_two_pages<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        value: u32,
        size: Size,
    ) -> Result<(), Fault> {
        // If one of them can't be written, neither is.
        self.check_pages(bus, linear, size.bytes())?;
        for byte in 0..size.bytes() {
            let linear = linear.wrapping_add(byte);
            let address = self.translate(bus, linear, true)?;
            bus.uses(Some(linear));
            bus.write(address, (value >> (byte * 8)) as u8);
        }
        Ok(())
    }

    /// Read a part of a table that the processor uses.
    pub(crate) fn read_table<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        size: Size,
    ) -> Result<u32, Fault> {
        let mut value = 0;
        for byte in 0..size.bytes() {
            let linear = linear.wrapping_add(byte);
            let address = self.translate_inside(bus, linear, false)?;
            self.tell(bus, linear);
            value |= (bus.read(address) as u32) << (byte * 8);
        }
        Ok(value)
    }

    /// Write one byte of a table that the processor uses.
    pub(crate) fn write_table<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        linear: u32,
        value: u8,
    ) -> Result<(), Fault> {
        let address = self.translate_inside(bus, linear, true)?;
        self.tell(bus, linear);
        bus.write(address, value);
        Ok(())
    }
}
