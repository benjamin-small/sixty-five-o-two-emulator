//! The emulated PC with DOS, for JavaScript.
//!
//! It is a package of its own, so that a page with a C64 or an NES doesn't have to fetch a PC
//! too. What those have, a [`Pc`](JsPc) has under the same name:
//!
//! ```js
//! const pc = new Pc();
//! pc.addFile("LEVEL1.DAT", bytes);
//! pc.load("GAME.EXE", file);
//! pc.runFrame();
//! pc.cpu.eax;                        // look
//! pc.change({ cpu: { eax: 5 } });    // and touch
//! ```
//!
//! Addresses are plain numbers, from 0 to 8 MB. Where a segment matters, it stands beside the
//! address. See the README next to this code for more.

mod debug;
mod state;
mod types;

use debug::RunResult;
use emu6502_js::{change, to_js, Parts};
use emu6502_pc::{
    text, Address, Condition, DateTime, Debugger, Goal, History, Key, Moment, Name, Pc,
};
use emu6502_roms::dos::DOS_PROGRAMS;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use wasm_bindgen::Clamped;

/// Runs once when the module loads, so that a crash in here reaches the
/// browser's console with a message.
#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
}

fn error(message: impl ToString) -> JsError {
    JsError::new(&message.to_string())
}

/// The most ticks that one step may take. An instruction that repeats can have more rounds than
/// anyone would wait for.
const LONGEST_STEP: u64 = 20_000_000;

/// An address as a segment and how far into it, or `None` if it is too far from there.
fn address_in_segment(address: u32, segment: u16) -> Option<Address> {
    let offset = address.checked_sub(segment as u32 * 16)?;
    let offset = u16::try_from(offset).ok()?;
    Some(Address { segment, offset })
}

/// An instruction, ready to print.
#[derive(Serialize)]
struct Line {
    address: u32,
    segment: u16,
    #[serde(with = "serde_bytes")]
    bytes: Vec<u8>,
    text: String,
}

impl Line {
    fn at(pc: &Pc, at: Address) -> Self {
        let instruction = pc.instruction_at(at);
        let bytes = (0..instruction.length as u16).map(|offset| pc.peek(at.plus(offset).linear()));
        Self {
            address: at.linear(),
            segment: at.segment,
            bytes: bytes.collect(),
            text: instruction.to_string(),
        }
    }
}

/// An emulated PC with DOS.
#[wasm_bindgen(js_name = Pc)]
pub struct JsPc {
    it: Pc,
    debugger: Debugger,
    history: History,
}

