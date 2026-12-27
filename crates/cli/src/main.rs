//! `emu6502`: run, trace, disassemble and debug 6502 programs.

mod debug;
mod format;
mod program;
mod run;

use std::error::Error;
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};

/// Run, trace, disassemble and debug 6502 programs.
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
        limits: Limits,
        /// Print the result as one JSON object
        #[arg(long)]
        json: bool,
    },
    /// Print each instruction, or each clock cycle, as it runs
    Trace {
        #[command(flatten)]
        program: ProgramArgs,
        #[command(flatten)]
        limits: Limits,
        /// Print every clock cycle instead of every instruction
        #[arg(long)]
        cycles: bool,
        /// Print one JSON object per line
        #[arg(long)]
        json: bool,
    },
    /// List a program as assembly
    Disasm {
        #[command(flatten)]
        program: ProgramArgs,
        /// Print one JSON object per line
        #[arg(long)]
        json: bool,
    },
    /// Step through a program and change things as it runs
    Debug {
        #[command(flatten)]
        program: ProgramArgs,
    },
}

#[derive(Args)]
struct ProgramArgs {
    /// The program. A .prg file says where to load itself; anything else is raw bytes
    file: PathBuf,
    /// Where to load the program [default: 0600, or the address in a .prg]
    #[arg(long, value_name = "ADDRESS", value_parser = program::parse_address)]
    load: Option<u16>,
    /// Where to start running [default: where it was loaded]
    #[arg(long, value_name = "ADDRESS", value_parser = program::parse_address)]
    start: Option<u16>,
}

#[derive(Args)]
struct Limits {
    /// Stop before running the instruction at this address
    #[arg(long, value_name = "ADDRESS", value_parser = program::parse_address)]
    until: Option<u16>,
    /// Stop after this many clock cycles
    #[arg(long, value_name = "COUNT", default_value_t = 100_000_000)]
    max_cycles: u64,
    /// Run BRK instructions instead of stopping at them
    #[arg(long)]
    run_brk: bool,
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
            limits,
            json,
        } => {
            let mut machine = program::load(&program)?.machine;
            run::run(&mut machine, &limits, json, &mut out)?;
        }
        Command::Trace {
            program,
            limits,
            cycles,
            json,
        } => {
            let mut machine = program::load(&program)?.machine;
            run::trace(&mut machine, &limits, cycles, json, &mut out)?;
        }
        Command::Disasm { program, json } => {
            run::disasm(&program::load(&program)?, json, &mut out)?;
        }
        Command::Debug { program } => {
            let machine = program::load(&program)?.machine;
            debug::Debugger::new(machine).run(io::stdin().lock(), &mut out)?;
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
