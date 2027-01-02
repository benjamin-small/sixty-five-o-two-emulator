//! Protected mode: loading segments from the program's tables, and going from one segment or
//! ring to another. The checks are those of Intel's 80386 Programmer's Reference Manual.

use crate::bus::Bus;
use crate::cpu::*;
use crate::flags::Flags;
use crate::instruction::{Instruction, Size};
use crate::opcode::Mnemonic;
use crate::segment::*;

/// The part of a selector that says which entry it means, and in which table. Errors name it.
/// The other two bits say for which ring the program asks.
const ENTRY: u16 = !3;
/// This bit of a selector says that the entry is in the program's own table, the LDT.
const LOCAL: u16 = 4;

/// The ring that a selector asks for.
fn asked_ring(selector: u16) -> u8 {
    selector as u8 & 3
}

/// Why the processor calls an interrupt's routine.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Cause {
    /// The program asked for it.
    Program,
    /// A chip did, or the trap flag.
    Outside,
    /// An instruction couldn't be done. Some faults have a code.
    Fault(Option<u16>),
}

impl Cpu {
    /// Whether the processor is in protected mode.
    #[inline(always)]
    pub fn is_protected(&self) -> bool {
        self.control[0] & PROTECTED != 0
    }

    /// The ring that the program runs in, from 0, which may do everything, to 3. It is that of
    /// the stack. Real mode is all ring 0.
    #[inline(always)]
    pub fn ring(&self) -> u8 {
        self.segments[SS as usize].rights.ring()
    }

