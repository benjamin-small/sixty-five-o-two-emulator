//! `emu6502`: run, trace, disassemble and debug 6502 and DOS programs.

mod cartridge;
mod debug;
mod dos;
mod explain;
mod format;
mod program;
mod run;
mod screen;
mod sound;
mod video;
mod voices;

use std::error::Error;
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// Run, trace, disassemble and debug 6502 and DOS programs.
///
/// Addresses are hexadecimal. 0600, $0600 and 0x0600 all mean the same.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a program and show how it ended
    Run {
        #[command(flatten)]
        program: ProgramArgs,
        #[command(flatten)]
        machine: MachineArgs,
        #[command(flatten)]
        limits: Limits,
        #[command(flatten)]
        dos: dos::DosArgs,
        /// Print the result as one JSON object
        #[arg(long)]
        json: bool,
    },
    /// Print each instruction, or each clock cycle, as it runs
    Trace {
        #[command(flatten)]
        program: ProgramArgs,
        #[command(flatten)]
        machine: MachineArgs,
        #[command(flatten)]
        limits: Limits,
        /// Print every clock cycle instead of every instruction
        #[arg(long)]
        cycles: bool,
        /// Print only what a DOS program asks of DOS and the BIOS
        #[arg(long)]
        requests: bool,
        #[command(flatten)]
        dos: dos::DosArgs,
        /// Print one JSON object per line
        #[arg(long)]
        json: bool,
    },
    /// List a program as assembly
    Disasm {
        #[command(flatten)]
        program: ProgramArgs,
        /// List this bank of a .nes file, instead of what is in view at first
        #[arg(long, value_name = "NUMBER")]
        bank: Option<u16>,
        /// Print one JSON object per line
        #[arg(long)]
        json: bool,
    },
    /// Describe an NES cartridge: its chips, and what they show at first
    Cartridge {
        /// The .nes file
        file: PathBuf,
        /// Print the same facts as one JSON object
        #[arg(long)]
        json: bool,
    },
    /// Explain an instruction, a flag, a register, an address, or a word about them
    Explain {
        /// What to explain, such as lda, z, "zero page", interrupt or $D011
        #[arg(required = true, value_name = "NAME")]
        name: Vec<String>,
        /// The computer that an address is in
        #[arg(long, value_enum, default_value = "c64")]
        machine: MachineKind,
        /// Print the same facts as one JSON object
        #[arg(long)]
        json: bool,
    },
    /// Step through a program and change things as it runs
    Debug {
        #[command(flatten)]
        program: ProgramArgs,
        #[command(flatten)]
        machine: MachineArgs,
        /// How many copies of the machine to keep for going back. It makes one
        /// for each second of a C64's time. With 0, there is no going back
        #[arg(long, value_name = "COUNT", default_value_t = 120)]
        copies: usize,
        /// Use the names and comments in this file, such as one that the web page saved
        #[arg(long, value_name = "FILE")]
        names: Option<PathBuf>,
        #[command(flatten)]
        dos: dos::DosArgs,
    },
    /// Run a program and show its screen, as text or a picture
    Screen {
        #[command(flatten)]
        program: ProgramArgs,
        #[command(flatten)]
        roms: RomArgs,
        /// How many frames to run first on a C64 or an NES. A second has 50 on a C64 and 60 on
        /// an NES [default: 50]
        #[arg(long, value_name = "COUNT")]
        frames: Option<u64>,
        /// How many seconds of its time a DOS program runs first [default: 1]
        #[arg(long, value_name = "COUNT", conflicts_with = "frames",
              value_parser = parse_seconds)]
        seconds: Option<f64>,
        /// Keys to press on the way in a DOS program, and after how many seconds. This is
        /// Enter after one second, and two keys at once after two: 1:enter,2:left+space
        #[arg(long, value_name = "KEYS", value_delimiter = ',', value_parser = dos::parse_press)]
        keys: Vec<dos::Press>,
        /// Save the picture to this PNG file instead of printing the text. The NES has
        /// no text to print, so it needs this
        #[arg(long, value_name = "FILE")]
        png: Option<PathBuf>,
        #[command(flatten)]
        dos: dos::DosArgs,
    },
    /// Run a C64 or NES program and save what it plays as a WAV file
    Sound {
        #[command(flatten)]
        program: ProgramArgs,
        #[command(flatten)]
        roms: RomArgs,
        /// The file to save it in
        #[arg(long, value_name = "FILE")]
        wav: PathBuf,
        /// How many seconds of the machine's time to run
        #[arg(long, value_name = "COUNT", default_value_t = 10,
              value_parser = clap::value_parser!(u32).range(1..=3600))]
        seconds: u32,
        /// How many samples to save for each second
        #[arg(long, value_name = "COUNT", default_value_t = 48_000,
              value_parser = clap::value_parser!(u32).range(8_000..=192_000))]
        rate: u32,
        /// Voices to leave out: voice-1, voice-2 or voice-3 on a C64, and pulse-1,
        /// pulse-2, triangle, noise or recording on an NES. Put commas between several
        #[arg(long, value_name = "VOICES", value_delimiter = ',')]
        mute: Vec<String>,
    },
}

