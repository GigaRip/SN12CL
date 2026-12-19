// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! HP-12C calculator engine. (Port of Calculator.swift.)

use serde::{Deserialize, Serialize};

/// The 39 physical keys, named by their primary legend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Key {
    N,
    I,
    Pv,
    Pmt,
    Fv,
    Chs,
    D7,
    D8,
    D9,
    Divide,
    Yx,
    Inv,
    PercentT,
    DeltaPercent,
    Percent,
    Eex,
    D4,
    D5,
    D6,
    Multiply,
    Rs,
    Sst,
    RollDown,
    Swap,
    Clx,
    Enter,
    D1,
    D2,
    D3,
    Subtract,
    On,
    ShiftF,
    ShiftG,
    Sto,
    Rcl,
    D0,
    Dot,
    SigmaPlus,
    Add,
}

impl Key {
    /// Keycode shown in Program mode: the digit for digit keys, otherwise row then column.
    pub fn keycode(self) -> String {
        if let Some(digit) = self.digit() {
            return digit.to_string();
        }
        match self {
            Key::N => "11",
            Key::I => "12",
            Key::Pv => "13",
            Key::Pmt => "14",
            Key::Fv => "15",
            Key::Chs => "16",
            Key::Divide => "10",
            Key::Yx => "21",
            Key::Inv => "22",
            Key::PercentT => "23",
            Key::DeltaPercent => "24",
            Key::Percent => "25",
            Key::Eex => "26",
            Key::Multiply => "20",
            Key::Rs => "31",
            Key::Sst => "32",
            Key::RollDown => "33",
            Key::Swap => "34",
            Key::Clx => "35",
            Key::Enter => "36",
            Key::Subtract => "30",
            Key::On => "41",
            Key::ShiftF => "42",
            Key::ShiftG => "43",
            Key::Sto => "44",
            Key::Rcl => "45",
            Key::Dot => "48",
            Key::SigmaPlus => "49",
            _ => "40",
        }
        .to_string()
    }

    /// Value of the key when used as a digit.
    pub fn digit(self) -> Option<u8> {
        match self {
            Key::D0 => Some(0),
            Key::D1 => Some(1),
            Key::D2 => Some(2),
            Key::D3 => Some(3),
            Key::D4 => Some(4),
            Key::D5 => Some(5),
            Key::D6 => Some(6),
            Key::D7 => Some(7),
            Key::D8 => Some(8),
            Key::D9 => Some(9),
            _ => None,
        }
    }

    /// 0 to 4 for the five financial keys: n, i, PV, PMT and FV.
    pub fn financial(self) -> Option<usize> {
        match self {
            Key::N => Some(0),
            Key::I => Some(1),
            Key::Pv => Some(2),
            Key::Pmt => Some(3),
            Key::Fv => Some(4),
            _ => None,
        }
    }

    /// The name used in fixtures and tests: the Swift enum case name.
    pub fn name(self) -> &'static str {
        match self {
            Key::N => "n",
            Key::I => "i",
            Key::Pv => "pv",
            Key::Pmt => "pmt",
            Key::Fv => "fv",
            Key::Chs => "chs",
            Key::D7 => "d7",
            Key::D8 => "d8",
            Key::D9 => "d9",
            Key::Divide => "divide",
            Key::Yx => "yx",
            Key::Inv => "inv",
            Key::PercentT => "percentT",
            Key::DeltaPercent => "deltaPercent",
            Key::Percent => "percent",
            Key::Eex => "eex",
            Key::D4 => "d4",
            Key::D5 => "d5",
            Key::D6 => "d6",
            Key::Multiply => "multiply",
            Key::Rs => "rs",
            Key::Sst => "sst",
            Key::RollDown => "rollDown",
            Key::Swap => "swap",
            Key::Clx => "clx",
            Key::Enter => "enter",
            Key::D1 => "d1",
            Key::D2 => "d2",
            Key::D3 => "d3",
            Key::Subtract => "subtract",
            Key::On => "on",
            Key::ShiftF => "shiftF",
            Key::ShiftG => "shiftG",
            Key::Sto => "sto",
            Key::Rcl => "rcl",
            Key::D0 => "d0",
            Key::Dot => "dot",
            Key::SigmaPlus => "sigmaPlus",
            Key::Add => "add",
        }
    }

    /// Parses a key by its fixture/test name.
    pub fn from_name(name: &str) -> Option<Key> {
        ALL_KEYS.iter().copied().find(|k| k.name() == name)
    }

    /// All 39 keys, in declaration order.
    pub const ALL: [Key; 39] = [
        Key::N,
        Key::I,
        Key::Pv,
        Key::Pmt,
        Key::Fv,
        Key::Chs,
        Key::D7,
        Key::D8,
        Key::D9,
        Key::Divide,
        Key::Yx,
        Key::Inv,
        Key::PercentT,
        Key::DeltaPercent,
        Key::Percent,
        Key::Eex,
        Key::D4,
        Key::D5,
        Key::D6,
        Key::Multiply,
        Key::Rs,
        Key::Sst,
        Key::RollDown,
        Key::Swap,
        Key::Clx,
        Key::Enter,
        Key::D1,
        Key::D2,
        Key::D3,
        Key::Subtract,
        Key::On,
        Key::ShiftF,
        Key::ShiftG,
        Key::Sto,
        Key::Rcl,
        Key::D0,
        Key::Dot,
        Key::SigmaPlus,
        Key::Add,
    ];
}

const ALL_KEYS: &[Key] = &Key::ALL;

/// One LCD position: a character, with an optional decimal point and digit separator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LcdCell {
    pub char: char,
    pub dot: bool,
    pub comma: bool,
}

impl LcdCell {
    pub const BLANK: LcdCell = LcdCell { char: ' ', dot: false, comma: false };
}

/// What the LCD shows: a sign position plus ten digit positions, and annunciators.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lcd {
    pub cells: Vec<LcdCell>,
    pub user: bool,
    pub f: bool,
    pub g: bool,
    pub rad: bool,
    pub grad: bool,
    pub complex: bool,
    pub prgm: bool,
    /// On the glass, which all the Voyager calculators share, and lit only by the self-test.
    pub begin: bool,
    pub dmy: bool,
}

impl Lcd {
    pub const CELL_COUNT: usize = 11;

    /// What the self-test ends on: every segment, comma and annunciator.
    pub fn everything_lit() -> Lcd {
        let mut display = Lcd::default();
        display.cells[0].char = '-';
        for index in 1..Lcd::CELL_COUNT {
            display.cells[index] = LcdCell { char: '8', dot: false, comma: true };
        }
        display.user = true;
        display.f = true;
        display.g = true;
        display.begin = true;
        display.grad = true;
        display.dmy = true;
        display.complex = true;
        display.prgm = true;
        display
    }

    /// Plain-text rendering with surrounding blanks trimmed, such as `"-1.2346"` or `"A      2  3"`.
    pub fn text(&self) -> String {
        let mut s = String::new();
        for cell in &self.cells {
            if cell.dot && cell.char == ' ' {
                s.push_str(" .");
            } else {
                s.push(cell.char);
                if cell.dot {
                    s.push('.');
                }
                if cell.comma {
                    s.push(',');
                }
            }
        }
        s.trim().to_string()
    }
}

impl Default for Lcd {
    fn default() -> Lcd {
        Lcd {
            cells: vec![LcdCell::BLANK; Lcd::CELL_COUNT],
            user: false,
            f: false,
            g: false,
            rad: false,
            grad: false,
            complex: false,
            prgm: false,
            begin: false,
            dmy: false,
        }
    }
}
