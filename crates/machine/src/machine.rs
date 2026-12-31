//! What every machine can do.

use alloc::vec::Vec;
use core::fmt;

use emu6502_cpu::{BusCycle, Cpu, Instruction};

use crate::{Activity, Ahead, Levels, Register, Sound, SoundVoice};

/// A named stretch of memory, for labelling addresses in an app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    /// What the area is for, such as `"Stack"`.
    pub name: &'static str,
    /// Its first address.
    pub start: u16,
    /// Its last address.
    pub end: u16,
}

impl Region {
    /// Whether an address is in this area.
    pub fn contains(&self, address: u16) -> bool {
        (self.start..=self.end).contains(&address)
    }
}

/// More cycles than any one instruction takes, even when other hardware holds
/// the processor up first. The longest wait is an NES copying its sprites, which
/// takes 514 and a few more if it plays recorded sound meanwhile.
pub const LONGEST_STEP: u32 = 1024;

/// Why [`Machine::run_until`] stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// The app's condition became true.
    Condition,
    /// The cycle limit was reached first.
    CycleLimit,
    /// The processor hit a JAM opcode and locked up.
    Jammed,
    /// The frame being drawn was finished. Only from [`Machine::run_frame`].
    FrameDone,
}

/// A machine's picture, as it is right now. While a frame is being drawn, the
/// part not reached yet still shows the frame before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen<'a> {
    /// How many pixels wide it is.
    pub width: usize,
    /// How many pixels high it is.
    pub height: usize,
    /// One color number per pixel, row by row from the top left.
    pub pixels: &'a [u8],
    /// The red, green and blue of each color number. Apps are free to use
    /// other colors instead.
    pub palette: &'a [[u8; 3]],
    /// For machines that can tint a whole row: which 64 colors of the palette
    /// each row uses, counting from 0. Otherwise empty.
    pub tints: &'a [u8],
    /// How many frames have been finished.
    pub frame: u64,
}

impl<'a> Screen<'a> {
    /// The red, green and blue of each pixel, row by row from the top left.
    pub fn colors(self) -> impl Iterator<Item = [u8; 3]> + 'a {
        let rows = self.pixels.chunks(self.width.max(1)).enumerate();
        rows.flat_map(move |(row, pixels)| {
            let first = self.tints.get(row).map_or(0, |&tint| tint as usize * 64);
            pixels
                .iter()
                .map(move |&pixel| self.palette[first + pixel as usize])
        })
    }
}

/// A program that would run past the end of memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadError {
    /// Where loading was meant to start.
    pub address: u16,
    /// How many bytes the program has.
    pub len: usize,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} bytes at ${:04X} would run past the end of memory at $FFFF",
            self.len, self.address
        )
    }
}

impl core::error::Error for LoadError {}

/// An instruction with the bytes the processor read, which may have changed
/// since: from the cycle that fetched its opcode, and those `later`. `peek`
/// is for any it didn't read.
fn as_read<'a>(
    fetch: &BusCycle,
    later: impl Iterator<Item = &'a BusCycle> + Clone,
    peek: impl Fn(u16) -> u8,
) -> Instruction {
    // Its other bytes are read before the next one is fetched.
    let rest = later.take_while(|it| !it.is_opcode_fetch);
    Instruction::read(fetch.address, |wanted| {
        let is_it = |it: &&BusCycle| it.address == wanted && !it.is_write && !it.stalled;
        match rest.clone().find(is_it) {
            _ if wanted == fetch.address => fetch.value,
            Some(cycle) => cycle.value,
            None => peek(wanted),
        }
    })
}

/// A whole machine: a processor and whatever is wired to it.
///
/// Nothing here is hidden. `cpu_mut` hands you the processor to change as you
/// like, `peek` and `poke` reach memory directly, and each machine's own
/// fields are public too.
///
/// Machines are plain data. To save one, `clone()` it; to go back, assign the
/// clone. Running again from a saved machine always gives the same result.
pub trait Machine {
    /// The processor.
    fn cpu(&self) -> &Cpu;
    /// The processor, to change.
    fn cpu_mut(&mut self) -> &mut Cpu;

    /// Run one clock cycle and return what happened on the bus.
    fn tick(&mut self) -> BusCycle;
    /// Press the reset button. Memory keeps its contents.
    fn reset(&mut self);

    /// Look at a byte. Never changes anything.
    fn peek(&self, address: u16) -> u8;
    /// Change a byte directly, without the side effects of a real write.
    fn poke(&mut self, address: u16, value: u8);
    /// Read as the processor would, side effects included.
    fn bus_read(&mut self, address: u16) -> u8;
    /// Write as the processor would, side effects included.
    fn bus_write(&mut self, address: u16, value: u8);

