//! The emulated Commodore 64, for JavaScript.
//!
//! Everything Rust code can do with the library, JavaScript can do here. Each
//! chip is a property that gives a plain object with the same field names as
//! in Rust, and `change` puts values back:
//!
//! ```js
//! const c64 = new C64();
//! c64.loadProgram(programs()[0].file);
//! c64.runFrame();
//! c64.cpu.pc;                        // look
//! c64.change({ cpu: { a: 5 } });     // and touch
//! ```
//!
//! See the README next to this code for more.

mod debug;
mod state;
mod types;

use debug::{Filmed, RunResult};
use emu6502_c64::machine::cpu::{Instruction, NextAccess};
use emu6502_c64::machine::{ByteKind, CodeMap, Condition, Debugger, Goal, History, Moment};
use emu6502_c64::{Key, Machine, Roms, C64, CYCLES_PER_SECOND, HEIGHT, PALETTE, WIDTH};
use emu6502_roms::{open_roms, Computer, Controls, PROGRAMS};
use js_sys::{Reflect, Uint8Array};
use serde::{Deserialize, Serialize};
use state::{to_js, CycleState};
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

/// An emulated Commodore 64.
#[wasm_bindgen(js_name = C64)]
pub struct JsC64 {
    it: Filmed,
    debugger: Debugger,
    history: History<Filmed>,
}

