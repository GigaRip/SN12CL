// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! HP-12C calculator engine. (Port of Calculator.swift.)

use crate::decimal::{DecimalFloat, Format, NumberEntry};
use crate::dd::Dd;
use crate::op::Op;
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

/// The lines of program memory a 12C starts with, and the most it can have.
pub const INITIAL_LINES: usize = 8;
pub const MAXIMUM_LINES: usize = 99;
/// Each seven more lines take one storage register, from R.9 down.
pub const LINES_PER_REGISTER: usize = 7;

/// What the display shows only while a key is held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Transient {
    /// A message such as an error, a memory readout, or "Running".
    Text(String),
    /// A program line shown in Run mode while SST, BST or R/S is held.
    Line(usize),
}

/// What a key held in Run mode will do when it is released.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeldAction {
    /// SST: execute the line on display.
    Step,
    /// R/S: start the program.
    Run,
}

/// A date as DATE leaves it on the display, with the day of the week, until the next key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShownDate {
    pub first: i32,
    pub second: i32,
    pub year: i32,
    pub weekday: i32,
}

/// An error the calculator raises, shown as "Error n". `Search` and `NothingToSearch`
/// are raised only inside IRR and are turned into an Error 3 by the caller.
#[derive(Clone, Debug, PartialEq)]
pub enum CalcError {
    /// The number of the error to show.
    Code(i32),
    /// IRR asked of flows that are all zero.
    NothingToSearch,
    /// A search for IRR that started and could not finish, with the rate it reached.
    Search(DecimalFloat),
}

impl std::fmt::Display for CalcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CalcError::Code(code) => write!(f, "Error {}", code),
            CalcError::NothingToSearch => write!(f, "nothing to search"),
            CalcError::Search(_) => write!(f, "search failed"),
        }
    }
}

impl std::error::Error for CalcError {}

/// HP-12C calculator engine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calculator {
    pub x: DecimalFloat,
    pub y: DecimalFloat,
    pub z: DecimalFloat,
    pub t: DecimalFloat,
    pub last_x: DecimalFloat,

    /// R0 to R9, and R.0 to R.9 as 10 to 19. Only the first `register_count` exist.
    pub registers: Vec<DecimalFloat>,
    /// The financial registers: n, i, PV, PMT and FV.
    pub financial: Vec<DecimalFloat>,
    /// N0 to N20: how many times in a row each cash flow occurs.
    pub flow_counts: Vec<DecimalFloat>,

    /// Payments fall at the beginning of each period.
    pub begin: bool,
    /// Dates are keyed and shown day first.
    pub day_month_year: bool,
    /// The C annunciator: interest for an odd period is compounded.
    pub compound: bool,
    pub places: i32,
    pub scientific: bool,

    /// Program memory. Line n holds `program[n - 1]`; line 00 is the top of memory.
    /// Every line not yet keyed in holds GTO 00.
    pub program: Vec<Op>,
    /// The current line: shown in Program mode, and the next to execute in Run mode.
    pub pc: usize,
    pub program_mode: bool,
    pub running: bool,
    /// Set by PSE so the app can hold the display for a moment before continuing.
    pub pausing: bool,

    /// Keys pressed so far towards the instruction being keyed in.
    pub entry_keys: Vec<Key>,
    pub entering: bool,
    pub entry: NumberEntry,
    pub lift_enabled: bool,
    /// Set by a financial key that stored or calculated: the next financial key calculates.
    pub financial_pending: bool,

    pub error: Option<i32>,
    /// Continuous Memory has just been reset.
    pub power_error: bool,
    /// What the display shows only while a key is down.
    pub transient: Option<Transient>,
    pub shown_date: Option<ShownDate>,
    pub held_action: Option<HeldAction>,
    pub is_on: bool,
    /// Set by ON `.`: the decimal point shows as a comma and the digit separators as points.
    pub marks_swapped: bool,
    /// Set while the ON press that switched the calculator on is still down: true until
    /// another key has been pressed with it, false after.
    pub waking_with_on: Option<bool>,
    /// Set by ON `×`, the self-test: every segment and annunciator shows until a key is pressed.
    pub self_test: Option<bool>,
}