    /// Places that are probably code, for telling it from data: where the
    /// interrupts go, and anything a system in ROM promises.
    fn code_hints(&self) -> Vec<u16> {
        [0xFFFA, 0xFFFC, 0xFFFE]
            .map(|at| u16::from_le_bytes([self.peek(at), self.peek(at + 1)]))
            .to_vec()
    }

    /// Whether what `peek` shows at an address can change without the processor
    /// writing to that very address: a chip's register, or memory that can be
    /// switched for other memory. A debugger has to keep looking at those.
    fn can_change_by_itself(&self, address: u16) -> bool {
        let _ = address;
        false
    }

    /// Whether writing to an address can change what `peek` shows there. Not
    /// for a chip's register that keeps what is written somewhere else, such
    /// as a timer that shows its count. A debugger won't say that a write
    /// changed one of those.
    fn shows_writes(&self, address: u16) -> bool {
        let _ = address;
        true
    }

    /// Whether the processor reading one address can change what `peek` shows
    /// at another, or at the same one. Some chips' registers are cleared by
    /// being read. A debugger needs this to say which instruction did it.
    fn read_changes(&self, read: u16, shown: u16) -> bool {
        let _ = (read, shown);
        false
    }

    /// Which bank of the program an address shows, for machines that can switch
    /// others in. `None` where there is only ever one thing.
    fn bank_at(&self, address: u16) -> Option<u16> {
        let _ = address;
        None
    }

    /// The machine's memory areas, in address order.
    fn regions(&self) -> &[Region];
    /// What the processor has been touching.
    fn activity(&self) -> &Activity;
    /// The activity record, to clear or adjust.
    fn activity_mut(&mut self) -> &mut Activity;

    /// The register of a chip at an address: what reading it gives, and what it was last told.
    /// `None` if the processor sees none there now. This changes nothing.
    fn register_at(&self, _address: u16) -> Option<Register> {
        None
    }

