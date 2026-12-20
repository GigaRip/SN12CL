// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! Replays key sequences recorded from the HP-12C's own firmware and checks that the
//! engine shows the same thing, position for position, after every key.
//! (Port of SN12CTests/FirmwareTests.swift.)
//!
//! The recordings in `tests/fixtures/` were made by running HP's original microcode on
//! a processor simulator. They hold only keys and the displays that resulted.

use sn12c::calculator::{Calculator, Key};

/// The display as the fixtures write it: all eleven positions, untrimmed, with "." and
/// "," following the position they belong to, plus the lit annunciators.
fn snapshot(calc: &Calculator) -> (String, String) {
    let lcd = calc.lcd();
    let mut display = String::new();
    for cell in &lcd.cells {
        if cell.dot && cell.char == ' ' {
            display.push_str(" .");
        } else {
            display.push(cell.char);
            if cell.dot {
                display.push('.');
            }
            if cell.comma {
                display.push(',');
            }
        }
    }
    let mut annunciators = String::new();
    if lcd.f {
        annunciators.push('f');
    }
    if lcd.g {
        annunciators.push('g');
    }
    if lcd.begin {
        annunciators.push('B');
    }
    if lcd.dmy {
        annunciators.push('D');
    }
    if lcd.complex {
        annunciators.push('C');
    }
    if lcd.prgm {
        annunciators.push('P');
    }
    if calc.blinking() {
        annunciators.push('*');
    }
    (display, annunciators)
}

/// Plays the keys and returns a description of the first step whose display differs.
fn first_mismatch(keys: &[String], entries: &[String]) -> Option<String> {
    if keys.len() != entries.len() {
        return Some(format!(
            "fixture has {} entries for {} keys",
            entries.len(),
            keys.len()
        ));
    }
    let mut calc = Calculator::default();
    for (step, name) in keys.iter().enumerate() {
        let Some(key) = Key::from_name(name) else {
            return Some(format!("unknown key {}", name));
        };
        calc.key_down(key);
        let held = snapshot(&calc);
        calc.key_up();
        if calc.running {
            calc.run(200_000);
        }
        let shown = snapshot(&calc);

        let fields: Vec<String> = entries[step].split('|').map(String::from).collect();
        if shown.0 != fields[0] || shown.1 != fields[1] {
            return Some(format!(
                "step {} ({}): firmware \"{}\" [{}], engine \"{}\" [{}]",
                step + 1,
                name,
                fields[0],
                fields[1],
                shown.0,
                shown.1
            ));
        }
        // A display that exists only while the key is down: the mantissa, MEM, and the
        // program line shown by SST, BST and R/S in Run mode.
        if fields.len() == 5 && (held.0 != fields[2] || held.1 != fields[3]) {
            return Some(format!(
                "step {} ({}) while held: firmware \"{}\" [{}], engine \"{}\" [{}]",
                step + 1,
                name,
                fields[2],
                fields[3],
                held.0,
                held.1
            ));
        }
    }
    None
}

fn replay(name: &str) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/");
    let content = std::fs::read_to_string(format!("{}{}.txt", path, name))
        .unwrap_or_else(|e| panic!("cannot read fixture {}: {}", name, e));
    let lines: Vec<&str> = content.lines().filter(|line| !line.is_empty()).collect();

    let mut problems: Vec<String> = vec![];
    let mut sequences = 0;
    let mut known_difference: Option<String> = None;
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if line.starts_with('#') {
            index += 1;
            continue;
        }
        if line.starts_with('!') {
            known_difference = Some(line.get(2..).unwrap_or("").to_string());
            index += 1;
            continue;
        }
        let keys: Vec<String> = line.split(' ').filter(|k| !k.is_empty()).map(String::from).collect();
        let entries: Vec<String> = lines[index + 1].split('\t').map(String::from).collect();
        index += 2;
        sequences += 1;

        let mismatch = first_mismatch(&keys, &entries);
        if let Some(reason) = known_difference {
            // A recorded difference that has gone away deserves a look.
            if mismatch.is_none() {
                problems.push(format!("no longer differs ({}):\n  {}", reason, line));
            }
        } else if let Some(mismatch) = mismatch {
            problems.push(format!("{}\n  {}", mismatch, line));
        }
        known_difference = None;
    }

    assert!(sequences > 0, "fixture {} has no sequences", name);
    assert!(
        problems.is_empty(),
        "{} of {} sequences in {} disagree with the firmware:\n{}",
        problems.len(),
        sequences,
        name,
        problems.iter().take(5).cloned().collect::<Vec<_>>().join("\n")
    );
}

macro_rules! fixture_test {
    ($name:ident, $file:literal) => {
        #[test]
        fn $name() {
            replay($file);
        }
    };
}

fixture_test!(math, "math");
fixture_test!(number_entry_and_display, "number-entry-and-display");
fixture_test!(registers_and_stack, "registers-and-stack");
fixture_test!(statistics, "statistics");
fixture_test!(time_value_of_money, "time-value-of-money");
fixture_test!(amortization, "amortization");
fixture_test!(cash_flows, "cash-flows");
fixture_test!(bonds, "bonds");
fixture_test!(dates, "dates");
fixture_test!(depreciation, "depreciation");
fixture_test!(program_entry, "program-entry");
fixture_test!(program_run, "program-run");