#[wasm_bindgen(js_class = Pc)]
impl JsPc {
    /// A PC that has just been switched on, with no files and no program. Load one.
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)] // JavaScript only has constructors.
    pub fn new() -> Self {
        let mut it = Pc::default();
        // A page can press a key at any time.
        it.keyboard.is_live = true;
        Self {
            it,
            debugger: Debugger::default(),
            history: History::default(),
        }
    }

    /// A separate copy, exactly as this one is now, except that it can't go
    /// back to before now.
    #[wasm_bindgen(js_name = clone)]
    pub fn copy(&self) -> Self {
        let mut history = History::default();
        history.limit = self.history.limit;
        history.every = self.history.every;
        Self {
            it: self.it.clone(),
            debugger: self.debugger.clone(),
            history,
        }
    }

    /// The PC, to change something about it.
    fn touch(&mut self) -> &mut Pc {
        self.history.changed();
        &mut self.it
    }

    // Getting a program running

    /// Load the contents of a `.COM` or `.EXE` file and get ready to run it. The arguments are
    /// what someone would type after its name. The files stay as they are.
    ///
    /// Throws an `Error` that says why if it can't run here, such as a program for Windows.
    /// Nothing changes then.
    #[wasm_bindgen(unchecked_return_type = "{ start: number; segment: number; length: number }")]
    pub fn load(
        &mut self,
        name: &str,
        file: &[u8],
        arguments: Option<String>,
    ) -> Result<JsValue, JsError> {
        #[derive(Serialize)]
        struct LoadedState {
            start: u32,
            segment: u16,
            length: usize,
        }
        let arguments = arguments.unwrap_or_default();
        let loaded = self.it.load(file_name(name)?, file, &arguments);
        let loaded = loaded.map_err(error)?;
        self.debugger.calls.clear();
        self.debugger.goal = None;
        self.debugger.asked.clear();
        self.history.clear();
        Ok(to_js(&LoadedState {
            start: loaded.start.linear(),
            segment: loaded.start.segment,
            length: loaded.len,
        }))
    }

    /// The date and time at which the PC is switched on, such as `"1990-01-01T12:00:00"`. The
    /// next program that is loaded starts then.
    #[wasm_bindgen(getter, js_name = startsAt)]
    pub fn starts_at(&self) -> String {
        time_to_text(self.it.dos.started)
    }

    #[wasm_bindgen(setter, js_name = startsAt)]
    #[allow(missing_docs)] // The getter's description is the one shown.
    pub fn set_starts_at(&mut self, time: &str) -> Result<(), JsError> {
        let time = time_from_text(time)
            .ok_or_else(|| error("expected a time such as 1990-01-01T12:00:00, up to 2099"))?;
        self.touch().dos.started = time;
        Ok(())
    }

    /// The date and time in the PC.
    #[wasm_bindgen(getter)]
    pub fn now(&self) -> String {
        time_to_text(self.it.now())
    }

    /// How many ticks have run, which is `cpu.ticks` without the rest of the processor.
    #[wasm_bindgen(getter)]
    pub fn ticks(&self) -> f64 {
        self.it.cpu.ticks as f64
    }

    /// Why the program can't go on, or `null` while it can.
    #[wasm_bindgen(getter, unchecked_return_type = "Stopped | null")]
    pub fn stopped(&self) -> JsValue {
        debug::stop_to_js(self.it.stopped)
    }

    /// Everything the program printed through DOS or the BIOS.
    #[wasm_bindgen(getter)]
    pub fn printed(&self) -> String {
        text::on_screen(&self.it.printed.to_vec())
    }

    /// What the program asked of DOS and the BIOS lately, latest last.
    #[wasm_bindgen(getter, unchecked_return_type = "Asked[]")]
    pub fn asked(&self) -> JsValue {
        debug::asked_to_js(self.debugger.asked.iter())
    }

    /// The most of those to keep: 100, unless you change it.
    #[wasm_bindgen(getter, js_name = mostAsked)]
    pub fn most_asked(&self) -> usize {
        self.debugger.most_asked
    }

    #[wasm_bindgen(setter, js_name = mostAsked)]
    #[allow(missing_docs)]
    pub fn set_most_asked(&mut self, most: usize) {
        self.debugger.most_asked = most;
        while self.debugger.asked.len() > most {
            self.debugger.asked.pop_front();
        }
    }

    // Files

    /// Give programs a file, or replace the one with that name.
    #[wasm_bindgen(js_name = addFile)]
    pub fn add_file(&mut self, name: &str, contents: &[u8]) -> Result<(), JsError> {
        let name = file_name(name)?;
        self.touch().drive.add(name, contents);
        Ok(())
    }

    /// The files that programs can use, in the order they find them.
    #[wasm_bindgen(getter, unchecked_return_type = "DosFile[]")]
    pub fn files(&self) -> JsValue {
        #[derive(Serialize)]
        struct FileState {
            name: String,
            length: usize,
            modified: String,
            is_read_only: bool,
            is_changed: bool,
            is_given: bool,
        }
        let drive = &self.it.drive;
        let files = drive.files.iter().map(|file| FileState {
            name: file.name.to_string(),
            length: file.contents.len(),
            modified: time_to_text(file.modified),
            is_read_only: file.is_read_only,
            is_changed: file.is_changed,
            is_given: drive.given.contains(&file.name),
        });
        to_js(&files.collect::<Vec<_>>())
    }

    /// What is in a file, or `undefined` if there is none with that name.
    #[wasm_bindgen(js_name = readFile)]
    pub fn read_file(&self, name: &str) -> Option<Vec<u8>> {
        let file = self.it.drive.file(Name::parse(name)?)?;
        Some(file.contents.to_vec())
    }

    /// Delete a file, as a program would.
    #[wasm_bindgen(js_name = removeFile)]
    pub fn remove_file(&mut self, name: &str) -> Result<(), JsError> {
        let name = file_name(name)?;
        self.touch().drive.files.retain(|file| file.name != name);
        Ok(())
    }

    /// The names of the files you gave it that are gone, because a program deleted or renamed
    /// them.
    #[wasm_bindgen(getter, js_name = goneFiles)]
    pub fn gone_files(&self) -> Vec<String> {
        self.it.drive.gone().map(|name| name.to_string()).collect()
    }

    // Running

    /// Run one tick: an instruction, one round of one that repeats, or one thing that the program
    /// asked for.
    #[wasm_bindgen(unchecked_return_type = "RunResult")]
    pub fn tick(&mut self) -> JsValue {
        self.run(1)
    }

    /// Run for a number of ticks, stopping early at a breakpoint, at the end of a step, or if
    /// the program ends or can't go on. Always moves on from a breakpoint it is already at.
    #[wasm_bindgen(unchecked_return_type = "RunResult")]
    pub fn run(&mut self, cycles: u32) -> JsValue {
        self.go(cycles.into(), "arrived", "cycles")
    }

    /// Run one instruction, with all rounds of one that repeats, or do one thing that the program
    /// asked for.
    #[wasm_bindgen(js_name = stepInstruction, unchecked_return_type = "RunResult")]
    pub fn step_instruction(&mut self) -> JsValue {
        self.debugger.goal = Some(Goal::Instruction);
        let result = self.go(LONGEST_STEP, "instruction", "cycles");
        self.debugger.goal = None;
        result
    }

    /// Run until the card begins the next picture, or a breakpoint. There are about 70 a second.
    #[wasm_bindgen(js_name = runFrame, unchecked_return_type = "RunResult")]
    pub fn run_frame(&mut self) -> JsValue {
        self.debugger.goal = None;
        let (now, rate) = (self.it.cpu.ticks, self.it.ticks_per_second);
        let next = self.it.video.next_picture(now, rate);
        self.go(next - now, "frame", "frame")
    }

    /// Run one instruction, or a whole routine if it is a call.
    ///
    /// If that takes more than `cycles`, the result's `stop` is `"cycles"`.
    /// Call `run` to go on, or `forgetGoal` to give up.
    #[wasm_bindgen(js_name = stepOver, unchecked_return_type = "RunResult")]
    pub fn step_over(&mut self, cycles: u32) -> JsValue {
        self.debugger.goal = Some(self.debugger.over(&self.it));
        self.run(cycles)
    }

    /// Run to the end of the current routine, and pause after the call that
    /// led here. Returns `undefined`, and runs nothing, if there was no call.
    /// Like `stepOver`, it may need `run` to finish.
    #[wasm_bindgen(js_name = stepOut, unchecked_return_type = "RunResult | undefined")]
    pub fn step_out(&mut self, cycles: u32) -> JsValue {
        let Some(goal) = self.debugger.out() else {
            return JsValue::UNDEFINED;
        };
        self.debugger.goal = Some(goal);
        self.run(cycles)
    }

    /// Run until the instruction at an address is about to. Like `stepOver`,
    /// it may need `run` to finish.
    #[wasm_bindgen(js_name = runTo, unchecked_return_type = "RunResult")]
    pub fn run_to(&mut self, address: u32, cycles: u32) -> JsValue {
        self.debugger.goal = Some(Goal::Address(address));
        self.run(cycles)
    }

    fn go(&mut self, cycles: u64, finished: &'static str, limit: &'static str) -> JsValue {
        let ran = self.history.run(&mut self.debugger, &mut self.it, cycles);
        to_js(&RunResult::new(&self.it, ran, finished, limit))
    }

    // Going back

    /// Go back one instruction, or several, to exactly how things were then, with the files and
    /// what was printed. Returns how many it went back: fewer if it can't go that far, and 0 if
    /// it stayed.
    ///
    /// Keys pressed and changes made since then are forgotten. Breakpoints stay.
    pub fn back(&mut self, count: Option<u32>) -> u32 {
        let count = count.unwrap_or(1).into();
        self.history.back(&mut self.debugger, &mut self.it, count) as u32
    }

    /// Whether there is anything to go back to.
    #[wasm_bindgen(getter, js_name = canGoBack)]
    pub fn can_go_back(&self) -> bool {
        self.history.can_go_back(&self.it)
    }

    /// The most copies of the PC to keep for going back, 120 unless you change it. They share
    /// all memory that stayed the same. When there are more, the oldest go. With 0 it keeps none,
    /// and can't go back.
    #[wasm_bindgen(getter, js_name = mostCopies)]
    pub fn most_copies(&self) -> usize {
        self.history.limit
    }

    #[wasm_bindgen(setter, js_name = mostCopies)]
    #[allow(missing_docs)]
    pub fn set_most_copies(&mut self, most: usize) {
        self.history.limit = most;
        while self.history.copies.len() > most {
            self.history.copies.pop_front();
        }
        if most == 0 {
            self.history.clear();
        }
    }

    /// How many ticks to run from one copy to the next: 5 million unless you change it. It also
    /// makes one after each key and each change.
    #[wasm_bindgen(getter, js_name = cyclesPerCopy)]
    pub fn cycles_per_copy(&self) -> f64 {
        self.history.every as f64
    }

    #[wasm_bindgen(setter, js_name = cyclesPerCopy)]
    #[allow(missing_docs)]
    pub fn set_cycles_per_copy(&mut self, cycles: f64) {
        self.history.every = cycles as u64;
    }

    /// The value of `cpu.ticks` that each copy was made at, oldest first.
    #[wasm_bindgen(getter)]
    pub fn copies(&self) -> Vec<f64> {
        let ticks = |copy: &Moment| copy.pc.cpu.ticks as f64;
        self.history.copies.iter().map(ticks).collect()
    }

    /// Where a step that isn't finished will end, or `null`.
    #[wasm_bindgen(getter, unchecked_return_type = "Goal | null")]
    pub fn goal(&self) -> JsValue {
        debug::goal_to_js(self.debugger.goal)
    }

    /// Give up on a step that isn't finished.
    #[wasm_bindgen(js_name = forgetGoal)]
    pub fn forget_goal(&mut self) {
        self.debugger.goal = None;
    }

    /// The reasons to pause. Set it to a list of addresses, or of objects:
    ///
    /// `pc.breakpoints = [0x7520, { when: "asked", interrupt: 0x21, number: 0x3d }]`
    ///
    /// Reading gives a copy, so to change one, set the whole list again.
    #[wasm_bindgen(getter, unchecked_return_type = "Breakpoint[]")]
    pub fn breakpoints(&self) -> JsValue {
        debug::breakpoints_to_js(&self.debugger.breakpoints)
    }

    #[wasm_bindgen(setter)]
    #[allow(missing_docs)]
    pub fn set_breakpoints(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Iterable<NewBreakpoint | number>")] list: JsValue,
    ) -> Result<(), JsError> {
        self.debugger.breakpoints = debug::breakpoints_from_js(&list).map_err(error)?;
        Ok(())
    }

    /// The calls and interrupts that led here and haven't returned, latest
    /// last.
    #[wasm_bindgen(getter, unchecked_return_type = "Call[]")]
    pub fn calls(&self) -> JsValue {
        debug::calls_to_js(&self.debugger.calls)
    }

    #[wasm_bindgen(setter)]
    #[allow(missing_docs)]
    pub fn set_calls(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Call[]")] list: JsValue,
    ) -> Result<(), JsError> {
        self.debugger.calls = debug::calls_from_js(list).map_err(error)?;
        self.history.changed();
        Ok(())
    }

    // Looking at and changing every part

    /// Change anything, by the names the properties below use. Leave out what
    /// should stay as it is:
    ///
    /// `pc.change({ cpu: { eax: 5, flags: { carry: true } } })`
    ///
    /// Throws, and changes nothing, if a name or value makes no sense.
    pub fn change(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Changes<PcState>")] changes: &JsValue,
    ) -> Result<(), JsError> {
        change(self.touch(), changes).map_err(error)
    }

    fn part(&self, name: &str) -> JsValue {
        self.it.read(name).expect("every property is a part")
    }

    /// The processor.
    #[wasm_bindgen(getter, unchecked_return_type = "CpuState")]
    pub fn cpu(&self) -> JsValue {
        self.part("cpu")
    }

    /// The video card.
    #[wasm_bindgen(getter, unchecked_return_type = "VideoState")]
    pub fn video(&self) -> JsValue {
        self.part("video")
    }

    /// The timer, which interrupts the program again and again.
    #[wasm_bindgen(getter, unchecked_return_type = "TimerState")]
    pub fn timer(&self) -> JsValue {
        self.part("timer")
    }

    /// The chip that passes interrupts on to the processor.
    #[wasm_bindgen(getter, unchecked_return_type = "InterruptsState")]
    pub fn interrupts(&self) -> JsValue {
        self.part("interrupts")
    }

    /// The keyboard. While `is_live` is false, a program that waits for a key stops running,
    /// and the result's `stop` is `"waiting"`.
    #[wasm_bindgen(getter, unchecked_return_type = "KeyboardState")]
    pub fn keyboard(&self) -> JsValue {
        self.part("keyboard")
    }

    // The processor

    /// A register or a flag by the name that programmers use, such as `"ax"`, `"bl"`, `"esi"`,
    /// `"ds"`, `"ip"` or `"zf"`. Flags are 0 or 1.
    pub fn register(&self, name: &str) -> Result<u32, JsError> {
        let subject = debug::subject(name).map_err(error)?;
        Ok(subject.value(&self.it))
    }

    /// Change one of those, and leave the rest of its register.
    #[wasm_bindgen(js_name = setRegister)]
    pub fn set_register(&mut self, name: &str, value: u32) -> Result<(), JsError> {
        let subject = debug::subject(name).map_err(error)?;
        let highest = debug::highest(subject);
        if value > highest {
            return Err(error(format!("{subject} can't be more than {highest}")));
        }
        subject.set(self.touch(), value);
        Ok(())
    }

    /// Carry on from an address. Programs name one by a segment and how far into it, so give the
    /// segment too if it isn't the one that is running.
    #[wasm_bindgen(js_name = jumpTo)]
    pub fn jump_to(&mut self, address: u32, segment: Option<u16>) -> Result<(), JsError> {
        let at = self
            .place(address, segment)
            .ok_or_else(|| error("there is no code past the first megabyte"))?;
        let pc = self.touch();
        pc.cpu.jump_to(at.segment, at.offset.into());
        pc.repeats = false;
        Ok(())
    }

    /// The address of the instruction about to begin, or `undefined` partway through one that
    /// repeats.
    #[wasm_bindgen(js_name = nextInstruction)]
    pub fn next_instruction(&self) -> Option<u32> {
        (!self.it.repeats).then(|| self.current_instruction())
    }

    /// The address of the instruction about to begin, or of the one that it is partway through.
    #[wasm_bindgen(js_name = currentInstruction)]
    pub fn current_instruction(&self) -> u32 {
        self.it.next_address().linear()
    }

    /// What the next instruction will do. Nothing changes.
    #[wasm_bindgen(js_name = lookAhead, unchecked_return_type = "Ahead")]
    pub fn look_ahead(&self) -> JsValue {
        debug::ahead_to_js(&self.it, self.it.look_ahead())
    }

    // Memory

    /// Look at a byte, in memory or on the video card. Never changes anything.
    pub fn peek(&self, address: u32) -> u8 {
        self.it.peek(address)
    }

    /// Look at several bytes.
    #[wasm_bindgen(js_name = peekRange)]
    pub fn peek_range(&self, address: u32, length: u32) -> Vec<u8> {
        (0..length.min(0x80_0000))
            .map(|offset| self.it.peek(address.wrapping_add(offset)))
            .collect()
    }

    /// Change a byte directly, without the side effects of a real write.
    pub fn poke(&mut self, address: u32, value: u8) {
        self.touch().poke(address, value);
    }

    /// Read as the processor would, side effects included.
    #[wasm_bindgen(js_name = busRead)]
    pub fn bus_read(&mut self, address: u32) -> u8 {
        self.touch().bus_read(address)
    }

    /// Write as the processor would, side effects included.
    #[wasm_bindgen(js_name = busWrite)]
    pub fn bus_write(&mut self, address: u32, value: u8) {
        self.touch().bus_write(address, value);
    }

    /// Read a port as a program does, side effects included.
    pub fn input(&mut self, port: u16) -> u8 {
        self.touch().input(port)
    }

    /// Write to a port as a program does.
    pub fn output(&mut self, port: u16, value: u8) {
        self.touch().output(port, value);
    }

    /// The named areas of memory. Those that DOS gave out follow the program as it asks for more.
    #[wasm_bindgen(unchecked_return_type = "Region[]")]
    pub fn regions(&self) -> JsValue {
        #[derive(Serialize)]
        struct Area {
            name: &'static str,
            start: u32,
            end: u32,
        }
        let areas = self.it.regions().into_iter().map(|region| Area {
            name: region.name,
            start: region.start,
            end: region.end,
        });
        to_js(&areas.collect::<Vec<_>>())
    }

    /// Read `count` instructions starting at an address. Jumps name their targets by how far into
    /// the segment they are. That is the one that runs now if it reaches the address, unless you
    /// give another.
    #[wasm_bindgen(unchecked_return_type = "Line[]")]
    pub fn disassemble(&self, address: u32, count: u32, segment: Option<u16>) -> JsValue {
        let mut next = self.place(address, segment);
        let lines = (0..count.min(0x1_0000)).map_while(|_| {
            let line = Line::at(&self.it, next?);
            next = address_in_segment(line.address + line.bytes.len() as u32, line.segment);
            Some(line)
        });
        to_js(&lines.collect::<Vec<_>>())
    }

    /// The code around an address: up to `before` instructions that end where it starts, and up to
    /// `after` from there on, all in one segment. Nothing in memory says where an instruction
    /// starts, so what comes before is a guess. `known` are addresses where one does, such as those
    /// that have run, and each of them starts a line. Bytes that fit into no instruction come as a
    /// line whose `is_code` is false.
    #[wasm_bindgen(js_name = codeAround, unchecked_return_type = "CodeLine[]")]
    pub fn code_around(
        &self,
        address: u32,
        before: u32,
        after: u32,
        segment: Option<u16>,
        known: Option<Vec<u32>>,
    ) -> JsValue {
        #[derive(Serialize)]
        struct CodeLine {
            address: u32,
            segment: u16,
            #[serde(with = "serde_bytes")]
            bytes: Vec<u8>,
            text: String,
            is_code: bool,
            /// Where it goes on, or can, if it names that.
            target: Option<u32>,
            target_segment: Option<u16>,
        }
        let Some(at) = self.place(address, segment) else {
            return js_sys::Array::new().into();
        };
        let known = known.unwrap_or_default().into_iter();
        let known: Vec<_> = known
            .filter_map(|known| address_in_segment(known, at.segment))
            .collect();
        let most = |count: u32| count.min(0x1_0000) as usize;
        let rows = self.it.code_around(at, most(before), most(after), &known);
        let lines = rows.into_iter().map(|row| {
            let mut line = Line::at(&self.it, row.address);
            let instruction = self.it.instruction_at(row.address);
            // With a 32-bit offset it can name a place past the end of the segment, which fails.
            let jump = instruction
                .jump_target(at.segment)
                .filter(|&(_, offset)| row.is_code && offset <= 0xFFFF);
            if !row.is_code {
                line.bytes.truncate(row.length as usize);
                line.text = String::new();
            }
            CodeLine {
                address: line.address,
                segment: line.segment,
                bytes: line.bytes,
                text: line.text,
                is_code: row.is_code,
                target: jump.map(|(segment, offset)| segment as u32 * 16 + offset),
                target_segment: jump.map(|(segment, _)| segment),
            }
        });
        to_js(&lines.collect::<Vec<_>>())
    }

    /// The program's latest instructions, up to 64 of them, last one last. They are as they are in
    /// memory now, if the program has changed them since.
    #[wasm_bindgen(js_name = recentInstructions, unchecked_return_type = "Line[]")]
    pub fn recent_instructions(&self, count: usize) -> JsValue {
        let ran = self.debugger.ran.latest(count);
        let lines = ran.into_iter().map(|at| Line::at(&self.it, at));
        to_js(&lines.collect::<Vec<_>>())
    }

    /// An address as programs name it.
    fn place(&self, address: u32, segment: Option<u16>) -> Option<Address> {
        if let Some(segment) = segment {
            return address_in_segment(address, segment);
        }
        address_in_segment(address, self.it.cpu.cs())
            .or_else(|| address_in_segment(address, (address >> 4).min(0xFFFF) as u16))
    }

    // The sound. There is none yet, and these say so in the way of a machine without voices.

    /// The voices it plays with. None yet, as the PC's sound isn't emulated.
    #[wasm_bindgen(getter, unchecked_return_type = "SoundVoice[]")]
    pub fn voices(&self) -> JsValue {
        js_sys::Array::new().into()
    }

    /// How many samples to make for each second. Always 0 without voices.
    #[wasm_bindgen(getter, js_name = soundRate)]
    pub fn sound_rate(&self) -> u32 {
        0
    }

    #[wasm_bindgen(setter, js_name = soundRate)]
    #[allow(missing_docs)]
    pub fn set_sound_rate(&mut self, _rate: u32) {}

    /// Take the samples that are ready. There are none without voices.
    #[wasm_bindgen(js_name = takeSamples)]
    pub fn take_samples(&mut self) -> Vec<f32> {
        Vec::new()
    }

    /// Stop hearing one voice, or hear it again. Throws, as there are none yet.
    pub fn mute(&mut self, voice: usize, _muted: bool) -> Result<(), JsError> {
        Err(error(format!("there is no voice {voice}")))
    }

    /// Which voices nobody hears. Empty without voices.
    #[wasm_bindgen(getter, unchecked_return_type = "boolean[]")]
    pub fn muted(&self) -> JsValue {
        js_sys::Array::new().into()
    }

    // The picture

    /// How many dots wide the picture is now. Programs can change that.
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> usize {
        self.it.video.size().0
    }

    /// How many dots high the picture is now. A row that the card draws twice, to fill the
    /// screen, counts once.
    #[wasm_bindgen(getter)]
    pub fn height(&self) -> usize {
        self.it.video.size().1
    }

    /// How many ticks the PC runs in a second, which is its speed. Change it whenever you like:
    /// the time in the PC goes on from where it is.
    #[wasm_bindgen(getter, js_name = cyclesPerSecond)]
    pub fn cycles_per_second(&self) -> u32 {
        self.it.ticks_per_second as u32
    }

    #[wasm_bindgen(setter, js_name = cyclesPerSecond)]
    #[allow(missing_docs)]
    pub fn set_cycles_per_second(&mut self, cycles: u32) {
        self.touch().set_speed(cycles.into());
    }

    /// The picture, ready for `new ImageData(picture, width)`. A PC's is made from the card's
    /// memory all at once, so it is always whole.
    #[wasm_bindgen(js_name = wholePicture)]
    pub fn whole_picture(&self) -> Clamped<Vec<u8>> {
        let picture = self.it.picture();
        let colors: Vec<[u8; 4]> = picture
            .colors
            .iter()
            .map(|&[red, green, blue]| [red, green, blue, 255])
            .collect();
        let dots = picture.dots.iter();
        let mut bytes = Vec::with_capacity(picture.dots.len() * 4);
        bytes.extend(dots.flat_map(|&dot| colors[dot as usize]));
        Clamped(bytes)
    }

    /// The same. On the other machines this is the picture so far.
    #[wasm_bindgen(js_name = livePicture)]
    pub fn live_picture(&self) -> Clamped<Vec<u8>> {
        self.whole_picture()
    }

    /// Always `null`, as the picture isn't drawn dot by dot.
    #[wasm_bindgen(unchecked_return_type = "{ x: number; y: number } | null")]
    pub fn beam(&self) -> JsValue {
        JsValue::NULL
    }

    /// The text on the screen, a line for each row, or `undefined` while it shows graphics.
    pub fn text(&self) -> Option<Vec<String>> {
        self.it.video.text()
    }

    /// Hardware that isn't emulated and that the program has tried to use, with its ports.
    #[wasm_bindgen(js_name = missingHardware)]
    pub fn missing_hardware(&self) -> Vec<String> {
        self.it.missing_hardware()
    }

    // Keys

    /// Push a key down. It stays down until released. Press it again while it is down to have it
    /// repeat.
    pub fn press(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "KeyName")] key: &str,
    ) -> Result<(), JsError> {
        let key = state::key(key).map_err(error)?;
        self.touch().press(key);
        Ok(())
    }

    /// Let a key go.
    pub fn release(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "KeyName")] key: &str,
    ) -> Result<(), JsError> {
        let key = state::key(key).map_err(error)?;
        self.touch().release(key);
        Ok(())
    }

    /// Let every key go.
    #[wasm_bindgen(js_name = releaseAllKeys)]
    pub fn release_all_keys(&mut self) {
        let pc = self.touch();
        for key in pc.keyboard.held.clone() {
            pc.release(key);
        }
    }

    /// Type text for programs to read, without pressing keys. A program that listens to the keys
    /// themselves, as most games do, doesn't notice.
    #[wasm_bindgen(js_name = typeText)]
    pub fn type_text(&mut self, text: &str) {
        let bytes: Vec<u8> = text.chars().filter_map(text::byte).collect();
        self.touch().type_text(&bytes);
    }
}