#[wasm_bindgen(js_class = C64)]
impl JsC64 {
    /// A C64 that has just been switched on. It uses the bundled Open ROMs,
    /// except where you give it others. Pass `null` for one to leave it out.
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(unchecked_param_type = "Partial<RomFiles> | undefined")] roms: JsValue,
    ) -> Result<Self, JsError> {
        Ok(Self {
            it: Filmed {
                c64: C64::new(choose_roms(&roms)?),
                whole: vec![0; WIDTH * HEIGHT],
                last: None,
            },
            debugger: Debugger::default(),
            history: History::default(),
        })
    }

    /// A separate copy, exactly as this one is now, except that it can't go
    /// back to before now.
    #[wasm_bindgen(js_name = clone)]
    pub fn copy(&self) -> Self {
        let mut history = History::default();
        history.limit = self.history.limit;
        history.every = self.history.every;
        Self {
            it: Filmed {
                whole: self.it.whole.clone(),
                ..self.it.clone()
            },
            debugger: self.debugger.clone(),
            history,
        }
    }

    // Getting a program running

    /// Load the contents of a `.prg` file and get ready to run it. Returns the
    /// address it starts at. A bad file changes nothing.
    #[wasm_bindgen(js_name = loadProgram)]
    pub fn load_program(&mut self, prg: &[u8]) -> Result<u16, JsError> {
        // Loading lets the machine start up first. Try the file on a spare
        // one, so that a bad file doesn't get that far.
        C64::new(Roms::default()).load_program(prg).map_err(error)?;
        self.forget_past();
        if self.it.c64.roms.kernal.is_some() {
            self.wait_for_prompt();
        }
        let start = self.it.c64.load_program(prg).map_err(error)?;
        self.debugger.code = CodeMap::default();
        self.debugger.code.known.push(start);
        Ok(start)
    }

    /// Run until the C64 has started up and shows `READY.`, for at most 10
    /// seconds of its time. Returns whether it did.
    #[wasm_bindgen(js_name = waitForPrompt)]
    pub fn wait_for_prompt(&mut self) -> bool {
        self.forget_past();
        // It stops as a frame finishes, so the picture is a whole one.
        self.it.watch(C64::wait_for_prompt)
    }

    /// The machine is about to run without the debugger seeing it.
    fn forget_past(&mut self) {
        self.forget_calls();
        self.history.clear();
    }

    fn forget_calls(&mut self) {
        self.debugger.calls.clear();
        self.debugger.goal = None;
    }

    /// The C64, to change something about it.
    fn touch(&mut self) -> &mut C64 {
        self.history.changed();
        &mut self.it.c64
    }

    /// Press the reset button. Memory keeps its contents.
    pub fn reset(&mut self) {
        self.forget_calls();
        self.touch().reset();
    }

    // Running

    /// Run one clock cycle and say what happened on the bus.
    #[wasm_bindgen(unchecked_return_type = "BusCycle")]
    pub fn tick(&mut self) -> JsValue {
        self.history.run(&mut self.debugger, &mut self.it, 1);
        to_js(&self.it.last.as_ref().map(CycleState::from))
    }

    /// Run a number of clock cycles, stopping early at a breakpoint, at the
    /// end of a step, or if the processor locks up. Always moves on from a
    /// breakpoint it is already at.
    #[wasm_bindgen(unchecked_return_type = "RunResult")]
    pub fn run(&mut self, cycles: u32) -> JsValue {
        self.go(cycles, "arrived")
    }

    /// Run to the end of the current instruction, or for one whole instruction
    /// if between two. Servicing an interrupt counts as one.
    #[wasm_bindgen(js_name = stepInstruction, unchecked_return_type = "RunResult")]
    pub fn step_instruction(&mut self) -> JsValue {
        self.debugger.goal = Some(Goal::Instruction);
        // The limit is for a processor that other hardware keeps paused.
        let result = self.go(256, "instruction");
        self.debugger.goal = None;
        result
    }

    /// Run until the picture being drawn is finished, or a breakpoint.
    #[wasm_bindgen(js_name = runFrame, unchecked_return_type = "RunResult")]
    pub fn run_frame(&mut self) -> JsValue {
        self.debugger.goal = Some(Goal::Frame(self.it.c64.vic.frame));
        self.go(u32::MAX, "frame")
    }

    /// Run one instruction, or a whole routine if it is a call.
    ///
    /// If that takes more than `cycles`, the result's `stop` is `"cycles"`.
    /// Call `run` to go on, or `forgetGoal` to give up.
    #[wasm_bindgen(js_name = stepOver, unchecked_return_type = "RunResult")]
    pub fn step_over(&mut self, cycles: u32) -> JsValue {
        self.debugger.goal = Some(self.debugger.over(&self.it));
        self.go(cycles, "arrived")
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
        self.go(cycles, "arrived")
    }

    /// Run until the instruction at an address is about to. Like `stepOver`,
    /// it may need `run` to finish.
    #[wasm_bindgen(js_name = runTo, unchecked_return_type = "RunResult")]
    pub fn run_to(&mut self, address: u16, cycles: u32) -> JsValue {
        self.debugger.goal = Some(Goal::Address(address));
        self.go(cycles, "arrived")
    }

    fn go(&mut self, cycles: u32, finished: &'static str) -> JsValue {
        let ran = self
            .history
            .run(&mut self.debugger, &mut self.it, cycles.into());
        to_js(&RunResult::new(ran, finished))
    }

    // Going back

    /// Go back one instruction, or several, to exactly how things were then.
    /// Partway through an instruction, its own start is the first. Returns how
    /// many it went back: fewer if it can't go that far, and 0 if it stayed.
    ///
    /// Keys pressed and changes made since then are forgotten. Breakpoints and
    /// the counts of `reads`, `writes` and `fetches` stay as they are.
    pub fn back(&mut self, count: Option<u32>) -> u32 {
        let count = count.unwrap_or(1) as usize;
        let went = self.history.back(&mut self.debugger, &mut self.it, count);
        if went > 0 && self.it.whole.is_empty() {
            // No picture was finished on the way there, and only the part of
            // the last one below the beam is left.
            self.it.whole.clone_from(&self.it.c64.vic.picture);
        }
        went as u32
    }

    /// Whether there is anything to go back to.
    #[wasm_bindgen(getter, js_name = canGoBack)]
    pub fn can_go_back(&self) -> bool {
        self.history.can_go_back()
    }

    /// The most copies of the C64 to keep for going back, 120 unless you change
    /// it. Each takes about 0.2 MB. When there are more, the oldest go. With 0
    /// it keeps none, and can't go back.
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

    /// How many cycles to run from one copy to the next: a second's worth
    /// unless you change it. It also makes one after each key and each change.
    #[wasm_bindgen(getter, js_name = cyclesPerCopy)]
    pub fn cycles_per_copy(&self) -> f64 {
        self.history.every as f64
    }

    #[wasm_bindgen(setter, js_name = cyclesPerCopy)]
    #[allow(missing_docs)]
    pub fn set_cycles_per_copy(&mut self, cycles: f64) {
        self.history.every = cycles as u64;
    }

    /// The cycle count each copy was made at, oldest first.
    #[wasm_bindgen(getter)]
    pub fn copies(&self) -> Vec<f64> {
        let cycles = |copy: &Moment<Filmed>| copy.machine.c64.cpu.cycles as f64;
        self.history.copies.iter().map(cycles).collect()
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
    /// `c64.breakpoints = [0x1398, { address: 0xd020, when: "written" }]`
    ///
    /// Reading gives a copy, so to change one, set the whole list again.
    #[wasm_bindgen(getter, unchecked_return_type = "Breakpoint[]")]
    pub fn breakpoints(&self) -> JsValue {
        debug::breakpoints_to_js(&self.debugger.breakpoints)
    }

    #[wasm_bindgen(setter)]
    #[allow(missing_docs)] // The getter's description is the one shown.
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

    /// Work out which bytes are instructions, by following the program from
    /// `knownCode`, `ranCode` and where interrupts go. For each address: 0 for
    /// data, 1 where an instruction starts, and 2 for the rest of one.
    #[wasm_bindgen(js_name = findCode)]
    pub fn find_code(&mut self) -> Vec<u8> {
        self.debugger.code.find(&self.it);
        let number = |kind: &ByteKind| match kind {
            ByteKind::Data => 0,
            ByteKind::Start => 1,
            ByteKind::Rest => 2,
        };
        self.debugger.code.bytes.iter().map(number).collect()
    }

    /// Addresses you know to be code, such as a program's routines. Loading a
    /// program sets this to where it starts.
    #[wasm_bindgen(getter, js_name = knownCode)]
    pub fn known_code(&self) -> Vec<u16> {
        self.debugger.code.known.clone()
    }

    #[wasm_bindgen(setter, js_name = knownCode)]
    #[allow(missing_docs)]
    pub fn set_known_code(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Iterable<number>")] list: JsValue,
    ) -> Result<(), JsError> {
        self.debugger.code.known = debug::addresses_from_js(&list).map_err(error)?;
        Ok(())
    }

    /// Addresses you know to be data, such as a program's tables. They keep
    /// `findCode` from running on past a branch that is always taken. Loading a
    /// program empties it.
    #[wasm_bindgen(getter, js_name = knownData)]
    pub fn known_data(&self) -> Vec<u16> {
        self.debugger.code.known_data.clone()
    }

    #[wasm_bindgen(setter, js_name = knownData)]
    #[allow(missing_docs)]
    pub fn set_known_data(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Iterable<number>")] list: JsValue,
    ) -> Result<(), JsError> {
        self.debugger.code.known_data = debug::addresses_from_js(&list).map_err(error)?;
        Ok(())
    }

    /// Addresses where an instruction has run and is still there. Loading a
    /// program empties it.
    #[wasm_bindgen(getter, js_name = ranCode)]
    pub fn ran_code(&self) -> Vec<u16> {
        let ran = &self.debugger.code.ran;
        (0..=0xFFFF)
            .filter(|&at| ran[at as usize] == Some(self.it.c64.peek(at)))
            .collect()
    }

    #[wasm_bindgen(setter, js_name = ranCode)]
    #[allow(missing_docs)]
    pub fn set_ran_code(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Iterable<number>")] list: JsValue,
    ) -> Result<(), JsError> {
        let list = debug::addresses_from_js(&list).map_err(error)?;
        let ran = &mut self.debugger.code.ran;
        ran.fill(None);
        for at in list {
            ran[at as usize] = Some(self.it.c64.peek(at));
        }
        Ok(())
    }

    // Looking at and changing every part

    /// Change anything, by the names the properties below use. Leave out what
    /// should stay as it is:
    ///
    /// `c64.change({ cpu: { a: 5, flags: { carry: true } } })`
    ///
    /// Throws, and changes nothing, if a name or value makes no sense.
    pub fn change(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Changes<C64State>")] changes: &JsValue,
    ) -> Result<(), JsError> {
        state::change(self.touch(), changes).map_err(error)
    }

    fn part(&self, name: &str) -> JsValue {
        state::read(&self.it.c64, name).expect("every property is a part")
    }

    /// The processor.
    #[wasm_bindgen(getter, unchecked_return_type = "CpuState")]
    pub fn cpu(&self) -> JsValue {
        self.part("cpu")
    }

    /// A copy of all 65,536 bytes of memory, including those hidden behind
    /// ROMs and chips.
    #[wasm_bindgen(getter, unchecked_return_type = "Uint8Array")]
    pub fn ram(&self) -> JsValue {
        self.part("ram")
    }

    /// The color of each place on the screen.
    #[wasm_bindgen(getter, unchecked_return_type = "Uint8Array")]
    pub fn color_memory(&self) -> JsValue {
        self.part("color_memory")
    }

    /// The processor's own pins, which choose what it sees in memory.
    #[wasm_bindgen(getter, unchecked_return_type = "PortState")]
    pub fn port(&self) -> JsValue {
        self.part("port")
    }

    /// The video chip.
    #[wasm_bindgen(getter, unchecked_return_type = "VicState")]
    pub fn vic(&self) -> JsValue {
        self.part("vic")
    }

    /// The sound chip.
    #[wasm_bindgen(getter, unchecked_return_type = "SidState")]
    pub fn sid(&self) -> JsValue {
        self.part("sid")
    }

    /// The first timer chip, which also reads the keyboard and joysticks.
    #[wasm_bindgen(getter, unchecked_return_type = "CiaState")]
    pub fn cia1(&self) -> JsValue {
        self.part("cia1")
    }

    /// The second timer chip.
    #[wasm_bindgen(getter, unchecked_return_type = "CiaState")]
    pub fn cia2(&self) -> JsValue {
        self.part("cia2")
    }

    /// Which keys are down.
    #[wasm_bindgen(getter, unchecked_return_type = "KeyboardState")]
    pub fn keyboard(&self) -> JsValue {
        self.part("keyboard")
    }

    /// The joystick in port 1. It shares wires with the keyboard.
    #[wasm_bindgen(getter, unchecked_return_type = "JoystickState")]
    pub fn joystick1(&self) -> JsValue {
        self.part("joystick1")
    }

    /// The joystick in port 2, which most games use.
    #[wasm_bindgen(getter, unchecked_return_type = "JoystickState")]
    pub fn joystick2(&self) -> JsValue {
        self.part("joystick2")
    }

    /// The system software.
    #[wasm_bindgen(getter, unchecked_return_type = "RomFiles")]
    pub fn roms(&self) -> JsValue {
        self.part("roms")
    }

    /// What the program has tried to use that isn't emulated yet.
    #[wasm_bindgen(getter, unchecked_return_type = "UnsupportedState")]
    pub fn unsupported(&self) -> JsValue {
        self.part("unsupported")
    }

    /// What the processor has been touching. This copies a lot; for just a
    /// piece of it, use `reads`, `writes`, `fetches` or `recentCycles`.
    #[wasm_bindgen(getter, unchecked_return_type = "ActivityState")]
    pub fn activity(&self) -> JsValue {
        self.part("activity")
    }

    // The processor

    /// Drop whatever is in progress and carry on from an address. Also frees
    /// a processor that has locked up.
    #[wasm_bindgen(js_name = jumpTo)]
    pub fn jump_to(&mut self, address: u16) {
        self.touch().cpu.jump_to(address);
    }

    /// The address of the instruction about to begin, or `undefined` in the
    /// middle of one.
    #[wasm_bindgen(js_name = nextInstruction)]
    pub fn next_instruction(&self) -> Option<u16> {
        self.it.c64.cpu.next_instruction()
    }

    /// Where the instruction in progress began, or the one about to begin.
    /// `cpu.pc` has already moved on partway through one.
    ///
    /// It is found in the recent cycles, so it needs activity recording on.
    #[wasm_bindgen(js_name = currentInstruction)]
    pub fn current_instruction(&self) -> u16 {
        self.it.c64.current_instruction()
    }

    /// What the next cycle will do on the bus.
    #[wasm_bindgen(js_name = nextAccess, unchecked_return_type = "NextAccess")]
    pub fn next_access(&self) -> JsValue {
        #[derive(Serialize)]
        struct Next {
            address: u16,
            write: Option<u8>,
        }
        let NextAccess { address, write } = self.it.c64.cpu.next_access();
        to_js(&Next { address, write })
    }

    /// The latest bus cycles, oldest first.
    #[wasm_bindgen(js_name = recentCycles, unchecked_return_type = "BusCycle[]")]
    pub fn recent_cycles(&self, count: usize) -> JsValue {
        let recent = &self.it.c64.activity.recent;
        let skip = recent.len().saturating_sub(count);
        let cycles: Vec<CycleState> = recent.iter().skip(skip).map(CycleState::from).collect();
        to_js(&cycles)
    }

    // Memory

    /// Look at a byte as the processor sees it. Never changes anything.
    pub fn peek(&self, address: u16) -> u8 {
        self.it.c64.peek(address)
    }

    /// Look at several bytes, wrapping at the end of memory.
    #[wasm_bindgen(js_name = peekRange)]
    pub fn peek_range(&self, address: u16, length: u32) -> Vec<u8> {
        (0..length.min(0x10000))
            .map(|offset| self.it.c64.peek(address.wrapping_add(offset as u16)))
            .collect()
    }

    /// Change a byte directly, without the side effects of a real write.
    pub fn poke(&mut self, address: u16, value: u8) {
        self.touch().poke(address, value);
    }

    /// Read as the processor would, side effects included.
    #[wasm_bindgen(js_name = busRead)]
    pub fn bus_read(&mut self, address: u16) -> u8 {
        self.touch().bus_read(address)
    }

    /// Write as the processor would, side effects included.
    #[wasm_bindgen(js_name = busWrite)]
    pub fn bus_write(&mut self, address: u16, value: u8) {
        self.touch().bus_write(address, value);
    }

    /// Write straight into RAM, whatever is showing in front of it.
    #[wasm_bindgen(js_name = writeRam)]
    pub fn write_ram(&mut self, address: u16, bytes: &[u8]) -> Result<(), JsError> {
        let start = address as usize;
        let room = self.touch().ram.get_mut(start..start + bytes.len());
        room.ok_or_else(|| error("that would run past the end of memory at $FFFF"))?
            .copy_from_slice(bytes);
        Ok(())
    }

    /// The named areas of memory, as the processor sees them now.
    #[wasm_bindgen(unchecked_return_type = "Region[]")]
    pub fn regions(&self) -> JsValue {
        #[derive(Serialize)]
        struct Area {
            name: &'static str,
            start: u16,
            end: u16,
        }
        let areas = self.it.c64.regions().iter().map(|region| Area {
            name: region.name,
            start: region.start,
            end: region.end,
        });
        to_js(&areas.collect::<Vec<_>>())
    }

    /// Read `count` instructions starting at an address.
    #[wasm_bindgen(unchecked_return_type = "Line[]")]
    pub fn disassemble(&self, address: u16, count: u32) -> JsValue {
        let mut next = address;
        let lines = (0..count.min(0x10000)).map(|_| {
            let instruction = self.it.c64.disassemble(next);
            next = instruction.next_address();
            Line::from(instruction)
        });
        to_js(&lines.collect::<Vec<_>>())
    }

    /// The latest instructions that finished, last one last. They are as they
    /// were when they ran, even if memory has changed since.
    ///
    /// They are found in the recent cycles, so this needs activity recording
    /// on, and goes back no further than those do.
    #[wasm_bindgen(js_name = recentInstructions, unchecked_return_type = "Line[]")]
    pub fn recent_instructions(&self, count: usize) -> JsValue {
        let recent = self.it.c64.recent_instructions(count);
        to_js(&recent.into_iter().map(Line::from).collect::<Vec<_>>())
    }

    /// How often each address was read, not counting the start of
    /// instructions.
    pub fn reads(&self) -> Vec<u32> {
        self.it.c64.activity.reads.clone()
    }

    /// How often each address was written.
    pub fn writes(&self) -> Vec<u32> {
        self.it.c64.activity.writes.clone()
    }

    /// How often an instruction started at each address.
    pub fn fetches(&self) -> Vec<u32> {
        self.it.c64.activity.fetches.clone()
    }

    /// Set those three to zero. The recent cycles stay.
    #[wasm_bindgen(js_name = clearCounts)]
    pub fn clear_counts(&mut self) {
        let activity = &mut self.it.c64.activity;
        for counts in [
            &mut activity.reads,
            &mut activity.writes,
            &mut activity.fetches,
        ] {
            counts.fill(0);
        }
    }

    // The picture

    /// How many pixels wide the picture is.
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> usize {
        WIDTH
    }

    /// How many pixels high the picture is.
    #[wasm_bindgen(getter)]
    pub fn height(&self) -> usize {
        HEIGHT
    }

    /// How many clock cycles a real C64 runs in a second.
    #[wasm_bindgen(getter, js_name = cyclesPerSecond)]
    pub fn cycles_per_second(&self) -> u32 {
        CYCLES_PER_SECOND as u32
    }

    /// The last finished frame, ready for `new ImageData(picture, width)`.
    #[wasm_bindgen(js_name = wholePicture)]
    pub fn whole_picture(&self) -> Clamped<Vec<u8>> {
        in_color(&self.it.whole)
    }

    /// The picture as it is right now. Below the beam it still shows the
    /// frame before.
    #[wasm_bindgen(js_name = livePicture)]
    pub fn live_picture(&self) -> Clamped<Vec<u8>> {
        in_color(&self.it.c64.vic.picture)
    }

    /// Where the next 8 pixels will be drawn, or `null` while that is outside
    /// the picture.
    #[wasm_bindgen(unchecked_return_type = "{ x: number; y: number } | null")]
    pub fn beam(&self) -> JsValue {
        #[derive(Serialize)]
        struct Beam {
            x: usize,
            y: usize,
        }
        to_js(&self.it.c64.vic.beam().map(|(x, y)| Beam { x, y }))
    }

    /// The text on the screen: 25 rows of 40 characters.
    pub fn text(&self) -> Vec<String> {
        self.it.c64.text()
    }

    /// Names of the missing hardware the program has tried to use, for showing
    /// to people.
    #[wasm_bindgen(js_name = missingHardware)]
    pub fn missing_hardware(&self) -> Vec<String> {
        self.it.c64.unsupported.names().map(String::from).collect()
    }

    // Keys

    /// Push a key down. It stays down until released.
    pub fn press(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "KeyName")] key: &str,
    ) -> Result<(), JsError> {
        let key = state::key(key).map_err(error)?;
        self.touch().keyboard.press(key);
        Ok(())
    }

    /// Let a key go.
    pub fn release(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "KeyName")] key: &str,
    ) -> Result<(), JsError> {
        let key = state::key(key).map_err(error)?;
        self.touch().keyboard.release(key);
        Ok(())
    }

    /// Let every key go.
    #[wasm_bindgen(js_name = releaseAllKeys)]
    pub fn release_all_keys(&mut self) {
        self.touch().keyboard.release_all();
    }
}

