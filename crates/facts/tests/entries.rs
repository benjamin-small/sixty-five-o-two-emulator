//! What the entries say has to be so, and none may be missing.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use emu6502_cpu::{Cpu, Flags, Instruction, Mnemonic, Opcode};
use emu6502_facts::{forms, measure, now, plain, Entry, Facts, TEXTS};

/// Where a check puts its instruction.
const HERE: u16 = 0x0300;

fn docs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

#[test]
fn every_file_can_be_read_and_no_name_is_used_twice() {
    let mut ids = BTreeSet::new();
    for (file, text) in TEXTS {
        let facts = Facts::read(text).unwrap_or_else(|error| panic!("{file}, {error}"));
        assert!(!facts.entries.is_empty(), "{file} has no entries");
        for entry in facts.entries {
            assert!(!entry.subject.is_empty(), "{file} needs a heading");
            assert!(ids.insert(entry.id.clone()), "{} is there twice", entry.id);
        }
        assert!(
            text.contains("\nSources: "),
            "{file} doesn't name its sources"
        );
    }
}

#[test]
fn everything_in_the_processor_has_an_entry() {
    let facts = Facts::ours();
    let mut missing = BTreeSet::new();
    for opcode in (0..=255).map(Opcode::decode) {
        if facts.instruction(opcode.mnemonic).is_none() {
            missing.insert(format!("{:?}", opcode.mnemonic));
        }
        if facts.mode(opcode.mode).is_none() {
            missing.insert(format!("{:?}", opcode.mode));
        }
    }
    let flags = "nv1bdizc".chars().map(|it| format!("flag/{it}"));
    let registers = ["a", "x", "y", "sp", "pc", "p"].map(|it| format!("register/{it}"));
    for id in flags.chain(registers) {
        if !facts.entries.iter().any(|entry| entry.id == id) {
            missing.insert(id);
        }
    }
    assert!(missing.is_empty(), "no entry for {missing:?}");
}

#[test]
fn each_instruction_is_under_its_own_name() {
    for opcode in (0..=255).map(Opcode::decode) {
        let facts = Facts::ours();
        let entry = facts.instruction(opcode.mnemonic).unwrap();
        assert_eq!(entry.name, opcode.mnemonic.name());
        // `NOP` has both kinds, and `SBC` has a copy.
        let is_documented = entry.subject == "Instructions";
        let has_both = matches!(opcode.mnemonic, Mnemonic::NOP | Mnemonic::SBC);
        assert!(
            has_both || is_documented != opcode.undocumented,
            "{}",
            entry.id
        );
        assert!(!has_both || is_documented);
    }
}

#[test]
fn every_link_leads_somewhere() {
    let facts = Facts::ours();
    let is_id = |id: &String| facts.entries.iter().any(|entry| entry.id == *id);
    for entry in &facts.entries {
        assert!(!entry.see.is_empty(), "{} leads nowhere", entry.id);
        for id in &entry.see {
            assert!(is_id(id), "{} leads to {id}, which isn't there", entry.id);
            assert_ne!(*id, entry.id, "it leads to itself");
        }
        if entry.guide.is_empty() {
            continue;
        }
        let (file, place) = entry.guide.split_once('#').unwrap();
        let guide = fs::read_to_string(docs().join(file)).unwrap_or_else(|_| panic!("no {file}"));
        let headings = guide.lines().filter(|line| line.starts_with('#'));
        let mut places = headings.map(|line| anchor(line.trim_start_matches('#')));
        assert!(
            places.any(|it| it == place),
            "{}: no {}",
            entry.id,
            entry.guide
        );
    }
}

/// What GitHub calls a heading in a link.
fn anchor(heading: &str) -> String {
    let kept = |it: &char| it.is_alphanumeric() || " -_".contains(*it);
    let text = heading.trim().to_lowercase();
    text.chars()
        .filter(kept)
        .collect::<String>()
        .replace(' ', "-")
}

#[test]
fn only_bits_that_do_something_make_values_differ() {
    let facts = Facts::ours();
    let border = facts.entry("c64/d020").unwrap();
    assert!(border.is_same(0xF6, 0x06));
    assert!(!border.is_same(0xF6, 0xF7));
}

#[test]
fn what_shows_first_is_short_and_no_mark_is_left_over() {
    for entry in Facts::ours().entries {
        let length = plain(&entry.short).chars().count();
        assert!(
            length <= 130,
            "{} begins with {length} characters",
            entry.id
        );
        assert!(
            !entry.more.is_empty(),
            "{} has nothing more to say",
            entry.id
        );
        for text in entry.more.iter().chain([&entry.short]) {
            let plain = plain(text);
            assert!(!plain.contains(['`', '*']), "{}: {plain}", entry.id);
            assert!(plain.ends_with(['.', ':']), "{}: {plain}", entry.id);
        }
    }
}

