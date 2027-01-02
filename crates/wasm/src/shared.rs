//! What both computers can do. A panel or a script that uses only this works
//! with either.
//!
//! `wasm-bindgen` can't export a trait or a type with a parameter, so this macro
//! writes the same methods out for each.

macro_rules! shared_methods {
    ($Class:ident, $Machine:ident, $name:ident, $changes:literal) => {
        #[wasm_bindgen(js_class = $name)]
        impl $Class {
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

            /// The machine is about to run without the debugger seeing it.
            fn forget_past(&mut self) {
                self.forget_calls();
                self.history.clear();
            }

            fn forget_calls(&mut self) {
                self.debugger.calls.clear();
                self.debugger.goal = None;
            }

            /// The machine, to change something about it.
            fn touch(&mut self) -> &mut $Machine {
                self.history.changed();
                &mut self.it.machine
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
                let result = self.go(emu6502_c64::machine::LONGEST_STEP, "instruction");
                self.debugger.goal = None;
                result
            }

            /// Run until the picture being drawn is finished, or a breakpoint.
            #[wasm_bindgen(js_name = runFrame, unchecked_return_type = "RunResult")]
            pub fn run_frame(&mut self) -> JsValue {
                self.debugger.goal = Some(Goal::Frame(self.it.frame()));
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

            // Lessons

            /// Look at the machine for someone's try at a step of a lesson, and say whether that is
            /// done. Call it as the step begins, and after everything you do to the machine.
            ///
            /// `find` gets a name from the program, and returns where that is, or `null`.
            pub fn judge(
                &self,
                attempt: &mut JsAttempt,
                #[wasm_bindgen(unchecked_param_type = "Now")] now: JsValue,
                #[wasm_bindgen(unchecked_param_type = "(name: string) => Spot | null | undefined")]
                find: &Function,
            ) -> Result<bool, JsValue> {
                attempt.look(&self.it, &self.debugger, now, find)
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
                if went > 0 && self.it.whole.pixels.is_empty() {
                    // No picture was finished on the way there, and only the part of
                    // the last one below the beam is left.
                    self.it.whole = Picture::of(&self.it.machine);
                }
                went as u32
            }

            /// Whether there is anything to go back to.
            #[wasm_bindgen(getter, js_name = canGoBack)]
            pub fn can_go_back(&self) -> bool {
                self.history.can_go_back()
            }

            /// The most copies of the machine to keep for going back, 120 unless you change
            /// it. Each takes about 0.2 MB on a C64, and 0.1 MB on an NES. When there are more, the oldest go. With 0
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
                let cycles =
                    |copy: &Moment<Filmed<$Machine>>| copy.machine.machine.cpu.cycles as f64;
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
            /// `machine.breakpoints = [0x1398, { address: 0xd020, when: "written" }]`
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
                #[wasm_bindgen(unchecked_param_type = "Iterable<NewBreakpoint | number>")]
                list: JsValue,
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
            /// `knownCode`, `knownPlaces`, `ranCode` and where interrupts go. For each address: 0 for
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

            /// The instructions that name an address, or any from `first` to `last`,
            /// lowest first. Leave both out for every one that names any address. This
            /// goes by what `findCode` found last.
            ///
            /// If an instruction adds X or Y, it is the address before adding that
            /// counts. This can't know what is used through a pointer. A breakpoint for
            /// when the byte is read or written catches that.
            #[wasm_bindgen(unchecked_return_type = "Use[]")]
            pub fn uses(&self, first: Option<u16>, last: Option<u16>) -> JsValue {
                let last = last.or(first).unwrap_or(0xFFFF);
                let first = first.unwrap_or(0);
                debug::uses_to_js(&self.debugger.code.uses(&self.it, first..=last))
            }

            /// Divide the routine that starts at an address into blocks of instructions, and
            /// say how they join: the one it starts with, then the rest, lowest first. At
            /// most `most` of them, or 1000. This goes by what `findCode` found last.
            ///
            /// Any address gets an answer. Use `routineAt` for where a routine starts.
            #[wasm_bindgen(unchecked_return_type = "Block[]")]
            pub fn blocks(&self, start: u16, most: Option<u32>) -> JsValue {
                let most = most.unwrap_or(1_000) as usize;
                debug::blocks_to_js(self.debugger.code.blocks(&self.it, start, most))
            }

            /// Where routines start, lowest first: every address in `knownCode`, whatever
            /// `findCode` found something calling, and code that nothing leads to.
            pub fn routines(&self) -> Vec<u16> {
                self.debugger.code.routines(&self.it)
            }

            /// Where the routine that an address is in starts. If no routine gets there,
            /// it is the address itself.
            #[wasm_bindgen(js_name = routineAt)]
            pub fn routine_at(&self, address: u16) -> u16 {
                self.debugger.code.routine_at(&self.it, address)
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

            /// Addresses you know to be code, but where no routine has to start, such as a
            /// line that someone named in the middle of one. Loading a program empties it.
            #[wasm_bindgen(getter, js_name = knownPlaces)]
            pub fn known_places(&self) -> Vec<u16> {
                self.debugger.code.known_places.clone()
            }

            #[wasm_bindgen(setter, js_name = knownPlaces)]
            #[allow(missing_docs)]
            pub fn set_known_places(
                &mut self,
                #[wasm_bindgen(unchecked_param_type = "Iterable<number>")] list: JsValue,
            ) -> Result<(), JsError> {
                self.debugger.code.known_places = debug::addresses_from_js(&list).map_err(error)?;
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
                    .filter(|&at| ran[at as usize] == Some(self.it.machine.peek(at)))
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
                    ran[at as usize] = Some(self.it.machine.peek(at));
                }
                Ok(())
            }

            // Looking at and changing every part

            /// Change anything, by the names the properties below use. Leave out what
            /// should stay as it is:
            ///
            /// `machine.change({ cpu: { a: 5, flags: { carry: true } } })`
            ///
            /// Throws, and changes nothing, if a name or value makes no sense.
            pub fn change(
                &mut self,
                #[wasm_bindgen(unchecked_param_type = $changes)] changes: &JsValue,
            ) -> Result<(), JsError> {
                state::change(self.touch(), changes).map_err(error)
            }

            fn part(&self, name: &str) -> JsValue {
                state::Parts::read(&self.it.machine, name).expect("every property is a part")
            }

            /// The processor.
            #[wasm_bindgen(getter, unchecked_return_type = "CpuState")]
            pub fn cpu(&self) -> JsValue {
                self.part("cpu")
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
                self.it.machine.cpu.next_instruction()
            }

            /// Where the instruction in progress began, or the one about to begin.
            /// `cpu.pc` has already moved on partway through one.
            ///
            /// It is found in the recent cycles, so it needs activity recording on.
            #[wasm_bindgen(js_name = currentInstruction)]
            pub fn current_instruction(&self) -> u16 {
                self.it.machine.current_instruction()
            }

            /// What the next cycle will do on the bus.
            #[wasm_bindgen(js_name = nextAccess, unchecked_return_type = "NextAccess")]
            pub fn next_access(&self) -> JsValue {
                #[derive(Serialize)]
                struct Next {
                    address: u16,
                    write: Option<u8>,
                }
                let NextAccess { address, write } = self.it.machine.cpu.next_access();
                to_js(&Next { address, write })
            }

            /// What the next instruction will do, with every cycle of it. Nothing
            /// changes. Partway through one, that is what is left of it.
            #[wasm_bindgen(js_name = lookAhead, unchecked_return_type = "Ahead")]
            pub fn look_ahead(&self) -> JsValue {
                to_js(&AheadState::from(self.it.machine.look_ahead()))
            }

            /// The latest bus cycles, oldest first.
            #[wasm_bindgen(js_name = recentCycles, unchecked_return_type = "BusCycle[]")]
            pub fn recent_cycles(&self, count: usize) -> JsValue {
                let recent = &self.it.machine.activity.recent;
                let skip = recent.len().saturating_sub(count);
                let cycles: Vec<CycleState> =
                    recent.iter().skip(skip).map(CycleState::from).collect();
                to_js(&cycles)
            }

            // Memory

            /// Look at a byte as the processor sees it. Never changes anything.
            pub fn peek(&self, address: u16) -> u8 {
                self.it.machine.peek(address)
            }

            /// Look at several bytes, wrapping at the end of memory.
            #[wasm_bindgen(js_name = peekRange)]
            pub fn peek_range(&self, address: u16, length: u32) -> Vec<u8> {
                (0..length.min(0x10000))
                    .map(|offset| self.it.machine.peek(address.wrapping_add(offset as u16)))
                    .collect()
            }

            /// The bank an address shows now, or `undefined` where there is only ever
            /// one thing. Only cartridges have banks.
            #[wasm_bindgen(js_name = bankAt)]
            pub fn bank_at(&self, address: u16) -> Option<u16> {
                self.it.machine.bank_at(address)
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

            /// The named areas of memory, as the processor sees them now.
            #[wasm_bindgen(unchecked_return_type = "Region[]")]
            pub fn regions(&self) -> JsValue {
                #[derive(Serialize)]
                struct Area {
                    name: &'static str,
                    start: u16,
                    end: u16,
                }
                let areas = self.it.machine.regions().iter().map(|region| Area {
                    name: region.name,
                    start: region.start,
                    end: region.end,
                });
                to_js(&areas.collect::<Vec<_>>())
            }

            /// The register of a chip at an address, or on a C64 of the processor's port: what
            /// reading it gives, and what it was last told. `undefined` if the processor sees none
            /// there now.
            #[wasm_bindgen(js_name = registerAt, unchecked_return_type = "RegisterState | undefined")]
            pub fn register_at(&self, address: u16) -> JsValue {
                #[derive(Serialize)]
                struct RegisterState {
                    reads: Option<u8>,
                    answers: u8,
                    stored: Option<u8>,
                }
                let register = self.it.machine.register_at(address);
                register.map_or(JsValue::UNDEFINED, |it| {
                    to_js(&RegisterState {
                        reads: it.reads,
                        answers: it.answers,
                        stored: it.stored,
                    })
                })
            }

            /// Read `count` instructions starting at an address.
            #[wasm_bindgen(unchecked_return_type = "Line[]")]
            pub fn disassemble(&self, address: u16, count: u32) -> JsValue {
                let mut next = address;
                let lines = (0..count.min(0x10000)).map(|_| {
                    let instruction = self.it.machine.disassemble(next);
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
                let recent = self.it.machine.recent_instructions(count);
                to_js(&recent.into_iter().map(Line::from).collect::<Vec<_>>())
            }

            /// How often each address was read, not counting the start of
            /// instructions.
            pub fn reads(&self) -> Vec<u32> {
                self.it.machine.activity.reads.clone()
            }

            /// How often each address was written.
            pub fn writes(&self) -> Vec<u32> {
                self.it.machine.activity.writes.clone()
            }

            /// How often an instruction started at each address.
            pub fn fetches(&self) -> Vec<u32> {
                self.it.machine.activity.fetches.clone()
            }

            /// Set those three to zero. The recent cycles stay.
            #[wasm_bindgen(js_name = clearCounts)]
            pub fn clear_counts(&mut self) {
                let activity = &mut self.it.machine.activity;
                for counts in [
                    &mut activity.reads,
                    &mut activity.writes,
                    &mut activity.fetches,
                ] {
                    counts.fill(0);
                }
            }

            // The sound

            /// The voices the machine plays with, in the order `mute` counts them.
            /// There are none on a machine whose sound isn't emulated.
            #[wasm_bindgen(getter, unchecked_return_type = "SoundVoice[]")]
            pub fn voices(&self) -> JsValue {
                #[derive(Serialize)]
                struct Named {
                    name: &'static str,
                    highest: u8,
                }
                let voices = self.it.voices().iter().map(|voice| Named {
                    name: voice.name,
                    highest: voice.highest,
                });
                to_js(&voices.collect::<Vec<_>>())
            }

            /// How many samples to make for each second of the machine's own time. It
            /// is 0 until you ask for some, and always 0 without voices.
            ///
            /// Give the rate your speakers play at. To play a machine at half speed,
            /// give twice that: everything then sounds an octave lower.
            #[wasm_bindgen(getter, js_name = soundRate)]
            pub fn sound_rate(&self) -> u32 {
                match self.it.sound() {
                    Some(sound) if sound.enabled => sound.rate,
                    _ => 0,
                }
            }

            // This and `mute` change the listener and not the machine, so going
            // back needs no new copy for them.
            #[allow(missing_docs)]
            #[wasm_bindgen(setter, js_name = soundRate)]
            pub fn set_sound_rate(&mut self, rate: u32) {
                if let Some(sound) = self.it.sound_mut() {
                    sound.enabled = rate > 0;
                    if rate > 0 {
                        sound.rate = rate;
                    }
                }
            }

            /// Take the samples that are ready, oldest first, each from -1 to 1. Take
            /// them often: only the latest `sound.limit` are kept.
            #[wasm_bindgen(js_name = takeSamples)]
            pub fn take_samples(&mut self) -> Vec<f32> {
                let Some(sound) = self.it.sound_mut() else {
                    return Vec::new();
                };
                let part = |sample| f32::from(sample) / 32_768.0;
                sound.samples.drain(..).map(part).collect()
            }

            /// Stop hearing one voice, or hear it again. The machine doesn't notice,
            /// and `sound.recent` still has the voice's wave.
            pub fn mute(&mut self, voice: usize, muted: bool) -> Result<(), JsError> {
                if voice >= self.it.voices().len() {
                    return Err(error(format!("there is no voice {voice}")));
                }
                if let Some(sound) = self.it.sound_mut() {
                    sound.muted[voice] = muted;
                }
                Ok(())
            }

            /// Which voices nobody hears, in the order of `voices`.
            #[wasm_bindgen(getter, unchecked_return_type = "boolean[]")]
            pub fn muted(&self) -> JsValue {
                let muted = self.it.sound().map_or(&[][..], |sound| &sound.muted);
                to_js(
                    &muted
                        .iter()
                        .take(self.it.voices().len())
                        .collect::<Vec<_>>(),
                )
            }

            /// The levels each voice will have if the program leaves the sound chip
            /// alone, for drawing their waves. There is a list for each voice, of
            /// `count` levels: the first as it is now, and the rest `apart` cycles after
            /// each other.
            ///
            /// The machine stays where it is. This works with sound off too, and while
            /// paused.
            #[wasm_bindgen(js_name = wavesAhead, unchecked_return_type = "Uint8Array[]")]
            pub fn waves_ahead(&self, apart: u32, count: usize) -> Vec<js_sys::Uint8Array> {
                let ahead = self.it.levels_ahead(apart, count);
                let wave = |voice| ahead.iter().map(|levels| levels[voice]).collect::<Vec<_>>();
                let voices = 0..self.it.voices().len();
                voices.map(|voice| wave(voice).as_slice().into()).collect()
            }

            // The picture

            /// How many pixels wide the picture is.
            #[wasm_bindgen(getter)]
            pub fn width(&self) -> usize {
                self.it.screen_size().0
            }

            /// How many pixels high the picture is.
            #[wasm_bindgen(getter)]
            pub fn height(&self) -> usize {
                self.it.screen_size().1
            }

            /// How many clock cycles the real machine runs in a second.
            #[wasm_bindgen(getter, js_name = cyclesPerSecond)]
            pub fn cycles_per_second(&self) -> u32 {
                <$Machine as Console>::CYCLES_PER_SECOND as u32
            }

            /// The last finished frame, ready for `new ImageData(picture, width)`.
            #[wasm_bindgen(js_name = wholePicture)]
            pub fn whole_picture(&self) -> Clamped<Vec<u8>> {
                self.it.whole.in_color(&self.it.machine)
            }

            /// The picture as it is right now. Below the beam it still shows the
            /// frame before.
            #[wasm_bindgen(js_name = livePicture)]
            pub fn live_picture(&self) -> Clamped<Vec<u8>> {
                Picture::of(&self.it.machine).in_color(&self.it.machine)
            }

            /// Where the next pixels will be drawn, or `null` while that is outside
            /// the picture.
            #[wasm_bindgen(unchecked_return_type = "{ x: number; y: number } | null")]
            pub fn beam(&self) -> JsValue {
                #[derive(Serialize)]
                struct Beam {
                    x: usize,
                    y: usize,
                }
                to_js(&self.it.machine.beam().map(|(x, y)| Beam { x, y }))
            }

            /// Names of the hardware that isn't emulated and that the program has tried to
            /// use. Nothing is left that could be, so this is always empty.
            #[wasm_bindgen(js_name = missingHardware)]
            pub fn missing_hardware(&self) -> Vec<String> {
                Vec::new()
            }
        }
    };
}

pub(crate) use shared_methods;
