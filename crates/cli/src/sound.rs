//! `sound`.

use std::error::Error;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use emu6502_machine::Machine;

/// Run a machine for a while and save what it plays as a WAV file. `muted` has the
/// names of voices to leave out.
pub fn save(
    machine: &mut impl Machine,
    file: &Path,
    seconds: u32,
    rate: u32,
    muted: &[String],
) -> Result<(), Box<dyn Error>> {
    let muted = muted
        .iter()
        .map(|name| find_voice(machine, name))
        .collect::<Result<Vec<_>, _>>()?;
    // Nothing looks at what it touches, so don't spend time on noting it.
    machine.activity_mut().enabled = false;
    let sound = machine.sound_mut().ok_or("this machine has no sound")?;
    sound.enabled = true;
    sound.rate = rate;
    sound.limit = rate as usize;
    for voice in muted {
        sound.muted[voice] = true;
    }
    write_wav(machine, file, seconds, rate)
        .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
    if machine.cpu().is_jammed() {
        eprintln!("warning: the processor jammed");
    }
    Ok(())
}

/// What to call a voice on the command line, such as `pulse-1`.
fn short_name(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

fn find_voice(machine: &impl Machine, wanted: &str) -> Result<usize, String> {
    let names: Vec<_> = machine
        .voices()
        .iter()
        .map(|voice| short_name(voice.name))
        .collect();
    let found = names.iter().position(|name| *name == short_name(wanted));
    found.ok_or_else(|| {
        let names = names.join(", ");
        format!("there is no voice called '{wanted}'. It has {names}")
    })
}

/// A WAV file is a short header, then the samples just as they are.
fn write_wav(machine: &mut impl Machine, file: &Path, seconds: u32, rate: u32) -> io::Result<()> {
    const CHANNELS: u16 = 1;
    const BYTES: u16 = 2;
    let size = seconds * rate * BYTES as u32;
    let mut out = BufWriter::new(File::create(file)?);
    out.write_all(b"RIFF")?;
    out.write_all(&(size + 36).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?; // How long this part is
    out.write_all(&1u16.to_le_bytes())?; // Plain numbers, not packed
    out.write_all(&CHANNELS.to_le_bytes())?;
    out.write_all(&rate.to_le_bytes())?;
    out.write_all(&(rate * BYTES as u32).to_le_bytes())?; // Bytes a second
    out.write_all(&BYTES.to_le_bytes())?; // Bytes for each sample
    out.write_all(&(BYTES * 8).to_le_bytes())?; // And bits
    out.write_all(b"data")?;
    out.write_all(&size.to_le_bytes())?;
    for _ in 0..seconds {
        for sample in next_second(machine, rate) {
            out.write_all(&sample.to_le_bytes())?;
        }
    }
    out.flush()
}

/// Run until there is a second of samples, and take them.
fn next_second(machine: &mut impl Machine, rate: u32) -> Vec<i16> {
    let wanted = rate as usize;
    while machine.sound().is_some_and(|it| it.samples.len() < wanted) {
        machine.tick();
    }
    let sound = machine.sound_mut();
    sound.map_or_else(Vec::new, |sound| sound.samples.drain(..).collect())
}