/// Everything that a check can set or look at.
struct Bench {
    cpu: Cpu,
    memory: Vec<u8>,
}

impl Bench {
    /// About to run one line of assembly.
    fn new(code: &str) -> Self {
        let mut memory = vec![0; 0x10000];
        // So that a program that goes on finds something harmless.
        memory[HERE as usize..][..3].fill(0xEA);
        let instruction = assemble(code);
        for (at, byte) in instruction.bytes().enumerate() {
            memory[HERE as usize + at] = byte;
        }
        let mut cpu = Cpu::new();
        cpu.jump_to(HERE);
        cpu.flags = Flags::default();
        Self { cpu, memory }
    }

    fn put(&mut self, name: &str, value: u16) {
        let byte = value as u8;
        let is = value != 0;
        match name {
            "a" => self.cpu.a = byte,
            "x" => self.cpu.x = byte,
            "y" => self.cpu.y = byte,
            "sp" => self.cpu.sp = byte,
            "n" => self.cpu.flags.negative = is,
            "v" => self.cpu.flags.overflow = is,
            "d" => self.cpu.flags.decimal = is,
            "i" => self.cpu.flags.interrupt_disable = is,
            "z" => self.cpu.flags.zero = is,
            "c" => self.cpu.flags.carry = is,
            _ => self.memory[address(name)] = byte,
        }
    }

    fn get(&self, name: &str) -> u16 {
        let Cpu { flags, .. } = self.cpu;
        match name {
            "a" => self.cpu.a.into(),
            "x" => self.cpu.x.into(),
            "y" => self.cpu.y.into(),
            "sp" => self.cpu.sp.into(),
            "pc" => self.cpu.pc,
            "n" => flags.negative.into(),
            "v" => flags.overflow.into(),
            "d" => flags.decimal.into(),
            "i" => flags.interrupt_disable.into(),
            "z" => flags.zero.into(),
            "c" => flags.carry.into(),
            _ => self.memory[address(name)].into(),
        }
    }
}

fn address(name: &str) -> usize {
    assert_eq!(name.len(), 4, "\"{name}\" is no register, flag or address");
    usize::from_str_radix(name, 16).unwrap()
}

/// The instruction that the disassembler shows as this text.
fn assemble(text: &str) -> Instruction {
    let digits = text.split_once('$').map_or("0", |(_, rest)| {
        let end = rest.find(|it: char| !it.is_ascii_hexdigit());
        &rest[..end.unwrap_or(rest.len())]
    });
    let operand = u16::from_str_radix(digits, 16).unwrap();
    let away = operand.wrapping_sub(HERE + 2) as u8;
    let [low, high] = operand.to_le_bytes();
    let mut found: Vec<Instruction> = Vec::new();
    for opcode in 0..=255 {
        for low in [low, away] {
            let line = Instruction::read(HERE, |at| [opcode, low, high][(at - HERE) as usize]);
            if line.to_string() == text {
                found.push(line);
            }
        }
    }
    // The documented one, if there are several.
    found.sort_by_key(|line| line.opcode.undocumented);
    *found
        .first()
        .unwrap_or_else(|| panic!("no instruction reads \"{text}\""))
}

/// `a = 05, 0200 = 22`
fn settings(text: &str) -> impl Iterator<Item = (&str, u16)> {
    text.split(", ").map(|setting| {
        let (name, digits) = setting.split_once(" = ").expect(setting);
        (name, u16::from_str_radix(digits, 16).expect(setting))
    })
}

/// Run `with a = 05: CMP #$05 gives z = 1`, and say what came out differently.
fn run(check: &str) -> Result<(), String> {
    let (line, after) = check
        .split_once(" gives ")
        .expect("a check needs \"gives\"");
    let (before, code) = match line.strip_prefix("with ") {
        Some(line) => line.split_once(": ").expect("\"with\" needs a colon"),
        None => ("", line),
    };
    let mut bench = Bench::new(code);
    if !before.is_empty() {
        settings(before).for_each(|(name, value)| bench.put(name, value));
    }
    bench.cpu.step_instruction(&mut bench.memory);
    for (name, value) in settings(after) {
        let is = bench.get(name);
        if is != value {
            return Err(format!("{name} is {is:02X} after {check}"));
        }
    }
    Ok(())
}