impl Default for Calculator {
    fn default() -> Calculator {
        Calculator {
            x: DecimalFloat::ZERO,
            y: DecimalFloat::ZERO,
            z: DecimalFloat::ZERO,
            t: DecimalFloat::ZERO,
            last_x: DecimalFloat::ZERO,
            registers: vec![DecimalFloat::ZERO; 20],
            financial: vec![DecimalFloat::ZERO; 5],
            flow_counts: vec![DecimalFloat::ONE; 21],
            begin: false,
            day_month_year: false,
            compound: false,
            places: 2,
            scientific: false,
            program: vec![Op::Gto(0); INITIAL_LINES],
            pc: 0,
            program_mode: false,
            running: false,
            pausing: false,
            entry_keys: vec![],
            entering: false,
            entry: NumberEntry::default(),
            lift_enabled: true,
            financial_pending: false,
            error: None,
            power_error: false,
            transient: None,
            shown_date: None,
            held_action: None,
            is_on: true,
            marks_swapped: false,
            waking_with_on: None,
            self_test: None,
        }
    }
}

impl Calculator {
    /// How many of R0 to R.9 exist: program lines past the first eight take them.
    pub fn register_count(&self) -> usize {
        20 - (self.program.len() - INITIAL_LINES) / LINES_PER_REGISTER
    }

    // MARK: - Key handling

    /// A key pressed and released at once. Displays that exist only while a key is held
    /// are gone afterwards; use `key_down` and `key_up` to see them.
    pub fn press(&mut self, key: Key) -> bool {
        let handled = self.key_down(key);
        self.key_up();
        handled
    }

    /// The key is released: held displays go away, and SST and R/S now act.
    pub fn key_up(&mut self) {
        self.waking_with_on = None;
        self.transient = None;
        match self.held_action {
            Some(HeldAction::Step) => {
                self.step();
                self.running = false;
            }
            Some(HeldAction::Run) => {
                self.running = true;
            }
            None => {}
        }
        self.held_action = None;
    }

    /// The key goes down. Returns false if the key did nothing.
    pub fn key_down(&mut self, key: Key) -> bool {
        self.transient = None;
        self.held_action = None;
        self.pausing = false;
        if key == Key::On {
            self.shown_date = None;
            self.is_on = !self.is_on;
            self.entry_keys = vec![];
            self.error = None;
            self.power_error = false;
            self.entering = false;
            self.program_mode = false;
            self.running = false;
            self.waking_with_on = Some(self.is_on);
            self.self_test = None;
            return true;
        }
        if !self.is_on {
            return true;
        }
        if self.waking_with_on.is_some() {
            if self.waking_with_on == Some(true) {
                // ON `.` swaps the point and the comma, ON `×` shows the self-test's
                // display, and ON `−` resets Continuous Memory.
                if key == Key::Dot {
                    self.marks_swapped = !self.marks_swapped;
                }
                if key == Key::Multiply {
                    self.self_test = Some(true);
                }
                if key == Key::Subtract {
                    *self = Calculator::default();
                    self.power_error = true;
                }
            }
            self.waking_with_on = Some(false);
            return true;
        }
        if self.self_test == Some(true) {
            // The key that ends the self-test's display does nothing else.
            self.self_test = None;
            return true;
        }
        if self.power_error {
            self.power_error = false;
            return true;
        }
        if self.error.is_some() {
            self.error = None;
            self.entry_keys = vec![];
            return true;
        }
        if self.running {
            // Any key halts a running program.
            self.running = false;
            return true;
        }
        self.handle(key)
    }

    /// Adds a key to the sequence being keyed in, and acts once it makes a whole instruction.
    fn handle(&mut self, key: Key) -> bool {
        if key == Key::ShiftF || key == Key::ShiftG {
            // RCL g waits for CFj or Nj. Anywhere else a shift key starts afresh.
            if key == Key::ShiftG && self.entry_keys == vec![Key::Rcl] {
                self.entry_keys.push(Key::ShiftG);
            } else {
                self.entry_keys = vec![key];
            }
            return true;
        }
        // A date stays on the display through a shift key, until a key acts.
        self.shown_date = None;
        self.entry_keys.push(key);
        match Op::classify(&self.entry_keys) {
            crate::op::Parse::Incomplete => true,
            crate::op::Parse::Invalid => {
                // A key that doesn't belong to the sequence ends it and acts on its own.
                let had_prefix = self.entry_keys.len() > 1;
                self.entry_keys = vec![];
                if had_prefix {
                    self.handle(key)
                } else {
                    false
                }
            }
            crate::op::Parse::Op(op) => {
                self.entry_keys = vec![];
                if self.program_mode {
                    return self.program_entry(op);
                }
                self.keyboard(op);
                true
            }
        }
    }

