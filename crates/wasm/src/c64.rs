//! The Commodore 64.

use emu6502_c64::machine::cpu::NextAccess;
use emu6502_c64::machine::{ByteKind, CodeMap, Debugger, Goal, History, Moment};
use emu6502_c64::{Key, Machine, Roms, C64};
use emu6502_roms::open_roms;
use js_sys::{Reflect, Uint8Array};
use serde::Serialize;
use wasm_bindgen::prelude::*;
use wasm_bindgen::Clamped;

use crate::console::{Console, Filmed, Picture};
use crate::debug::{self, RunResult};
use crate::shared::shared_methods;
use crate::state::{self, to_js, AheadState, CycleState};
use crate::{error, Line};

#[derive(Serialize)]
struct RegisterState {
    reads: Option<u8>,
    stored: Option<u8>,
}

/// An emulated Commodore 64.
#[wasm_bindgen(js_name = C64)]
pub struct JsC64 {
    it: Filmed<C64>,
    debugger: Debugger,
    history: History<Filmed<C64>>,
}

shared_methods!(JsC64, C64, C64, "Changes<C64State>");

#[wasm_bindgen(js_class = C64)]
impl JsC64 {
    /// A C64 that has just been switched on. It uses the bundled Open ROMs,
    /// except where you give it others. Pass `null` for one to leave it out.
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(unchecked_param_type = "Partial<RomFiles> | undefined")] roms: JsValue,
    ) -> Result<Self, JsError> {
        Ok(Self {
            it: Filmed::new(C64::new(choose_roms(&roms)?)),
            debugger: Debugger::default(),
            history: History::default(),
        })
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
        if self.it.machine.roms.kernal.is_some() {
            self.wait_for_prompt();
        }
        let start = self.it.machine.load_program(prg).map_err(error)?;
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

    /// What it plays, for a script to take. Nothing is collected until
    /// `change({ sound: { enabled: true } })`.
    #[wasm_bindgen(getter, unchecked_return_type = "SoundState")]
    pub fn sound(&self) -> JsValue {
        self.part("sound")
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

    /// The register of a chip or of the processor's port at an address: what reading it gives, and what
    /// it was last told. `undefined` if the processor sees none there now.
    #[wasm_bindgen(js_name = registerAt, unchecked_return_type = "RegisterState | undefined")]
    pub fn register_at(&self, address: u16) -> JsValue {
        let register = self.it.machine.register_at(address);
        register.map_or(JsValue::UNDEFINED, |it| {
            to_js(&RegisterState {
                reads: it.reads,
                stored: it.stored,
            })
        })
    }

    /// Each time a sprite was shown in the picture as it is now, from top to bottom
    /// of what has been drawn and then of what is left of the one before.
    #[wasm_bindgen(js_name = spritesInPicture, unchecked_return_type = "SpriteShown[]")]
    pub fn sprites_in_picture(&self) -> JsValue {
        state::list_sprites(self.it.machine.vic.sprites_in_picture())
    }

    /// The sound chip.
    #[wasm_bindgen(getter, unchecked_return_type = "SidState")]
    pub fn sid(&self) -> JsValue {
        self.part("sid")
    }

    /// What each of the three voices is playing, or why nothing is heard from it, as the chip
    /// itself works it out.
    #[wasm_bindgen(getter, unchecked_return_type = "SidNoteState[]")]
    pub fn notes(&self) -> JsValue {
        state::sid_notes(&self.it.machine.sid)
    }

    /// Where the edge of the sound chip's filter is, in waves a second.
    #[wasm_bindgen(getter, js_name = filterEdge)]
    pub fn filter_edge(&self) -> u32 {
        self.it.machine.sid.filter_edge()
    }

    /// How much of a pure tone's strength gets through the sound chip's filter: 0 for
    /// nothing and 1 for all of it.
    #[wasm_bindgen(js_name = filterPasses)]
    pub fn filter_passes(&self, hertz: f32) -> f32 {
        self.it.machine.sid.filter_passes(hertz)
    }

    /// Where the instruction in progress is.
    #[wasm_bindgen(getter)]
    pub fn instruction(&self) -> u16 {
        self.it.machine.instruction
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

    /// Write straight into RAM, whatever is showing in front of it.
    #[wasm_bindgen(js_name = writeRam)]
    pub fn write_ram(&mut self, address: u16, bytes: &[u8]) -> Result<(), JsError> {
        let start = address as usize;
        let room = self.touch().ram.get_mut(start..start + bytes.len());
        room.ok_or_else(|| error("that would run past the end of memory at $FFFF"))?
            .copy_from_slice(bytes);
        Ok(())
    }

    /// The text on the screen: 25 rows of 40 characters, with spaces for those that show a bitmap.
    pub fn text(&self) -> Vec<String> {
        self.it.machine.text()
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