#[test]
fn every_example_comes_out_as_its_entry_says() {
    let mut wrong = Vec::new();
    let mut count = 0;
    for entry in Facts::ours().entries {
        for check in &entry.checks {
            count += 1;
            if let Err(error) = run(check) {
                wrong.push(format!("{}: {error}", entry.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(count > 150, "only {count} checks");
}

#[test]
fn a_wrong_example_is_caught() {
    assert!(run("with a = 05: CMP #$05 gives c = 1").is_ok());
    let error = run("with a = 04: CMP #$05 gives c = 1").unwrap_err();
    assert_eq!(error, "c is 00 after with a = 04: CMP #$05 gives c = 1");
}

#[test]
fn what_is_said_to_be_quicker_takes_a_cycle_less() {
    let cycles = |code: &str| {
        let mut bench = Bench::new(code);
        (bench.cpu.x, bench.cpu.y) = (1, 1);
        bench.cpu.step_instruction(&mut bench.memory)
    };
    for Entry { id, quicker, .. } in Facts::ours().entries {
        for (quick, slow) in &quicker {
            assert_eq!(cycles(quick) + 1, cycles(slow), "{id}: {quick} than {slow}");
        }
    }
}

/// Every instruction that isn't about memory needs an example, or nobody notices a mistake in it.
#[test]
fn every_instruction_has_an_example_of_its_own() {
    let facts = Facts::ours();
    for mnemonic in (0..=255).map(|it| Opcode::decode(it).mnemonic) {
        let entry = facts.instruction(mnemonic).unwrap();
        let runs_it = |check: &String| {
            let line = check.split_once(" gives ").unwrap().0;
            let code = line.rsplit(": ").next().unwrap();
            code.starts_with(mnemonic.name())
        };
        // This one never ends, so nothing comes of it.
        let is_jam = mnemonic == Mnemonic::JAM;
        assert!(is_jam || entry.checks.iter().any(runs_it), "{mnemonic}");
    }
}

#[test]
fn a_name_is_found_however_someone_writes_it() {
    let facts = Facts::ours();
    let id = |name: &str| facts.entry(name).map(|it| &*it.id);
    assert_eq!(id("LDA"), Some("lda"));
    assert_eq!(id(" lda "), Some("lda"));
    assert_eq!(id("flag/z"), Some("flag/z"));
    assert_eq!(id("Z"), Some("flag/z"));
    assert_eq!(id("x"), Some("register/x"));
    assert_eq!(id("the stack"), Some("memory/stack"));
    assert_eq!(id("irq"), Some("idea/irq"));
    assert_eq!(id("carry"), None);
    assert_eq!(id(""), None);
}

#[test]
fn searching_puts_names_first() {
    let facts = Facts::ours();
    let found: Vec<&str> = facts.search("carry").iter().map(|it| &*it.id).collect();
    assert_eq!(found[0], "flag/c");
    assert!(found.contains(&"adc"), "{found:?}");
    let both = facts.search("Stack pointer");
    assert_eq!(both[0].id, "register/sp");
    assert!(facts.search("  ").is_empty());
    assert!(facts.search("carry zebra").is_empty());
}

#[test]
fn a_name_that_is_not_there_leads_to_others() {
    let facts = Facts::ours();
    let error = facts.find("carry").unwrap_err();
    assert_eq!(error.others[0], "flag/c");
    assert!(error
        .to_string()
        .starts_with("Nothing is called \"carry\". Try flag/c, "));
    let nothing = facts.find("zebra").unwrap_err();
    assert_eq!(
        nothing.to_string(),
        "Nothing is called \"zebra\", and nothing mentions it."
    );
    assert_eq!(facts.find("$D011").unwrap().id, "c64/d011");
}

#[test]
fn an_entry_reads_well_in_plain_lines() {
    let facts = Facts::ours();
    let lines = |id: &str| facts.describe(facts.entry(id).unwrap());
    let branch = lines("beq");
    assert_eq!(branch[..2], ["BEQ: branch if equal", ""]);
    assert_eq!(
        branch[branch.len() - 3..],
        [
            "2 bytes. 2 cycles, 3 if it jumps, 4 if that is into another page. Changes no flags.",
            "",
            "See also: flag/z, lda"
        ]
    );
    let load = lines("lda");
    let from = load
        .iter()
        .position(|it| it == " LDA #$12     2 bytes. 2 cycles.")
        .unwrap();
    assert_eq!(load[from + 1], " LDA $12      2 bytes. 3 cycles.");
    assert!(load.contains(&"Can change N and Z.".into()));
    assert!(lines("jam").contains(&"It never ends.".into()));
    assert!(lines("c64/d011").contains(&"Bit 4: Screen on. 0 leaves only the border.".into()));
}

/// `describe` says it once for all of them.
#[test]
fn all_forms_of_an_instruction_can_change_the_same_flags() {
    for mnemonic in (0..=255).map(|it| Opcode::decode(it).mnemonic) {
        let mut all = forms(mnemonic).into_iter().filter_map(|it| it.measured);
        let Some(first) = all.next() else { continue };
        assert!(all.all(|it| it.flags == first.flags), "{mnemonic}");
    }
}

#[test]
fn every_flag_and_register_says_what_it_is_now() {
    let mut cpu = Cpu::new();
    (cpu.a, cpu.x, cpu.sp) = (0x2C, 9, 0xFE);
    let says = |id: &str| now(id, &cpu);
    assert_eq!(
        says("register/a").unwrap(),
        "A holds 2C, which is 44 in decimal"
    );
    assert_eq!(says("register/x").unwrap(), "X holds 09");
    assert_eq!(
        says("memory/stack").unwrap(),
        "SP is FE, so the next push goes to 01FE"
    );
    assert_eq!(says("flag/c").unwrap(), "C is 0, so BCC would jump");
    for entry in Facts::ours().entries {
        let is_kept = entry.id.starts_with("flag/") || entry.id.starts_with("register/");
        // Neither of these is anything in the processor.
        let is_made_up = ["flag/b", "flag/1"].contains(&&*entry.id);
        if is_kept {
            assert_eq!(says(&entry.id).is_some(), !is_made_up, "{}", entry.id);
        }
    }
}

// What a line of code can't show.

#[test]
fn instructions_take_as_many_cycles_as_the_entry_about_them_says() {
    let longest = |undocumented: bool| {
        let opcodes = (0..=255).filter(|&it| Opcode::decode(it).undocumented == undocumented);
        opcodes.filter_map(measure).map(|it| it.most).max()
    };
    assert_eq!(longest(false), Some(7));
    assert_eq!(longest(true), Some(8));
    assert_eq!(
        (0..=255).filter_map(measure).map(|it| it.fewest).min(),
        Some(2)
    );
}

#[test]
fn there_are_27_nops_that_nobody_documented() {
    let all = (0..=255).map(Opcode::decode);
    let nops = all.filter(|it| it.mnemonic == Mnemonic::NOP && it.undocumented);
    assert_eq!(nops.count(), 27);
}

#[test]
fn an_interrupt_that_waits_comes_one_instruction_after_cli() {
    let mut memory = vec![0xEA; 0x10000];
    memory[HERE as usize] = 0x58;
    let mut cpu = Cpu::new();
    cpu.jump_to(HERE);
    (cpu.sp, cpu.irq, cpu.flags.interrupt_disable) = (0xFF, true, true);
    cpu.step_instruction(&mut memory);
    cpu.step_instruction(&mut memory);
    assert_eq!(cpu.pc, HERE + 2);
    cpu.step_instruction(&mut memory);
    assert_eq!(cpu.pc, 0xEAEA);
}

#[test]
fn a_reset_takes_three_off_the_stack_pointer_and_writes_nothing() {
    let mut memory = vec![0x55; 0x10000];
    let mut cpu = Cpu::new();
    cpu.jump_to(HERE);
    cpu.sp = 0xFF;
    cpu.reset();
    cpu.step_instruction(&mut memory);
    assert_eq!((cpu.sp, cpu.pc), (0xFC, 0x5555));
    assert!(memory.iter().all(|&byte| byte == 0x55));
}

/// A place that is misspelled would never be found.
#[test]
fn every_place_is_in_a_computer_and_a_register_is_found_before_its_area() {
    let facts = Facts::ours();
    for entry in &facts.entries {
        for place in &entry.places {
            assert!(
                ["c64", "nes", "flat"].contains(&&*place.computer),
                "{}: {}",
                entry.id,
                place.computer
            );
            let found = facts.at(&place.computer, &place.area, place.first);
            let found = found.map(|it| &*it.id);
            assert!(
                place.is_whole() || found == Some(&entry.id),
                "{}: {found:?}",
                entry.id
            );
        }
    }
    assert_eq!(facts.at("nes", "MMC3", 0x9F01).unwrap().id, "mmc3/bank");
    assert_eq!(facts.at("nes", "MMC3", 0).unwrap().id, "board/mmc3");
    assert_eq!(facts.at("c64", "MMC3", 0), None);
    let part = |area, address| facts.part("nes", area, address).map(|it| &*it.id);
    assert_eq!(part("MMC3", 0x9F01), Some("mmc3/bank"));
    assert_eq!(part("MMC3", 0x7000), None);
    assert_eq!(part("Stack", 0x0100), None);
}

#[test]
fn a_register_says_what_it_holds_bit_by_bit() {
    let facts = Facts::ours();
    let says = facts.entry("c64/d011").unwrap().describe_value(0x1B);
    assert_eq!(says.len(), 6);
    assert_eq!(says[3], "Bit 4, Screen on: 1");
    assert_eq!(says[5], "Bits 0-2, Down: 3");
    assert!(facts.entry("lda").unwrap().describe_value(0x1B).is_empty());
}

#[test]
fn bits_are_listed_from_the_highest_down() {
    for entry in &Facts::ours().entries {
        let falls = entry.bits.windows(2).all(|it| it[0].low > it[1].high);
        assert!(falls, "{}", entry.id);
    }
}