    /// Executes an instruction keyed in Run mode.
    pub fn keyboard(&mut self, op: Op) {
        let result: Result<(), CalcError> = (|| {
            match op {
                Op::GotoLine(line) | Op::Gto(line) => {
                    self.financial_pending = false;
                    self.end_entry();
                    if line > self.program.len() {
                        return Err(CalcError::Code(4));
                    }
                    self.pc = line;
                }
                Op::Sst => {
                    self.financial_pending = false;
                    self.transient = Some(Transient::Line(self.next_line()));
                    self.held_action = Some(HeldAction::Step);
                }
                Op::Bst => {
                    self.financial_pending = false;
                    self.end_entry();
                    self.pc = if self.pc == 0 { self.program.len() } else { self.pc - 1 };
                    self.transient = Some(Transient::Line(self.pc));
                }
                Op::ProgramMode => {
                    self.financial_pending = false;
                    self.end_entry();
                    self.program_mode = true;
                }
                Op::ClearProgram => {
                    // In Run mode this only goes to line 00.
                    self.financial_pending = false;
                    self.end_entry();
                    self.pc = 0;
                }
                Op::ClearPrefix => {
                    self.financial_pending = false;
                    self.end_entry();
                    self.transient = Some(Transient::Text(DecimalFloat::padded(self.x.mantissa, 10)));
                }
                Op::Memory => {
                    self.financial_pending = false;
                    self.end_entry();
                    self.transient = Some(Transient::Text(self.memory_text()));
                }
                Op::Compound => {
                    self.financial_pending = false;
                    self.end_entry();
                    self.compound = !self.compound;
                }
                Op::Fn(crate::op::Fn::RunStop) => {
                    self.financial_pending = false;
                    self.end_entry();
                    self.transient = Some(Transient::Line(self.next_line()));
                    self.held_action = Some(HeldAction::Run);
                }
                _ => self.perform(op, false)?,
            }
            Ok(())
        })();
        if let Err(failure) = result {
            match failure {
                CalcError::Code(code) => {
                    self.error = Some(code);
                    self.entering = false;
                }
                _ => {
                    self.entering = false;
                }
            }
        }
    }

    // MARK: - Stack

    /// The line that will execute next: from line 00, line 01.
    pub fn next_line(&self) -> usize {
        if self.pc == 0 {
            1
        } else {
            self.pc
        }
    }

    pub fn end_entry(&mut self) {
        self.entering = false;
    }

    pub fn lift(&mut self) {
        self.t = self.z;
        self.z = self.y;
        self.y = self.x;
    }

    /// A number keyed in or recalled: the stack lifts unless the last operation disabled it.
    pub fn push(&mut self, value: DecimalFloat) {
        if self.lift_enabled {
            self.lift();
        }
        self.x = value;
        self.lift_enabled = true;
    }

    /// The result of a one-number function replaces X.
    pub fn unary(&mut self, result: DecimalFloat) {
        self.last_x = self.x;
        self.x = result;
    }

    /// The result of a two-number function replaces X and Y, and the stack drops.
    pub fn binary(&mut self, result: DecimalFloat) {
        self.last_x = self.x;
        self.x = result;
        self.y = self.z;
        self.z = self.t;
    }

    /// A result rounded to ten digits. Past either end of the range it is held there.
    pub fn rounded(&self, value: Dd) -> DecimalFloat {
        DecimalFloat::rounded_dd(value).0
    }

    // MARK: - Digit entry

    pub fn begin_entry(&mut self) {
        if self.entering {
            return;
        }
        self.push(DecimalFloat::ZERO);
        self.entry = NumberEntry::default();
        self.entering = true;
    }

    pub fn update_entry(&mut self) {
        let (result, overflow) = self.entry.evaluated();
        // A zero has no sign, however it was arrived at.
        if result.is_zero() {
            self.entry.negative = false;
        }
        self.x = result;
        self.lift_enabled = true;
        // A number keyed past either end of the range ends digit entry there, as the
        // largest number or as zero.
        let underflowed = result.is_zero()
            && self.entry.exponent.is_some()
            && self.entry.mantissa.chars().any(|c| c > '0' && c <= '9');
        if overflow || underflowed {
            self.entering = false;
        }
    }