/// The key that types a character, and whether to hold shift. `undefined` if
/// the C64 has no such key.
#[wasm_bindgen(js_name = keyForCharacter, unchecked_return_type = "{ key: KeyName; shift: boolean } | undefined")]
pub fn key_for_character(character: &str) -> JsValue {
    let Some((key, shift)) = character.chars().next().and_then(Key::for_char) else {
        return JsValue::UNDEFINED;
    };
    let result = js_sys::Object::new();
    for (name, value) in [
        ("key", state::key_name(key)),
        ("shift", JsValue::from_bool(shift)),
    ] {
        Reflect::set(&result, &name.into(), &value).expect("a new object can be changed");
    }
    result.into()
}

/// Read a condition for a breakpoint, such as `x = 5` or `lives < 2`. Numbers
/// are hexadecimal. Throws an `Error` that says what is wrong with it.
#[wasm_bindgen(js_name = parseCondition, unchecked_return_type = "Condition")]
pub fn parse_condition(
    text: &str,
    #[wasm_bindgen(unchecked_param_type = "Label[] | undefined")] names: JsValue,
) -> Result<JsValue, JsError> {
    #[derive(Deserialize)]
    struct Label {
        address: u16,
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
        found.map(|label| label.address)
    };
    let condition = Condition::parse(text, find).map_err(error)?;
    Ok(debug::condition_to_js(condition))
}