fn file_name(name: &str) -> Result<Name, JsError> {
    Name::parse(name).ok_or_else(|| {
        error(format!(
            "DOS can't have a file called \"{name}\". Names have up to 8 letters, and up to 3 after a dot"
        ))
    })
}

fn time_to_text(time: DateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        time.year, time.month, time.day, time.hour, time.minute, time.second
    )
}

fn time_from_text(text: &str) -> Option<DateTime> {
    let (date, time) = text.split_once('T')?;
    let numbers = |text: &str, sign| -> Option<Vec<u16>> {
        text.split(sign).map(|it| it.parse().ok()).collect()
    };
    let (date, time) = (numbers(date, '-')?, numbers(time, ':')?);
    let (&[year, month, day], &[hour, minute, second]) = (&date[..], &time[..]) else {
        return None;
    };
    let small = |number: u16| u8::try_from(number).ok();
    DateTime::midnight(year, small(month)?, small(day)?)?.at(
        small(hour)?,
        small(minute)?,
        small(second)?,
        0,
    )
}

/// A file's name as DOS has it, or `undefined` if DOS can't have a file with that name.
#[wasm_bindgen(js_name = dosName)]
pub fn dos_name(name: &str) -> Option<String> {
    Name::parse(name).map(|name| name.to_string())
}