    pub fn enter_digit(&mut self, digit: i32) {
        if self.entering && self.entry.exponent.is_none() && self.entry.digit_count() >= 10 {
            return;
        }
        self.begin_entry();
        if let Some(exponent) = &self.entry.exponent {
            // The digit joins the exponent string, and only its last two digits show.
            let combined = format!("{}{}", exponent, digit);
            self.entry.exponent = Some(combined[combined.len().saturating_sub(2)..].to_string());
        } else {
            self.entry.mantissa.push_str(&digit.to_string());
        }
        self.update_entry();
    }

    pub fn enter_point(&mut self) {
        self.begin_entry();
        if self.entry.exponent.is_some() || self.entry.mantissa.contains('.') {
            return;
        }
        if self.entry.mantissa.is_empty() {
            self.entry.mantissa.push_str("0.");
        } else {
            self.entry.mantissa.push('.');
        }
        self.update_entry();
    }

    /// EEX. With no number keyed in, the mantissa is taken to be 1. It is ignored when the
    /// mantissa has more than seven digits before the point.
    pub fn enter_exponent(&mut self) {
        if self.entering {
            if self.entry.exponent.is_some() {
                return;
            }
            if self.entry.value().is_zero() {
                // An exponent with no mantissa, or a mantissa of zero, is taken to be of 1.
                self.entry.mantissa = "1".to_string();
            } else if self.entry.integer_digit_count() > 7 {
                return;
            }
        } else {
            self.begin_entry();
            self.entry.mantissa = "1".to_string();
        }
        self.entry.exponent = Some("00".to_string());
        self.update_entry();
    }

    pub fn clear_x(&mut self) {
        self.x = DecimalFloat::ZERO;
        self.entering = false;
        self.lift_enabled = false;
    }

    // MARK: - Display

    /// Numbers and program lines with the point and the comma exchanged, after ON `.`.
    fn marked(&self, cells: Vec<LcdCell>) -> Vec<LcdCell> {
        if !self.marks_swapped {
            return cells;
        }
        cells
            .into_iter()
            .map(|cell| LcdCell { char: cell.char, dot: cell.comma, comma: cell.dot })
            .collect()
    }

    /// The number with an exponent: seven digits of the mantissa, cut off and not rounded.
    fn scientific_cells(&self, value: DecimalFloat) -> Vec<LcdCell> {
        let digits = DecimalFloat::padded(value.mantissa, 10);
        let chars: Vec<char> = digits.chars().collect();
        let integer: String = chars.iter().take(1).collect();
        let fraction: String = chars.iter().skip(1).take(6).collect();
        DecimalFloat::layout(
            value.negative,
            &integer,
            &fraction,
            Some((value.exponent < 0, DecimalFloat::padded(value.exponent.unsigned_abs() as u64, 2))),
            true,
        )
    }

    /// The number as the display format shows it. A number that the format would round
    /// to zero is shown with as many more places as it takes not to, and one too small
    /// even for nine places with an exponent.
    pub fn cells_for(&self, value: DecimalFloat) -> Vec<LcdCell> {
        if self.scientific || value.exponent > 9 {
            return self.scientific_cells(value);
        }
        if value.is_zero() {
            return value.cells(Format::Fix, self.places);
        }
        for shown in self.places..=9 {
            if !value.rounded_decimal_places(shown).is_zero() {
                return value.cells(Format::Fix, shown);
            }
        }
        self.scientific_cells(value)
    }

    /// The MEM display: the lines of program memory and the storage registers there are.
    pub fn memory_text(&self) -> String {
        format!(
            "P-{}  r-{}",
            DecimalFloat::padded(self.program.len() as u64, 2),
            DecimalFloat::padded(self.register_count() as u64, 2)
        )
    }

    /// A date with its day of the week, as DATE shows it: 1 is Monday.
    fn cells_for_date(&self, date: &ShownDate) -> Vec<LcdCell> {
        let mut cells = vec![LcdCell::BLANK; Lcd::CELL_COUNT];
        cells[10].char = char::from(b'0' + (date.weekday as u8));
        let year = DecimalFloat::padded(date.year as u64, 4);
        for (offset, digit) in year.chars().enumerate() {
            cells[5 + offset].char = digit;
        }
        let second = DecimalFloat::padded(date.second as u64, 2);
        for (offset, digit) in second.chars().enumerate() {
            cells[3 + offset].char = digit;
        }
        cells[4].comma = true;
        let first: Vec<char> = date.first.to_string().chars().collect();
        for (offset, digit) in first.iter().enumerate() {
            cells[3 - first.len() + offset].char = *digit;
        }
        cells[2].comma = true;
        cells
    }

