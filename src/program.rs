// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! Keystroke programming: memory, editing, and execution. (Port of
//! Calculator+Program.swift.)

use crate::calculator::{Calculator, INITIAL_LINES, LINES_PER_REGISTER, MAXIMUM_LINES, Transient};
use crate::decimal::DecimalFloat;
use crate::op::{Fn, Op};
use crate::{Lcd, LcdCell};

impl Calculator {
    // MARK: - Program mode: keying in and editing

    /// Records an instruction, or carries out one of the functions that edit the program.
    pub fn program_entry(&mut self, op: Op) -> bool {
        match op {
            Op::ProgramMode => {
                // Leaving Program mode goes back to line 00.
                self.program_mode = false;
                self.pc = 0;
            }
            Op::Sst => {
                self.pc = if self.pc >= self.program.len() { 0 } else { self.pc + 1 };
            }
            Op::Bst => {
                self.pc = if self.pc == 0 { self.program.len() } else { self.pc - 1 };
            }
            Op::GotoLine(line) => {
                if line > self.program.len() {
                    self.error = Some(4);
                    return true;
                }
                self.pc = line;
            }
            Op::ClearProgram => {
                self.program = vec![Op::Gto(0); INITIAL_LINES];
                self.pc = 0;
            }
            Op::ClearPrefix => {}
            Op::Memory => {
                self.transient = Some(Transient::Text(self.memory_text()));
            }
            Op::Compound => {
                self.compound = !self.compound;
            }
            Op::Fn(Fn::DayMonthYear) => {
                self.day_month_year = true;
            }
            Op::Fn(Fn::MonthDayYear) => {
                self.day_month_year = false;
            }
            Op::Fn(Fn::ClearRegisters) => {
                let _ = self.perform(op, false);
            }
            Op::Sto(register, Some(_)) if register > 4 => {
                // Storage arithmetic on a register that cannot take it is refused as it is keyed.
                self.error = Some(4);
            }
            _ => {
                if self.pc >= self.program.len() {
                    // The next seven lines take the highest storage register there still is.
                    if self.program.len() >= MAXIMUM_LINES {
                        self.error = Some(4);
                        return true;
                    }
                    let index = self.register_count() - 1;
                    self.registers[index] = DecimalFloat::ZERO;
                    self.program.extend(std::iter::repeat(Op::Gto(0)).take(LINES_PER_REGISTER));
                }
                self.pc += 1;
                self.program[self.pc - 1] = op;
            }
        }
        true
    }

    // MARK: - Running

    /// Runs the program until it stops, for the tools that play key sequences.
    pub fn run(&mut self, max_steps: usize) {
        let mut steps = 0;
        while self.running && steps < max_steps {
            self.step();
            steps += 1;
        }
    }

    /// Runs the program until it stops, with the default step limit.
    pub fn run_default(&mut self) {
        self.run(5_000_000);
    }

    /// Executes the next line.
    pub fn step(&mut self) {
        self.pausing = false;
        let line = self.next_line();
        if line > self.program.len() {
            self.pc = 0;
            self.running = false;
            return;
        }
        self.pc = line + 1;
        let result: Result<(), crate::calculator::CalcError> = (|| {
            match self.program[line - 1] {
                Op::Gto(target) => {
                    self.financial_pending = false;
                    self.end_entry();
                    // A running program sent to the line after the last one has reached the
                    // end of memory. Any other line that is not there is an error.
                    if !(target <= self.program.len() || (self.running && target == self.program.len() + 1))
                    {
                        return Err(crate::calculator::CalcError::Code(4));
                    }
                    self.pc = target;
                    // GTO 00 is how a program ends.
                    if target == 0 {
                        self.running = false;
                    }
                }
                Op::Fn(Fn::RunStop) => {
                    self.financial_pending = false;
                    self.end_entry();
                    self.running = false;
                }
                op => self.perform(op, true)?,
            }
            Ok(())
        })();
        if let Err(failure) = result {
            if let crate::calculator::CalcError::Code(code) = failure {
                self.error = Some(code);
            }
        }
        if self.error.is_some() {
            // A running program stops on the line that failed. A line stepped by hand is passed.
            if self.running {
                self.pc = line;
            }
            self.running = false;
            self.entering = false;
        }
        // Past the last line is the top of memory, where a program stops.
        if self.pc > self.program.len() {
            // A program that runs off the end stops with its number finished. A line
            // stepped by hand leaves a number open.
            if self.running {
                self.end_entry();
            }
            self.pc = 0;
            self.running = false;
        }
    }

    /// Passes over the next line, as a conditional test that fails does. Skipping from
    /// the last line passes over line 00, where a program would stop, and goes on at 01.
    pub fn skip_line(&mut self) {
        self.pc = if self.pc == self.program.len() + 1 { 1 } else { self.pc + 1 };
    }

    // MARK: - Program lines

    /// A line as Program mode shows it: its number, a dash and its keycodes.
    pub fn line_cells(&self, line: usize) -> Vec<LcdCell> {
        let mut cells = vec![LcdCell::default(); Lcd::CELL_COUNT];
        let prefix = format!("{}-", DecimalFloat::padded(line as u64, 2));
        for (index, character) in prefix.chars().enumerate() {
            cells[index + 1].char = character;
        }
        if line == 0 || line > self.program.len() {
            return cells;
        }
        let codes = self.program[line - 1].codes();
        let Some(first) = codes.first() else { return cells };
        let mut text = codes.join(" ");
        let mut comma_at: Option<isize> = None;
        if text.chars().count() > 7 {
            // Three two-digit codes have no room for both blanks: a comma joins the first two.
            text = format!("{}{}", first, codes[1..].join(" "));
            comma_at = Some(
                Lcd::CELL_COUNT as isize
                    - text.chars().count() as isize
                    + first.chars().count() as isize
                    - 1,
            );
        }
        let text_len = text.chars().count();
        for (offset, character) in text.chars().enumerate() {
            let index = Lcd::CELL_COUNT as isize - text_len as isize + offset as isize;
            if index >= 0 && (index as usize) < Lcd::CELL_COUNT {
                cells[index as usize].char = character;
            }
        }
        if let Some(comma_at) = comma_at {
            if comma_at >= 0 && (comma_at as usize) < Lcd::CELL_COUNT {
                cells[comma_at as usize].comma = true;
            }
        }
        cells
    }
}