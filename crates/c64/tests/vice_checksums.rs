//! Not a test: `scripts/vice/make-checksums.sh` runs this to turn the pictures
//! that VICE has just taken into the checksums in `vice/programs.txt`. It fills
//! in those that say `picture`, and never changes a checksum that is there.

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::{env, fs};

use sha2::{Digest, Sha256};

#[test]
#[ignore = "scripts/vice/make-checksums.sh runs this"]
fn fill_in_new_checksums() {
    let pictures = PathBuf::from(env::var_os("PICTURES").expect("PICTURES says where they are"));
    let list = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/vice/programs.txt");
    let filled_in: String = fs::read_to_string(&list)
        .unwrap()
        .lines()
        .map(|line| match line.strip_suffix(" picture") {
            Some(program) if !line.starts_with('#') => {
                let name = program.split(' ').next().unwrap();
                let checksums: BTreeSet<String> = fs::read_dir(&pictures)
                    .unwrap()
                    .map(|run| run.unwrap().path().join(common::file_name(name)))
                    .map(|file| format!("{:x}", Sha256::digest(common::read(&file))))
                    .collect();
                let checksums: Vec<_> = checksums.into_iter().collect();
                format!("{program} {}\n", checksums.join(","))
            }
            _ => format!("{line}\n"),
        })
        .collect();
    fs::write(list, filled_in).unwrap();
}