/// Whether a file is an `.EXE` with a 32-bit program in it, as most large games from 1993 on are.
/// A PC loads those, but they stop when they switch the processor to protected mode, which isn't
/// emulated yet.
#[wasm_bindgen(js_name = is32Bit)]
pub fn is_32_bit(file: &[u8]) -> bool {
    emu6502_pc::is_32_bit(file)
}

/// Every key's name.
#[wasm_bindgen(js_name = keyNames, unchecked_return_type = "KeyName[]")]
pub fn key_names() -> Vec<String> {
    Key::ALL.iter().map(|key| key.name().into()).collect()
}

/// The key that types a character, and whether to hold shift. `undefined` if
/// the PC has no such key.
#[wasm_bindgen(js_name = keyForCharacter, unchecked_return_type = "{ key: KeyName; shift: boolean } | undefined")]
pub fn key_for_character(character: &str) -> JsValue {
    #[derive(Serialize)]
    struct Typing {
        key: &'static str,
        shift: bool,
    }
    let found = character.chars().next().and_then(Key::for_char);
    found.map_or(JsValue::UNDEFINED, |(key, shift)| {
        to_js(&Typing {
            key: key.name(),
            shift,
        })
    })
}

/// Read a condition for a breakpoint, such as `ax = 5`, `zf = 1` or `word 0742:0200 > 10`.
/// Numbers are hexadecimal. Throws an `Error` that says what is wrong with it.
#[wasm_bindgen(js_name = parseCondition, unchecked_return_type = "Condition")]
pub fn parse_condition(
    text: &str,
    #[wasm_bindgen(unchecked_param_type = "{ name: string; address: number }[] | undefined")]
    names: JsValue,
) -> Result<JsValue, JsError> {
    #[derive(Deserialize)]
    struct Label {
        address: u32,
        name: String,
    }
    let names: Vec<Label> = if names.is_undefined() {
        Vec::new()
    } else {
        serde_wasm_bindgen::from_value(names).map_err(error)?
    };
    let find = |wanted: &str| {
        let mut names = names.iter();
        let found = names.find(|label| label.name.eq_ignore_ascii_case(wanted));
        let found = found.map(|label| label.address);
        found.or_else(|| debug::address_in(wanted))
    };
    let condition = Condition::parse(text, find).map_err(error)?;
    Ok(debug::condition_to_js(condition))
}

/// What a breakpoint for requests waits for, in words: `DOS 3D (open a file)`. Leave out the
/// number for everything asked with an interrupt, and the interrupt too for everything.
#[wasm_bindgen(js_name = requestName)]
pub fn request_name(interrupt: Option<u8>, number: Option<u8>) -> String {
    emu6502_pc::Request::name_of_kind(interrupt, number)
}

/// The bundled DOS programs, ready to load.
#[wasm_bindgen(js_name = dosPrograms, unchecked_return_type = "DosProgram[]")]
pub fn dos_programs() -> JsValue {
    #[derive(Serialize)]
    struct Program {
        id: &'static str,
        name: &'static str,
        title: &'static str,
        description: &'static str,
        arguments: &'static str,
        #[serde(with = "serde_bytes")]
        file: &'static [u8],
    }
    let programs = DOS_PROGRAMS.iter().map(|program| Program {
        id: program.id,
        name: program.name,
        title: program.title,
        description: program.description,
        arguments: program.arguments,
        file: program.file,
    });
    to_js(&programs.collect::<Vec<_>>())
}