    /// The machine's picture, or `None` if it has no screen.
    fn screen(&self) -> Option<Screen<'_>> {
        None
    }

    /// What the machine plays, or `None` if it has no sound chip.
    fn sound(&self) -> Option<&Sound> {
        None
    }

    /// The same, to switch on, take samples from, or adjust.
    fn sound_mut(&mut self) -> Option<&mut Sound> {
        None
    }

    /// The voices of its sound chip, in the order [`Sound`] has their levels.
    /// Empty if it has none.
    fn voices(&self) -> &[SoundVoice] {
        &[]
    }

    /// The levels each voice will have if the program leaves the sound chip alone,
    /// for drawing their waves: `count` of them, the first as it is now and the rest
    /// `apart` cycles after each other. Empty if it has no sound chip.
    ///
    /// Nothing moves on. This also works while nobody collects [`Sound`], and while
    /// the machine is paused.
    fn levels_ahead(&self, _apart: u32, _count: usize) -> Vec<Levels> {
        Vec::new()
    }

    /// Copy a program into memory. Changes nothing if it doesn't fit.
    fn load(&mut self, address: u16, program: &[u8]) -> Result<(), LoadError> {
        if address as usize + program.len() > 0x10000 {
            return Err(LoadError {
                address,
                len: program.len(),
            });
        }
        for (target, &byte) in (address..=0xFFFF).zip(program) {
            self.poke(target, byte);
        }
        Ok(())
    }

    /// Run until the current instruction finishes, or for one whole
    /// instruction if between two. Returns the number of cycles taken.
    ///
    /// Servicing an interrupt counts as one step. Stops early if the processor
    /// jams, or is still paused by other hardware after [`LONGEST_STEP`] cycles.
    fn step_instruction(&mut self) -> u32 {
        for taken in 1..=LONGEST_STEP {
            let done = self.tick();
            let cpu = self.cpu();
            if cpu.is_jammed() || (cpu.is_between_instructions() && !done.stalled) {
                return taken;
            }
        }
        LONGEST_STEP
    }

    /// What [`step_instruction`](Self::step_instruction) would do now. Nothing
    /// changes.
    ///
    /// This runs it on a copy, so it takes everything into account, even a
    /// chip that is about to interrupt. The same start always gives the same
    /// result, so unless someone changes the machine first, this is what will
    /// happen.
    ///
    /// Partway through an instruction it is found in the recent cycles, so that
    /// needs activity recording on.
    fn look_ahead(&self) -> Ahead
    where
        Self: Clone,
    {
        let interrupt = self.cpu().current.servicing;
        let mut copy = self.clone();
        copy.activity_mut().enabled = false;
        if let Some(sound) = copy.sound_mut() {
            sound.enabled = false;
        }
        let mut cycles = Vec::new();
        for _ in 0..LONGEST_STEP {
            let done = copy.tick();
            cycles.push(done);
            let cpu = copy.cpu();
            if cpu.is_jammed() || (cpu.is_between_instructions() && !done.stalled) {
                break;
            }
        }
        let instruction = interrupt.is_none().then(|| {
            // What it has read already counts, even if someone changed it since.
            let recent = &self.activity().recent;
            let begun = if self.cpu().is_between_instructions() {
                None
            } else {
                recent.iter().rposition(|cycle| cycle.is_opcode_fetch)
            };
            let read = recent.range(begun.unwrap_or(recent.len())..);
            let mut all = read.chain(&cycles).skip_while(|it| !it.is_opcode_fetch);
            match all.next() {
                Some(fetch) => as_read(fetch, all, |address| self.peek(address)),
                None => self.disassemble(self.current_instruction()),
            }
        });
        Ahead {
            instruction,
            interrupt,
            cycles,
            cpu: copy.cpu().clone(),
        }
    }

    /// Run a number of clock cycles.
    fn run_cycles(&mut self, cycles: u64) {
        for _ in 0..cycles {
            self.tick();
        }
    }

    /// Run until `condition` is true, checking after every cycle. At least one
    /// cycle always runs, so calling this again moves on from a breakpoint.
    ///
    /// For a breakpoint, compare with
    /// [`next_instruction`](Cpu::next_instruction), which is only set when an
    /// instruction is about to begin:
    ///
    /// ```
    /// # use emu6502_machine::{FlatMachine, Machine};
    /// # let mut machine = FlatMachine::with_program(0x0600, &[0xEA, 0xEA, 0xEA]).unwrap();
    /// machine.run_until(1_000, |m| m.cpu.next_instruction() == Some(0x0602));
    /// assert_eq!(machine.cpu.pc, 0x0602);
    /// ```
    fn run_until(&mut self, max_cycles: u64, mut condition: impl FnMut(&Self) -> bool) -> Stop
    where
        Self: Sized,
    {
        for _ in 0..max_cycles {
            self.tick();
            if condition(self) {
                return Stop::Condition;
            }
            if self.cpu().is_jammed() {
                return Stop::Jammed;
            }
        }
        Stop::CycleLimit
    }

    /// Run until the frame being drawn is finished, or until `condition` is
    /// true or the processor jams. Pass `|_| false` for no condition. Returns
    /// `None`, and runs nothing, if the machine has no screen.
    fn run_frame(&mut self, mut condition: impl FnMut(&Self) -> bool) -> Option<Stop>
    where
        Self: Sized,
    {
        let frame = self.screen()?.frame;
        let stop = self.run_until(u64::MAX, |machine| {
            condition(machine) || machine.screen().is_none_or(|screen| screen.frame != frame)
        });
        let finished = self.screen()?.frame != frame;
        Some(if finished { Stop::FrameDone } else { stop })
    }

    /// Where the instruction in progress began, or the one about to begin. The
    /// program counter has already moved on partway through one.
    ///
    /// It is found in the recent cycles, so it needs activity recording on.
    fn current_instruction(&self) -> u16 {
        let cpu = self.cpu();
        if cpu.is_between_instructions() || cpu.current.servicing.is_some() {
            return cpu.pc;
        }
        let mut recent = self.activity().recent.iter().rev();
        let fetch = recent.find(|cycle| cycle.is_opcode_fetch);
        fetch.map_or(cpu.pc, |cycle| cycle.address)
    }

    /// The latest instructions that finished, last one last. They are as they
    /// were when they ran, even if memory has changed since.
    ///
    /// They are found in the recent cycles, so this needs activity recording
    /// on, and goes back no further than those do.
    fn recent_instructions(&self, count: usize) -> Vec<Instruction> {
        let cpu = self.cpu();
        let recent = &self.activity().recent;
        let is_partway = !cpu.is_between_instructions() && cpu.current.servicing.is_none();
        let starts = (0..recent.len())
            .rev()
            .filter(|&at| recent[at].is_opcode_fetch);
        let mut found: Vec<Instruction> = starts
            .skip(is_partway as usize)
            .take(count)
            .map(|at| as_read(&recent[at], recent.range(at + 1..), |it| self.peek(it)))
            .collect();
        found.reverse();
        found
    }

    /// The instruction at an address, ready to print.
    fn disassemble(&self, address: u16) -> Instruction {
        Instruction::read(address, |address| self.peek(address))
    }

    /// The memory area an address is in.
    fn region_at(&self, address: u16) -> Option<&Region> {
        self.regions().iter().find(|area| area.contains(address))
    }
}
