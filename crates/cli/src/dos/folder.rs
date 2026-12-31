//! A DOS program's files: copies of the ones in a folder, and what became of them.

use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use emu6502_pc::{Drive, File, Name};
use serde_json::{json, Value};

/// The most that a folder may have in its files together.
const MOST_BYTES: u64 = 64 << 20;
/// How many names to list before only counting the rest.
const MOST_NAMES: usize = 8;

/// What is known about the folder that a program works in.
#[derive(Default)]
pub struct Folder {
    /// What each file is called outside, where that may have small letters.
    names: Vec<(Name, String)>,
    /// Files that DOS can't have.
    left_out: Vec<String>,
    /// Links to files, which may be anywhere outside the folder.
    links: Vec<String>,
}

impl Folder {
    /// Copy the files in a folder to a drive.
    pub fn read(folder: &Path, drive: &mut Drive) -> Result<Self, Box<dyn Error>> {
        let problem = |path: &Path, error| format!("cannot read {}: {error}", path.display());
        let mut kept = Self::default();
        let mut files: Vec<(String, PathBuf, u64)> = Vec::new();
        for entry in fs::read_dir(folder).map_err(|error| problem(folder, error))? {
            let path = entry.map_err(|error| problem(folder, error))?.path();
            // This is about a link itself, and not about where it leads.
            let about = fs::symlink_metadata(&path).map_err(|error| problem(&path, error))?;
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if about.is_symlink() && !path.is_dir() {
                kept.links.push(name.into_owned());
            } else if about.is_file() {
                files.push((name.into_owned(), path.clone(), about.len()));
            }
        }
        files.sort();
        kept.links.sort();
        let mut wanted: Vec<(Name, String, PathBuf, u64)> = Vec::new();
        for (name, path, len) in files {
            match Name::parse(&name) {
                // Where capitals count, two files can have what is one name for DOS.
                Some(short) if wanted.iter().all(|it| it.0 != short) => {
                    wanted.push((short, name, path, len));
                }
                _ => kept.left_out.push(name),
            }
        }
        if wanted.iter().map(|it| it.3).sum::<u64>() > MOST_BYTES {
            let folder = folder.display();
            return Err(format!("the files in {folder} have more than 64 MB together").into());
        }
        for (short, name, path, _) in wanted {
            drive.add(
                short,
                &fs::read(&path).map_err(|error| problem(&path, error))?,
            );
            kept.names.push((short, name));
        }
        Ok(kept)
    }

    /// Say which files the program doesn't get.
    pub fn warn(&self) {
        if !self.left_out.is_empty() {
            let names = list(&self.left_out);
            eprintln!("Left out, as DOS can't have such names: {names}");
        }
        if !self.links.is_empty() {
            eprintln!("Left out, as they are links: {}", list(&self.links));
        }
    }

    /// What a file should be called outside.
    fn outside(&self, name: Name) -> String {
        let known = self.names.iter().find(|it| it.0 == name);
        known.map_or(name.to_string(), |it| it.1.clone())
    }

    /// Save the files that a program made or changed, if there is a folder for them. Returns
    /// what there is to say about them.
    ///
    /// If any is there already, nothing is saved.
    pub fn save(&self, drive: &Drive, to: Option<&Path>) -> Result<Vec<String>, Box<dyn Error>> {
        let mut lines: Vec<String> = drive
            .gone()
            .map(|name| {
                let name = self.outside(name);
                format!("{name} was deleted or renamed, but only in the program's copy.")
            })
            .collect();
        let changed: Vec<&File> = drive.changed().collect();
        let Some(to) = to else {
            for file in &changed {
                let how = if is_new(drive, file) {
                    "made"
                } else {
                    "changed"
                };
                lines.push(format!("{} was {how}.", self.outside(file.name)));
            }
            if !changed.is_empty() {
                lines.push("To keep that, add --save-changes and a folder.".into());
            }
            return Ok(lines);
        };
        if changed.is_empty() {
            return Ok(lines);
        }

        let problem = |path: &Path, error| format!("cannot write {}: {error}", path.display());
        fs::create_dir_all(to).map_err(|error| problem(to, error))?;
        let mut there = Vec::new();
        for entry in fs::read_dir(to).map_err(|error| problem(to, error))? {
            let name = entry.map_err(|error| problem(to, error))?.file_name();
            there.extend(name.to_str().and_then(Name::parse));
        }
        let in_the_way = changed.iter().filter(|file| there.contains(&file.name));
        let in_the_way: Vec<String> = in_the_way.map(|file| self.outside(file.name)).collect();
        if !in_the_way.is_empty() {
            return Err(format!(
                "nothing was saved, as {} already has {}",
                to.display(),
                in_the_way.join(", ")
            )
            .into());
        }
        for file in changed {
            let path = to.join(self.outside(file.name));
            // This fails if something else has made one meanwhile.
            fs::File::create_new(&path)
                .and_then(|mut out| out.write_all(&file.contents.to_vec()))
                .map_err(|error| problem(&path, error))?;
            lines.push(format!("Saved {}.", path.display()));
        }
        Ok(lines)
    }

    /// The same facts for scripts.
    pub fn changes_json(&self, drive: &Drive) -> Value {
        let changed = drive.changed().map(|file| {
            let how = if is_new(drive, file) {
                "made"
            } else {
                "changed"
            };
            json!({ "name": self.outside(file.name), "bytes": file.contents.len(), "change": how })
        });
        let gone = drive
            .gone()
            .map(|name| json!({ "name": self.outside(name), "bytes": null, "change": "deleted" }));
        changed.chain(gone).collect()
    }
}

fn list(names: &[String]) -> String {
    let some = names[..names.len().min(MOST_NAMES)].join(", ");
    match names.len().checked_sub(MOST_NAMES) {
        None | Some(0) => some,
        Some(more) => format!("{some} and {more} more"),
    }
}

fn is_new(drive: &Drive, file: &File) -> bool {
    !drive.given.contains(&file.name)
}