fn parse_seconds(text: &str) -> Result<f64, String> {
    let seconds = text.parse().ok();
    seconds
        .filter(|seconds| (0.0..=3600.0).contains(seconds))
        .ok_or("this has to be a number up to 3600".into())
}

#[derive(Args)]
struct ProgramArgs {
    /// The program. A .prg file says where to load itself, a .nes file is a whole
    /// cartridge, and a .com or .exe file runs on a PC with DOS; anything else is raw
    /// bytes
    file: PathBuf,
    /// Where to load the program [default: the address in a .prg, or 0600]
    #[arg(long, value_name = "ADDRESS", value_parser = program::parse_address)]
    load: Option<u16>,
    /// Where to start running [default: where it was loaded, or the SYS address of a C64 program]
    #[arg(long, value_name = "ADDRESS", value_parser = program::parse_address)]
    start: Option<u16>,
}

#[derive(Clone, Copy, ValueEnum)]
enum MachineKind {
    /// A processor and 64K of RAM
    Flat,
    /// A Commodore 64
    C64,
    /// A Nintendo Entertainment System
    Nes,
}

#[derive(Args)]
struct MachineArgs {
    /// The machine to run it on [default: an NES for a .nes file, or else flat]
    #[arg(long, value_enum)]
    machine: Option<MachineKind>,
    #[command(flatten)]
    roms: RomArgs,
}

/// The user's own C64 ROMs, to use in place of the bundled ones.
#[derive(Args)]
struct RomArgs {
    /// Use your own C64 KERNAL ROM. It usually needs its own BASIC ROM too
    #[arg(long, value_name = "FILE")]
    kernal: Option<PathBuf>,
    /// Use your own C64 BASIC ROM
    #[arg(long, value_name = "FILE")]
    basic: Option<PathBuf>,
    /// Use your own C64 character ROM
    #[arg(long, value_name = "FILE")]
    characters: Option<PathBuf>,
}

impl MachineArgs {
    /// The machine they chose, or the one the file is for.
    fn kind(&self, program: &ProgramArgs) -> MachineKind {
        self.machine.unwrap_or(if program::is_nes(&program.file) {
            MachineKind::Nes
        } else {
            MachineKind::Flat
        })
    }
}

impl RomArgs {
    fn any(&self) -> bool {
        self.kernal.is_some() || self.basic.is_some() || self.characters.is_some()
    }
}

#[derive(Args)]
struct Limits {
    /// Stop before running the instruction at this address
    #[arg(long, value_name = "ADDRESS")]
    until: Option<String>,
    /// Stop after this many clock cycles, or instructions on a PC [default: 100 million,
    /// or 1 billion on a PC]
    #[arg(long, value_name = "COUNT")]
    max_cycles: Option<u64>,
    /// Run BRK instructions instead of stopping at them
    #[arg(long)]
    run_brk: bool,
}

impl Limits {
    /// The address to stop at, on a 6502 machine.
    fn until(&self) -> Result<Option<u16>, String> {
        self.until
            .as_deref()
            .map(program::parse_address)
            .transpose()
    }
}