    /// True while the display should blink: the 12C's "running" does.
    pub fn blinking(&self) -> bool {
        self.is_on && self.running && self.transient.is_none()
    }

    pub fn lcd(&self) -> Lcd {
        let mut display = Lcd::default();
        // Switched on, the display stays blank until ON is let go.
        if !self.is_on || self.waking_with_on.is_some() {
            return display;
        }
        if self.self_test == Some(true) {
            return Lcd::everything_lit();
        }
        let mut shown_line: Option<usize> = None;
        if let Some(Transient::Line(line)) = self.transient {
            shown_line = Some(line);
        }
        display.f = self.entry_keys.last() == Some(&Key::ShiftF);
        display.g = self.entry_keys.last() == Some(&Key::ShiftG);
        display.begin = self.begin;
        display.dmy = self.day_month_year;
        display.complex = self.compound;
        // A line shown in Run mode, by SST or by R/S, does not light PRGM.
        display.prgm = self.program_mode;

        let mut text: Option<String> = None;
        if self.power_error {
            text = Some(" Pr Error".to_string());
        } else if let Some(error) = self.error {
            text = Some(format!(" Error {}", error));
        } else if let Some(Transient::Text(message)) = &self.transient {
            text = Some(message.clone());
        }
        // "R" is the raised r of "running", a different shape from the r in "Error".
        if text.is_none() && self.running && shown_line.is_none() {
            text = Some(" Running".to_string());
        }
        if let Some(text) = text {
            for (index, ch) in text.chars().take(Lcd::CELL_COUNT - 1).enumerate() {
                display.cells[index + 1].char = ch;
            }
        } else if self.program_mode || shown_line.is_some() {
            display.cells = self.marked(self.line_cells(shown_line.unwrap_or(self.pc)));
        } else if let Some(shown_date) = &self.shown_date {
            display.cells = self.marked(self.cells_for_date(shown_date));
        } else if self.entering {
            display.cells = self.marked(self.entry.cells());
        } else {
            display.cells = self.marked(self.cells_for(self.x));
        }
        display
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Presses each key in order, as a person would tap them.
    fn play(keys: &[Key]) -> Calculator {
        let mut calc = Calculator::default();
        for &key in keys {
            calc.press(key);
        }
        calc
    }

    #[test]
    fn two_plus_three_is_five() {
        let calc = play(&[Key::D2, Key::Add, Key::D3, Key::Add]);
        assert_eq!(calc.x, DecimalFloat::from(5));
        // The default display is FIX 2, so the result shows as 5.00.
        assert_eq!(calc.lcd().text(), "5.00");
    }

    #[test]
    fn enter_lifts_the_stack() {
        // 5 ENTER 3 gives x=3, y=5.
        let calc = play(&[Key::D5, Key::Enter, Key::D3]);
        assert_eq!(calc.x, DecimalFloat::from(3));
        assert_eq!(calc.y, DecimalFloat::from(5));
    }

    #[test]
    fn divide_seven_by_two() {
        let calc = play(&[Key::D7, Key::Enter, Key::D2, Key::Divide]);
        // 3.5 is 35 × 10^-1.
        assert_eq!(calc.x, DecimalFloat::make(false, 35, -1).0);
    }

    #[test]
    fn clear_x_empties_the_display() {
        let mut calc = play(&[Key::D8]);
        assert_eq!(calc.x, DecimalFloat::from(8));
        calc.press(Key::Clx);
        assert_eq!(calc.x, DecimalFloat::ZERO);
        // Zero shows as 0.00 under FIX 2.
        assert_eq!(calc.lcd().text(), "0.00");
    }

    #[test]
    fn square_root_of_nine() {
        // g sqrt: ShiftG then Yx.
        let calc = play(&[Key::D9, Key::ShiftG, Key::Yx]);
        assert_eq!(calc.x, DecimalFloat::from(3));
    }

    #[test]
    fn exponent_entry() {
        // 1.5 EEX 2 = 150.
        let calc = play(&[Key::D1, Key::Dot, Key::D5, Key::Eex, Key::D2]);
        assert_eq!(calc.x, DecimalFloat::from(150));
    }
}