/// An instruction, ready to print.
#[derive(Serialize)]
struct Line {
    address: u16,
    #[serde(with = "serde_bytes")]
    bytes: Vec<u8>,
    text: String,
    undocumented: bool,
}

impl From<Instruction> for Line {
    fn from(instruction: Instruction) -> Self {
        Self {
            address: instruction.address,
            bytes: instruction.bytes().collect(),
            text: instruction.to_string(),
            undocumented: instruction.opcode.undocumented,
        }
    }
}

/// The bundled programs, ready to load.
#[wasm_bindgen(unchecked_return_type = "Program[]")]
pub fn programs() -> JsValue {
    #[derive(Serialize)]
    struct Label {
        address: u16,
        #[serde(skip_serializing_if = "Option::is_none")]
        bank: Option<u16>,
        name: &'static str,
        code: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        size: Option<u16>,
    }
    #[derive(Serialize)]
    struct Program {
        id: &'static str,
        name: &'static str,
        description: &'static str,
        computer: &'static str,
        #[serde(with = "serde_bytes")]
        file: &'static [u8],
        labels: Vec<Label>,
        suggestions: &'static [&'static str],
        controls: &'static str,
    }
    let labels = |program: &emu6502_roms::Program| {
        let labels = program.names().map(|it| Label {
            address: it.address,
            bank: it.bank,
            name: it.name,
            code: it.size.is_none(),
            size: it.size,
        });
        labels.collect()
    };
    let programs = PROGRAMS.iter().map(|program| Program {
        id: program.id,
        name: program.name,
        description: program.description,
        computer: match program.computer {
            Computer::C64 => "c64",
            Computer::Nes => "nes",
        },
        file: program.file,
        labels: labels(program),
        suggestions: program.suggestions,
        controls: match program.controls {
            Controls::Joystick => "joystick",
            Controls::Keyboard => "keyboard",
            Controls::Controller => "controller",
        },
    });
    to_js(&programs.collect::<Vec<_>>())
}