fn main() -> ExitCode {
    let out = io::BufWriter::new(io::stdout().lock());
    match dispatch(Cli::parse().command, out) {
        Ok(()) => ExitCode::SUCCESS,
        // Whatever was reading our output, such as `head`, has seen enough.
        Err(error) if is_broken_pipe(error.as_ref()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(command: Command, mut out: impl Write) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Run {
            program,
            machine,
            limits,
            dos,
            json,
        } => {
            if dos::is_dos(&program.file) {
                dos::check_options(&program, &machine, &limits)?;
                let mut session = dos::Session::start(&program.file, &dos, &limits)?;
                return dos::run(&mut session, json, &mut out);
            }
            dos.check_unused()?;
            let mut target = program::start(&program, &machine)?;
            run::run(&mut target, &limits, json, &mut out)?;
        }
        Command::Trace {
            program,
            machine,
            limits,
            cycles,
            requests,
            dos,
            json,
        } => {
            if dos::is_dos(&program.file) {
                dos::check_options(&program, &machine, &limits)?;
                if cycles {
                    return Err("a PC runs here by instruction, not by clock cycle".into());
                }
                let mut session = dos::Session::start(&program.file, &dos, &limits)?;
                return dos::trace(&mut session, requests, json, &mut out);
            }
            dos.check_unused()?;
            if requests {
                return Err("--requests is only for .com and .exe programs".into());
            }
            let mut target = program::start(&program, &machine)?;
            run::trace(&mut target, &limits, cycles, json, &mut out)?;
        }
        Command::Disasm {
            program,
            bank,
            json,
        } => {
            if dos::is_dos(&program.file) {
                if bank.is_some() {
                    return Err("only .nes files have banks".into());
                }
                dos::check_places(&program)?;
                dos::disasm(&program.file, json, &mut out)?;
                out.flush()?;
                return Ok(());
            }
            run::disasm(&program::list(&program, bank)?, json, &mut out)?;
        }
        Command::Cartridge { file, json } => {
            cartridge::describe(&program::cartridge(&file)?, json, &mut out)?;
        }
        Command::Explain {
            name,
            machine,
            json,
        } => {
            explain::explain(&name.join(" "), machine, json, &mut out)?;
        }
        Command::Debug {
            program,
            machine,
            copies,
            names,
            dos,
        } => {
            let input = io::stdin().lock();
            if dos::is_dos(&program.file) {
                if names.is_some() {
                    return Err("--names is only for 6502 programs".into());
                }
                dos::check_places(&program)?;
                dos::check_machine(&machine)?;
                let session = dos::Session::start_paused(&program.file, &dos)?;
                return dos::debug::Debugger::new(session, copies).run(input, &mut out);
            }
            dos.check_unused()?;
            let names = names.as_deref().map(program::read_notes).transpose()?;
            let names = names.unwrap_or_default();
            match machine.kind(&program) {
                MachineKind::Flat => {
                    let target = program::start_flat(&program, &machine)?;
                    debug::Debugger::new(target, copies, names).run(input, &mut out)?;
                }
                MachineKind::C64 => {
                    let target = program::start_c64(&program, &machine)?;
                    debug::Debugger::new(target, copies, names).run(input, &mut out)?;
                }
                MachineKind::Nes => {
                    let target = program::start_nes(&program, &machine)?;
                    debug::Debugger::new(target, copies, names).run(input, &mut out)?;
                }
            }
        }
        Command::Screen {
            program,
            roms,
            frames,
            seconds,
            keys,
            png,
            dos,
        } => {
            if let Some(file) = &png {
                program::check_not_replaced(&program.file, &roms, dos.input.as_deref(), file)?;
            }
            if dos::is_dos(&program.file) {
                dos::check_places(&program)?;
                if roms.any() || frames.is_some() {
                    return Err("a DOS program has no use for --frames or a C64's ROMs. \
                                --seconds says how long it runs"
                        .into());
                }
                let pc = dos::run_for(&program.file, &dos, seconds.unwrap_or(1.0), &keys)?;
                match png {
                    Some(file) => screen::save_picture(&pc.picture(), &file)?,
                    None => screen::print_pc(&pc, &mut out)?,
                }
                out.flush()?;
                return Ok(());
            }
            dos.check_unused()?;
            if seconds.is_some() || !keys.is_empty() {
                return Err("--seconds and --keys are only for DOS programs. \
                            --frames says how long others run"
                    .into());
            }
            let frames = frames.unwrap_or(50);
            if program::is_nes(&program.file) {
                let file = png.ok_or(
                    "an NES has no text to print. Save its picture with --png picture.png",
                )?;
                let mut nes = program::load_nes(&program)?;
                screen::run_nes(&mut nes, frames);
                screen::save(&nes, &file)?;
                out.flush()?;
                return Ok(());
            }
            let mut c64 = program::load_c64(&program, &roms)?;
            screen::run(&mut c64, frames);
            match png {
                Some(file) => screen::save(&c64, &file)?,
                None => screen::print(&c64, &mut out)?,
            }
        }
        Command::Sound {
            program,
            roms,
            wav,
            seconds,
            rate,
            mute,
        } => {
            dos::check_no_pc(&program.file, "sound")?;
            program::check_not_replaced(&program.file, &roms, None, &wav)?;
            if program::is_nes(&program.file) {
                let mut nes = program::load_nes(&program)?;
                sound::save(&mut nes, &wav, seconds, rate, &mute)?;
            } else {
                let mut c64 = program::load_c64(&program, &roms)?;
                sound::save(&mut c64, &wav, seconds, rate, &mute)?;
            }
        }
    }
    out.flush()?;
    Ok(())
}

fn is_broken_pipe(error: &(dyn Error + 'static)) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == ErrorKind::BrokenPipe)
}