    /// Put a number in a segment register as a program does, by its place in
    /// [`Cpu::segments`]. In protected mode, that looks it up in the program's tables, and fails
    /// if the program may not use it.
    pub fn load_segment<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        register: usize,
        selector: u16,
    ) -> Result<(), Fault> {
        if !self.is_protected() {
            self.set_segment(register, selector);
            return Ok(());
        }
        self.segments[register] = if register == SS as usize {
            self.stack_segment(bus, selector, self.ring())?
        } else {
            self.data_segment(bus, selector)?
        };
        Ok(())
    }

    fn data_segment<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        selector: u16,
    ) -> Result<Segment, Fault> {
        let named = selector & ENTRY;
        if named == 0 {
            let none = Segment::NONE;
            return Ok(Segment { selector, ..none });
        }
        let entry = self.entry(bus, selector)?.ok_or(Fault::General(named))?;
        let rights = entry.rights();
        let ring = self.ring().max(asked_ring(selector));
        if !rights.is_readable() || !rights.is_conforming() && rights.ring() < ring {
            return Err(Fault::General(named));
        }
        if !rights.is_present() {
            return Err(Fault::NotPresent(named));
        }
        let entry = self.mark_used(bus, selector, entry)?;
        Ok(entry.segment(selector))
    }

    /// The segment for a stack of this ring.
    fn stack_segment<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        selector: u16,
        ring: u8,
    ) -> Result<Segment, Fault> {
        let named = selector & ENTRY;
        let entry = self.entry(bus, selector)?.ok_or(Fault::General(named))?;
        let rights = entry.rights();
        if !rights.is_writable() || rights.ring() != ring || asked_ring(selector) != ring {
            return Err(Fault::General(named));
        }
        if !rights.is_present() {
            return Err(Fault::Stack(named));
        }
        let entry = self.mark_used(bus, selector, entry)?;
        Ok(entry.segment(selector))
    }

    /// The address of the entry that a selector names. `None` if it is past the end of its table,
    /// or the first one of the GDT, which means no segment.
    fn entry_address(&self, selector: u16) -> Option<u32> {
        let at = (selector & !7) as u32;
        let (base, limit) = if selector & LOCAL != 0 {
            (self.local_table.base, self.local_table.limit)
        } else {
            (self.segment_table.base, self.segment_table.limit as u32)
        };
        (selector & ENTRY != 0 && at + 7 <= limit).then(|| base.wrapping_add(at))
    }

    /// What a selector means: the entry for it in the program's tables, whether or not the program
    /// may use it. `None` if there is none. This only looks, with `peek` for the bytes at the
    /// addresses that the program uses.
    pub fn descriptor(&self, selector: u16, peek: impl Fn(u32) -> u8) -> Option<Descriptor> {
        let address = self.entry_address(selector)?;
        Some(Descriptor::read(address, peek))
    }

    /// The gate that an interrupt goes through in protected mode, if the program's table has room
    /// for one. This only looks, in the same way.
    pub fn gate(&self, interrupt: u8, peek: impl Fn(u32) -> u8) -> Option<Descriptor> {
        let Table { base, limit } = self.interrupt_table;
        let at = interrupt as u32 * 8;
        (at + 7 <= limit as u32).then(|| Descriptor::read(base.wrapping_add(at), peek))
    }

    fn entry<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        selector: u16,
    ) -> Result<Option<Descriptor>, Fault> {
        let Some(address) = self.entry_address(selector) else {
            return Ok(None);
        };
        self.entry_at(bus, address).map(Some)
    }

    fn entry_at<B: Bus + ?Sized>(&mut self, bus: &mut B, at: u32) -> Result<Descriptor, Fault> {
        Ok(Descriptor {
            low: self.read_table(bus, at, Size::Dword)?,
            high: self.read_table(bus, at.wrapping_add(4), Size::Dword)?,
        })
    }

    /// Note in a segment's entry that it was used, and give what the entry is now. Systems look
    /// there to find one that can go to a disk.
    fn mark_used<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        selector: u16,
        entry: Descriptor,
    ) -> Result<Descriptor, Fault> {
        self.set_kind(bus, selector, entry, entry.rights().kind() | 1)
    }

    fn set_kind<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        selector: u16,
        entry: Descriptor,
        kind: u8,
    ) -> Result<Descriptor, Fault> {
        let changed = Descriptor {
            high: entry.high & !0xF00 | (kind as u32) << 8,
            ..entry
        };
        if let Some(address) = self.entry_address(selector).filter(|_| changed != entry) {
            self.write_table(bus, address.wrapping_add(5), (changed.high >> 8) as u8)?;
        }
        Ok(changed)
    }

    /// Do something that changes the stack or segments in between, and if it fails, put them
    /// back.
    fn all_or_nothing(
        &mut self,
        work: impl FnOnce(&mut Self) -> Result<(), Fault>,
    ) -> Result<(), Fault> {
        let (segments, registers) = (self.segments, self.registers);
        let done = work(self);
        if done.is_err() {
            (self.segments, self.registers) = (segments, registers);
        }
        done
    }

    /// Jump to another segment, or `call` it, with a return address of that size.
    pub(crate) fn go_far<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        selector: u16,
        offset: u32,
        call: Option<Size>,
    ) -> Result<Tick, Fault> {
        if !self.is_protected() {
            self.check_target(offset)?;
            if let Some(size) = call {
                self.push(bus, self.cs() as u32, size)?;
                self.push(bus, self.ip, size)?;
            }
            self.jump_to(selector, offset);
            return Ok(Tick::Done);
        }

        let named = selector & ENTRY;
        let entry = self.entry(bus, selector)?.ok_or(Fault::General(named))?;
        let rights = entry.rights();
        let ring = self.ring();
        let asked = ring.max(asked_ring(selector));
        // Code can be gone to in the same ring only. Gates and tasks say who may use them.
        let is_allowed = if rights.is_conforming() {
            rights.ring() <= ring
        } else if rights.is_code() {
            rights.ring() == ring && asked == ring
        } else {
            rights.ring() >= asked
        };
        let is_task = matches!(rights.kind() & !WIDE, TASK) || rights.kind() == TASK_GATE;
        let is_gate = rights.kind() & !WIDE == CALL_GATE;
        let leads_somewhere = rights.is_code() || !rights.is_segment() && (is_task || is_gate);
        if !is_allowed || !leads_somewhere {
            return Err(Fault::General(named));
        }
        if !rights.is_present() {
            return Err(Fault::NotPresent(named));
        }
        if !rights.is_code() {
            return if is_gate {
                self.go_through_gate(bus, entry, call.is_some())
            } else {
                Ok(Tick::Stopped(Stop::Task))
            };
        }
        if offset > entry.limit() {
            return Err(Fault::General(0));
        }
        if let Some(size) = call {
            self.push(bus, self.cs() as u32, size)?;
            self.push(bus, self.ip, size)?;
        }
        let entry = self.mark_used(bus, selector, entry)?;
        self.continue_in(selector, entry, ring, offset);
        Ok(Tick::Done)
    }

    /// Go on in a code segment whose checks are done.
    fn continue_in(&mut self, selector: u16, entry: Descriptor, ring: u8, offset: u32) {
        self.segments[CS as usize] = entry.segment(selector & ENTRY | ring as u16);
        self.ip = offset;
        self.halted = false;
    }

    /// The code that a gate leads to, and the ring that it will run in. `outside` is 1 if a
    /// chip or a fault is the reason, which the codes of errors tell.
    fn behind_gate<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        gate: Descriptor,
        outside: u16,
    ) -> Result<(Descriptor, u8), Fault> {
        let (selector, offset) = gate.target();
        let named = selector & ENTRY | outside;
        let entry = self.entry(bus, selector)?.ok_or(Fault::General(named))?;
        let rights = entry.rights();
        // A gate never leads outwards.
        if !rights.is_code() || rights.ring() > self.ring() {
            return Err(Fault::General(named));
        }
        if !rights.is_present() {
            return Err(Fault::NotPresent(named));
        }
        if offset > entry.limit() {
            return Err(Fault::General(0));
        }
        let ring = if rights.is_conforming() {
            self.ring()
        } else {
            rights.ring()
        };
        Ok((entry, ring))
    }

    /// Call the routine that a gate leads to, or jump there. That is how an outer ring gets
    /// something done by an inner one, which decides where it begins.
    fn go_through_gate<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        gate: Descriptor,
        is_call: bool,
    ) -> Result<Tick, Fault> {
        let (entry, ring) = self.behind_gate(bus, gate, 0)?;
        let (selector, offset) = gate.target();
        let size = gate.gate_size();
        let goes_in = ring < self.ring();
        if goes_in && !is_call {
            return Err(Fault::General(selector & ENTRY));
        }
        if is_call {
            let (back, cs) = (self.ip, self.cs() as u32);
            self.all_or_nothing(|cpu| {
                if goes_in {
                    // What the caller put on its stack for the routine comes along.
                    let count = gate.high & 31;
                    let mut numbers = [0; 31];
                    for index in 0..count {
                        let at = cpu.stack_at(index * size.bytes());
                        numbers[index as usize] = cpu.read(bus, SS, at, size)?;
                    }
                    cpu.switch_stack(bus, ring, size, 0)?;
                    for &number in numbers[..count as usize].iter().rev() {
                        cpu.push(bus, number, size)?;
                    }
                }
                cpu.push(bus, cs, size)?;
                cpu.push(bus, back, size)
            })?;
        }
        let entry = self.mark_used(bus, selector, entry)?;
        self.continue_in(selector, entry, ring, offset);
        Ok(Tick::Done)
    }

    /// Change to the stack of an inner ring, and note the old one there. The entry of the task
    /// has a stack for each ring.
    fn switch_stack<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        ring: u8,
        size: Size,
        outside: u16,
    ) -> Result<(), Fault> {
        let old = (self.ss() as u32, self.registers[SP as usize]);
        let (task, ring_at) = (self.task, ring as u32);
        let is_wide = task.rights.kind() & WIDE != 0;
        let (at, bytes) = if is_wide {
            (4 + ring_at * 8, 6)
        } else {
            (2 + ring_at * 4, 4)
        };
        if at + bytes - 1 > task.limit {
            return Err(Fault::BadTask(task.selector & ENTRY | outside));
        }
        let first = self.read_table(bus, task.base.wrapping_add(at), Size::Dword)?;
        let (pointer, selector) = if is_wide {
            let second = self.read_table(bus, task.base.wrapping_add(at + 4), Size::Word)?;
            (first, second as u16)
        } else {
            (first & 0xFFFF, (first >> 16) as u16)
        };
        let segment = self.stack_segment(bus, selector, ring);
        self.segments[SS as usize] = segment.map_err(|fault| match fault {
            Fault::General(code) => Fault::BadTask(code | outside),
            Fault::Stack(code) => Fault::Stack(code | outside),
            other => other,
        })?;
        self.set_stack_pointer(pointer);
        self.push(bus, old.0, size)?;
        self.push(bus, old.1, size)
    }

    /// Call the routine for an interrupt in protected mode, where the table has gates.
    pub(crate) fn interrupt_through_gate<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        vector: u8,
        cause: Cause,
    ) -> Result<Tick, Fault> {
        let outside = (cause != Cause::Program) as u16;
        // The 2 says that it is an entry in the table of interrupts.
        let named = vector as u16 * 8 + 2 + outside;
        let at = vector as u32 * 8;
        if at + 7 > self.interrupt_table.limit as u32 {
            return Err(Fault::General(named));
        }
        let gate = self.entry_at(bus, self.interrupt_table.base.wrapping_add(at))?;
        let rights = gate.rights();
        let is_gate = rights.kind() == TASK_GATE || matches!(rights.kind() & !WIDE, 6 | 7);
        // A program may only ask for those that let its ring.
        let is_allowed = cause != Cause::Program || rights.ring() >= self.ring();
        if rights.is_segment() || !is_gate || !is_allowed {
            return Err(Fault::General(named));
        }
        if !rights.is_present() {
            return Err(Fault::NotPresent(named));
        }
        if rights.kind() == TASK_GATE {
            return Ok(Tick::Stopped(Stop::Task));
        }

        let (entry, ring) = self.behind_gate(bus, gate, outside)?;
        let (selector, offset) = gate.target();
        let size = gate.gate_size();
        // For a fault, this flag keeps a breakpoint from stopping at the same instruction again.
        let resumes = matches!(cause, Cause::Fault(_)) && vector != DOUBLE_FAULT;
        let mut flags = self.flags;
        flags.set(Flags::RESUME, resumes);
        let (back, cs) = (self.ip, self.cs() as u32);
        self.all_or_nothing(|cpu| {
            if ring < cpu.ring() {
                cpu.switch_stack(bus, ring, size, outside)?;
            }
            cpu.push(bus, flags.to_bits(), size)?;
            cpu.push(bus, cs, size)?;
            cpu.push(bus, back, size)?;
            if let Cause::Fault(Some(code)) = cause {
                cpu.push(bus, code as u32, size)?;
            }
            Ok(())
        })?;
        let entry = self.mark_used(bus, selector, entry)?;
        self.continue_in(selector, entry, ring, offset);
        let cleared = Flags::TRAP | Flags::NESTED_TASK | Flags::RESUME;
        self.flags.set(cleared, false);
        if rights.kind() & 1 == 0 {
            self.flags.set(Flags::INTERRUPTS, false);
        }
        Ok(Tick::Done)
    }

    /// Return from a far call, or from an interrupt, which has flags on the stack too. It can
    /// lead to the same ring or to an outer one. `drop` is how many bytes of numbers for the
    /// routine are to be taken off.
    pub(crate) fn return_far<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        size: Size,
        drop: u32,
        is_interrupt: bool,
    ) -> Result<Tick, Fault> {
        if is_interrupt && self.flags.has(Flags::NESTED_TASK) {
            return Ok(Tick::Stopped(Stop::Task));
        }
        let offset = self.pop(bus, size)?;
        let selector = self.pop(bus, size)? as u16;
        let flags = if is_interrupt {
            Some(self.pop(bus, size)?)
        } else {
            None
        };
        let to_virtual = flags.is_some_and(|flags| flags & Flags::VIRTUAL != 0);
        if to_virtual && size == Size::Dword && self.ring() == 0 {
            return Ok(Tick::Stopped(Stop::Virtual));
        }

        let named = selector & ENTRY;
        let entry = self.entry(bus, selector)?.ok_or(Fault::General(named))?;
        let rights = entry.rights();
        let ring = asked_ring(selector);
        let is_its_ring = if rights.is_conforming() {
            rights.ring() <= ring
        } else {
            rights.ring() == ring
        };
        if !rights.is_code() || ring < self.ring() || !is_its_ring {
            return Err(Fault::General(named));
        }
        if !rights.is_present() {
            return Err(Fault::NotPresent(named));
        }
        self.move_stack(drop);
        let goes_out = ring > self.ring();
        let outer_stack = if goes_out {
            let pointer = self.pop(bus, size)?;
            let selector = self.pop(bus, size)? as u16;
            Some((self.stack_segment(bus, selector, ring)?, pointer))
        } else {
            None
        };
        if offset > entry.limit() {
            return Err(Fault::General(0));
        }
        let entry = self.mark_used(bus, selector, entry)?;

        if let Some(flags) = flags {
            // The next instruction would clear this one, and nothing looks at it until then.
            self.load_flags(flags & !Flags::RESUME, size);
        }
        self.continue_in(selector, entry, ring, offset);
        if let Some((segment, pointer)) = outer_stack {
            self.segments[SS as usize] = segment;
            self.set_stack_pointer(pointer);
            self.move_stack(drop);
            // What an inner ring left in the other registers isn't for this one.
            for register in [ES, DS, FS, GS] {
                let segment = &mut self.segments[register as usize];
                if segment.rights.ring() < ring && !segment.rights.is_conforming() {
                    *segment = Segment::NONE;
                }
            }
        }
        Ok(Tick::Done)
    }

    /// What only ring 0 may do.
    #[inline(always)]
    pub(crate) fn check_ring_0(&self) -> Result<(), Fault> {
        if self.ring() > 0 {
            return Err(Fault::General(0));
        }
        Ok(())
    }

    /// Ring 0 says in the flags which rings may hold off interrupts, and use every port.
    #[inline(always)]
    pub(crate) fn may_use_ports(&self) -> bool {
        self.ring() <= self.flags.io_ring()
    }

    pub(crate) fn check_interrupt_flag(&self) -> Result<(), Fault> {
        if self.may_use_ports() {
            Ok(())
        } else {
            Err(Fault::General(0))
        }
    }

    /// Whether the program may use some ports. For an outer ring, the entry of the task has a
    /// map with a bit for each port, which is set if it is forbidden.
    #[inline(always)]
    pub(crate) fn check_ports<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        port: u16,
        size: Size,
    ) -> Result<(), Fault> {
        if self.may_use_ports() {
            return Ok(());
        }
        self.check_port_map(bus, port, size)
    }

    #[cold]
    fn check_port_map<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        port: u16,
        size: Size,
    ) -> Result<(), Fault> {
        /// Where a 32-bit task says at which offset the map begins.
        const MAP_AT: u32 = 102;
        let task = self.task;
        if task.rights.kind() & WIDE == 0 || task.limit < MAP_AT + 1 {
            return Err(Fault::General(0));
        }
        let map = self.read_table(bus, task.base.wrapping_add(MAP_AT), Size::Word)?;
        for port in port as u32..port as u32 + size.bytes() {
            let at = map + port / 8;
            if at > task.limit
                || self.read_table(bus, task.base.wrapping_add(at), Size::Byte)? >> (port % 8) & 1
                    != 0
            {
                return Err(Fault::General(0));
            }
        }
        Ok(())
    }

    /// The instructions that only protected mode has.
    #[cold]
    pub(crate) fn execute_protected<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        line: &Instruction,
    ) -> Result<(), Fault> {
        use Mnemonic::*;

        if !self.is_protected() {
            return Err(Fault::InvalidOpcode);
        }
        let [to, from, _] = line.operands;
        match line.mnemonic {
            StoreLocalTable => self.put(bus, line, to, self.local_table.selector as u32)?,
            StoreTask => self.put(bus, line, to, self.task.selector as u32)?,
            LoadLocalTable => {
                self.check_ring_0()?;
                let selector = self.get(bus, line, to)? as u16;
                self.local_table = if selector & ENTRY == 0 {
                    Segment::NONE
                } else {
                    let entry = self.system_entry(bus, selector, |kind| kind == LOCAL_TABLE)?;
                    entry.segment(selector)
                };
            }
            LoadTask => {
                self.check_ring_0()?;
                let selector = self.get(bus, line, to)? as u16;
                let entry = self.system_entry(bus, selector, |kind| kind & !WIDE == TASK)?;
                let busy = entry.rights().kind() & WIDE | BUSY_TASK;
                let entry = self.set_kind(bus, selector, entry, busy)?;
                self.task = entry.segment(selector);
            }
            CheckReadable | CheckWritable => {
                let selector = self.get(bus, line, to)? as u16;
                let entry = self.visible_entry(bus, selector)?;
                let is_fine = entry.is_some_and(|entry| {
                    if line.mnemonic == CheckReadable {
                        entry.rights().is_readable()
                    } else {
                        entry.rights().is_writable()
                    }
                });
                self.flags.set_zero(is_fine);
            }
            LoadRights | LoadLimit => {
                let selector = self.get(bus, line, from)? as u16;
                let entry = self.visible_entry(bus, selector)?.filter(|entry| {
                    let rights = entry.rights();
                    let has_it = if line.mnemonic == LoadRights {
                        !matches!(rights.kind(), 0 | 8 | 10 | 13)
                    } else {
                        matches!(rights.kind(), 1 | 2 | 3 | 9 | 11)
                    };
                    rights.is_segment() || has_it
                });
                self.flags.set_zero(entry.is_some());
                if let Some(entry) = entry {
                    let value = if line.mnemonic == LoadRights {
                        entry.high & 0x00F0_FF00
                    } else {
                        entry.limit()
                    };
                    self.put(bus, line, to, value & line.size.mask())?;
                }
            }
            // `ARPL`
            _ => {
                let (selector, caller) = (self.get(bus, line, to)?, self.get(bus, line, from)?);
                let changes = selector & 3 < caller & 3;
                self.flags.set_zero(changes);
                if changes {
                    self.put(bus, line, to, selector & !3 | caller & 3)?;
                }
            }
        }
        Ok(())
    }

    /// An entry for the processor itself, which has to be in the GDT and of the right kind.
    fn system_entry<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        selector: u16,
        is_right: impl Fn(u8) -> bool,
    ) -> Result<Descriptor, Fault> {
        let named = selector & ENTRY;
        let entry = self.entry(bus, selector)?.ok_or(Fault::General(named))?;
        let rights = entry.rights();
        if selector & LOCAL != 0 || rights.is_segment() || !is_right(rights.kind()) {
            return Err(Fault::General(named));
        }
        if !rights.is_present() {
            return Err(Fault::NotPresent(named));
        }
        Ok(entry)
    }

    /// An entry, if the program may know about it.
    fn visible_entry<B: Bus + ?Sized>(
        &mut self,
        bus: &mut B,
        selector: u16,
    ) -> Result<Option<Descriptor>, Fault> {
        let ring = self.ring().max(asked_ring(selector));
        let entry = self.entry(bus, selector)?;
        Ok(entry.filter(|entry| {
            let rights = entry.rights();
            rights.is_conforming() || rights.ring() >= ring
        }))
    }
}