/// The red, green and blue of the C64's 16 colors, by their numbers.
#[wasm_bindgen(unchecked_return_type = "[number, number, number][]")]
pub fn palette() -> JsValue {
    to_js(&PALETTE)
}

/// The bundled ROMs, with the caller's in place of some.
fn choose_roms(files: &JsValue) -> Result<Roms, JsError> {
    let mut roms = open_roms();
    if files.is_undefined() || files.is_null() {
        return Ok(roms);
    }
    for (name, size, rom) in [
        ("kernal", 0x2000, &mut roms.kernal),
        ("basic", 0x2000, &mut roms.basic),
        ("characters", 0x1000, &mut roms.characters),
    ] {
        let file = Reflect::get(files, &name.into()).unwrap_or(JsValue::UNDEFINED);
        if file.is_undefined() {
            continue;
        }
        if file.is_null() {
            *rom = None;
            continue;
        }
        let bytes = Uint8Array::new(&file).to_vec();
        if bytes.len() != size {
            let actual = bytes.len();
            return Err(error(format!(
                "a {name} ROM has {size} bytes, not {actual}"
            )));
        }
        *rom = Some(bytes);
    }
    Ok(roms)
}

/// Color numbers as red, green, blue and opacity, which is what a canvas takes.
fn in_color(pixels: &[u8]) -> Clamped<Vec<u8>> {
    let colors = pixels.iter().flat_map(|&pixel| {
        let [red, green, blue] = PALETTE[pixel as usize & 0x0F];
        [red, green, blue, 0xFF]
    });
    Clamped(colors.collect())
}
