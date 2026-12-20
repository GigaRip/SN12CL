// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! Program instructions and the key sequences they come from. (Port of Operation.swift.)

use crate::calculator::Key;
use crate::decimal::DecimalFloat;
use serde::{Deserialize, Serialize};

/// A function that takes no further keys: one press, or a shift key and one press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fn {
    N,
    I,
    Pv,
    Pmt,
    Fv,
    Power,
    Reciprocal,
    PercentTotal,
    PercentChange,
    Percent,
    RunStop,
    RollDown,
    Swap,
    SigmaPlus,
    Add,
    Subtract,
    Multiply,
    Divide,
    Amortize,
    Interest,
    NetPresentValue,
    Round,
    RateOfReturn,
    BondPrice,
    BondYield,
    StraightLine,
    SumOfYears,
    DecliningBalance,
    ClearSigma,
    ClearFinancial,
    ClearRegisters,
    TwelveTimes,
    TwelveDivide,
    FirstFlow,
    NextFlow,
    FlowCount,
    Date,
    Begin,
    End,
    Sqrt,
    Exp,
    Ln,
    Frac,
    Int,
    DaysBetween,
    DayMonthYear,
    MonthDayYear,
    WeightedMean,
    Pse,
    XLessEqualY,
    XEqualZero,
    LastX,
    XEstimate,
    YEstimate,
    Factorial,
    Mean,
    StandardDeviation,
    SigmaMinus,
}

/// Key → Fn for an unshifted press.
const PLAIN: &[(Key, Fn)] = &[
    (Key::N, Fn::N),
    (Key::I, Fn::I),
    (Key::Pv, Fn::Pv),
    (Key::Pmt, Fn::Pmt),
    (Key::Fv, Fn::Fv),
    (Key::Yx, Fn::Power),
    (Key::Inv, Fn::Reciprocal),
    (Key::PercentT, Fn::PercentTotal),
    (Key::DeltaPercent, Fn::PercentChange),
    (Key::Percent, Fn::Percent),
    (Key::Rs, Fn::RunStop),
    (Key::RollDown, Fn::RollDown),
    (Key::Swap, Fn::Swap),
    (Key::SigmaPlus, Fn::SigmaPlus),
    (Key::Add, Fn::Add),
    (Key::Subtract, Fn::Subtract),
    (Key::Multiply, Fn::Multiply),
    (Key::Divide, Fn::Divide),
];

/// Key → Fn for a gold (f) shifted press.
const GOLD: &[(Key, Fn)] = &[
    (Key::N, Fn::Amortize),
    (Key::I, Fn::Interest),
    (Key::Pv, Fn::NetPresentValue),
    (Key::Pmt, Fn::Round),
    (Key::Fv, Fn::RateOfReturn),
    (Key::Yx, Fn::BondPrice),
    (Key::Inv, Fn::BondYield),
    (Key::PercentT, Fn::StraightLine),
    (Key::DeltaPercent, Fn::SumOfYears),
    (Key::Percent, Fn::DecliningBalance),
    (Key::Sst, Fn::ClearSigma),
    (Key::Swap, Fn::ClearFinancial),
    (Key::Clx, Fn::ClearRegisters),
];

/// Key → Fn for a blue (g) shifted press.
const BLUE: &[(Key, Fn)] = &[
    (Key::N, Fn::TwelveTimes),
    (Key::I, Fn::TwelveDivide),
    (Key::Pv, Fn::FirstFlow),
    (Key::Pmt, Fn::NextFlow),
    (Key::Fv, Fn::FlowCount),
    (Key::Chs, Fn::Date),
    (Key::D7, Fn::Begin),
    (Key::D8, Fn::End),
    (Key::Yx, Fn::Sqrt),
    (Key::Inv, Fn::Exp),
    (Key::PercentT, Fn::Ln),
    (Key::DeltaPercent, Fn::Frac),
    (Key::Percent, Fn::Int),
    (Key::Eex, Fn::DaysBetween),
    (Key::D4, Fn::DayMonthYear),
    (Key::D5, Fn::MonthDayYear),
    (Key::D6, Fn::WeightedMean),
    (Key::Rs, Fn::Pse),
    (Key::Swap, Fn::XLessEqualY),
    (Key::Clx, Fn::XEqualZero),
    (Key::Enter, Fn::LastX),
    (Key::D1, Fn::XEstimate),
    (Key::D2, Fn::YEstimate),
    (Key::D3, Fn::Factorial),
    (Key::D0, Fn::Mean),
    (Key::Dot, Fn::StandardDeviation),
    (Key::SigmaPlus, Fn::SigmaMinus),
];

impl Fn {
    /// The function an unshifted press of `key` performs.
    pub fn plain(key: Key) -> Option<Fn> {
        PLAIN.iter().find(|(k, _)| *k == key).map(|(_, f)| *f)
    }

    /// The function a gold (f) shifted press of `key` performs.
    pub fn gold(key: Key) -> Option<Fn> {
        GOLD.iter().find(|(k, _)| *k == key).map(|(_, f)| *f)
    }

    /// The function a blue (g) shifted press of `key` performs.
    pub fn blue(key: Key) -> Option<Fn> {
        BLUE.iter().find(|(k, _)| *k == key).map(|(_, f)| *f)
    }

    /// The keycodes this function's keys show in a program listing. Each function
    /// belongs to exactly one shift table, so the prefix comes from that table.
    pub fn codes(self) -> Vec<String> {
        for (table, prefix) in [(PLAIN, None), (GOLD, Some("42")), (BLUE, Some("43"))] {
            if let Some(&(key, _)) = table.iter().find(|(_, f)| *f == self) {
                let keycode = key.keycode();
                return match prefix {
                    None => vec![keycode],
                    Some(p) => {
                        // A digit key under a shift key takes two positions, the digit after a space.
                        let second = if key.digit().is_some() {
                            format!(" {}", keycode)
                        } else {
                            keycode
                        };
                        vec![p.to_string(), second]
                    }
                };
            }
        }
        vec![]
    }

    /// 0 to 4 for the five financial keys.
    pub fn financial(self) -> Option<usize> {
        match self {
            Fn::N => Some(0),
            Fn::I => Some(1),
            Fn::Pv => Some(2),
            Fn::Pmt => Some(3),
            Fn::Fv => Some(4),
            _ => None,
        }
    }
}

/// The arithmetic a STO can do on a register.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Arithmetic {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Arithmetic {
    pub fn keys(key: Key) -> Option<Arithmetic> {
        match key {
            Key::Add => Some(Arithmetic::Add),
            Key::Subtract => Some(Arithmetic::Subtract),
            Key::Multiply => Some(Arithmetic::Multiply),
            Key::Divide => Some(Arithmetic::Divide),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Arithmetic::Add => "40",
            Arithmetic::Subtract => "30",
            Arithmetic::Multiply => "20",
            Arithmetic::Divide => "10",
        }
    }
}

/// One instruction: what a program line holds, or what a key sequence does at once.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Op {
    Digit(u8),
    Dot,
    Eex,
    Chs,
    Enter,
    Clx,
    Fn(Fn),
    /// R0 to R9 are 0 to 9, and R.0 to R.9 are 10 to 19.
    Sto(usize, Option<Arithmetic>),
    Rcl(usize),
    /// n, i, PV, PMT and FV are 0 to 4.
    StoFinancial(usize),
    RclFinancial(usize),
    /// RCL g CFj and RCL g Nj.
    RclFlow,
    RclFlowCount,
    /// RCL g 12× and RCL g 12÷: n as years, and i as a yearly rate.
    RclYears,
    RclYearlyRate,
    Fix(i32),
    Sci,
    Gto(usize),
    // These are never program lines.
    GotoLine(usize),
    Sst,
    Bst,
    ProgramMode,
    ClearProgram,
    ClearPrefix,
    Memory,
    Compound,
}

/// What the keys pressed so far amount to.
#[derive(Clone, Debug, PartialEq)]
pub enum Parse {
    Incomplete,
    Invalid,
    Op(Op),
}

impl Op {
    /// True for the instructions that act at once in Program mode and are never recorded.
    pub fn is_immediate(self) -> bool {
        match self {
            Op::GotoLine(_) | Op::Sst | Op::Bst | Op::ProgramMode | Op::ClearProgram | Op::ClearPrefix | Op::Memory | Op::Compound => true,
            // D.MY and M.DY are set at once, even in Program mode.
            Op::Fn(Fn::DayMonthYear) | Op::Fn(Fn::MonthDayYear) => true,
            // So is CLEAR REG carried out.
            Op::Fn(Fn::ClearRegisters) => true,
            _ => false,
        }
    }

    /// The keycodes a program line shows.
    pub fn codes(self) -> Vec<String> {
        match self {
            Op::Digit(digit) => vec![digit.to_string()],
            Op::Dot => vec!["48".to_string()],
            Op::Eex => vec!["26".to_string()],
            Op::Chs => vec!["16".to_string()],
            Op::Enter => vec!["36".to_string()],
            Op::Clx => vec!["35".to_string()],
            Op::Fn(f) => f.codes(),
            Op::Sto(register, arithmetic) => {
                if let Some(arithmetic) = arithmetic {
                    vec!["44".to_string(), arithmetic.code().to_string(), register.to_string()]
                } else if register < 10 {
                    vec!["44".to_string(), register.to_string()]
                } else {
                    vec!["44".to_string(), "48".to_string(), (register - 10).to_string()]
                }
            }
            Op::Rcl(register) => {
                if register < 10 {
                    vec!["45".to_string(), register.to_string()]
                } else {
                    vec!["45".to_string(), "48".to_string(), (register - 10).to_string()]
                }
            }
            Op::StoFinancial(index) => vec!["44".to_string(), (11 + index).to_string()],
            Op::RclFinancial(index) => vec!["45".to_string(), (11 + index).to_string()],
            Op::RclYears => vec!["45".to_string(), "43".to_string(), "11".to_string()],
            Op::RclYearlyRate => vec!["45".to_string(), "43".to_string(), "12".to_string()],
            Op::RclFlow => vec!["45".to_string(), "43".to_string(), "14".to_string()],
            Op::RclFlowCount => vec!["45".to_string(), "43".to_string(), "15".to_string()],
            Op::Fix(places) => vec!["42".to_string(), places.to_string()],
            Op::Sci => vec!["42".to_string(), "48".to_string()],
            Op::Gto(line) => vec!["43".to_string(), "33".to_string(), DecimalFloat::padded(line as u64, 2)],
            _ => vec![],
        }
    }

    /// What the keys pressed so far amount to.
    pub fn classify(keys: &[Key]) -> Parse {
        let Some(&first) = keys.first() else {
            return Parse::Incomplete;
        };
        let rest = &keys[1..];
        match first {
            Key::ShiftF => {
                let Some(&key) = rest.first() else {
                    return Parse::Incomplete;
                };
                if let Some(f) = Fn::gold(key) {
                    return Parse::Op(Op::Fn(f));
                }
                if let Some(digit) = key.digit() {
                    return Parse::Op(Op::Fix(digit as i32));
                }
                match key {
                    Key::Dot => Parse::Op(Op::Sci),
                    Key::Rs => Parse::Op(Op::ProgramMode),
                    Key::RollDown => Parse::Op(Op::ClearProgram),
                    Key::Enter => Parse::Op(Op::ClearPrefix),
                    _ => Parse::Invalid,
                }
            }
            Key::ShiftG => {
                let Some(&key) = rest.first() else {
                    return Parse::Incomplete;
                };
                if key == Key::RollDown {
                    return Op::goto_line(&rest[1..]);
                }
                if let Some(f) = Fn::blue(key) {
                    return Parse::Op(Op::Fn(f));
                }
                match key {
                    Key::Sst => Parse::Op(Op::Bst),
                    Key::D9 => Parse::Op(Op::Memory),
                    _ => Parse::Invalid,
                }
            }
            Key::Sto => {
                let Some(&key) = rest.first() else {
                    return Parse::Incomplete;
                };
                if let Some(digit) = key.digit() {
                    return Parse::Op(Op::Sto(digit as usize, None));
                }
                if let Some(index) = key.financial() {
                    return Parse::Op(Op::StoFinancial(index));
                }
                if key == Key::Eex {
                    return Parse::Op(Op::Compound);
                }
                if key == Key::Dot {
                    if rest.len() < 2 {
                        return Parse::Incomplete;
                    }
                    return match rest[1].digit() {
                        Some(digit) => Parse::Op(Op::Sto(10 + digit as usize, None)),
                        None => Parse::Invalid,
                    };
                }
                if let Some(arithmetic) = Arithmetic::keys(key) {
                    if rest.len() < 2 {
                        return Parse::Incomplete;
                    }
                    if let Some(digit) = rest[1].digit() {
                        return Parse::Op(Op::Sto(digit as usize, Some(arithmetic)));
                    }
                    // R.0 to R.9 take no storage arithmetic, and the point alone is refused.
                    if rest[1] == Key::Dot {
                        return Parse::Op(Op::Sto(10, Some(arithmetic)));
                    }
                    return Parse::Invalid;
                }
                Parse::Invalid
            }
            Key::Rcl => {
                let Some(&key) = rest.first() else {
                    return Parse::Incomplete;
                };
                if let Some(digit) = key.digit() {
                    return Parse::Op(Op::Rcl(digit as usize));
                }
                if let Some(index) = key.financial() {
                    return Parse::Op(Op::RclFinancial(index));
                }
                if key == Key::Dot {
                    if rest.len() < 2 {
                        return Parse::Incomplete;
                    }
                    return match rest[1].digit() {
                        Some(digit) => Parse::Op(Op::Rcl(10 + digit as usize)),
                        None => Parse::Invalid,
                    };
                }
                if key == Key::ShiftG {
                    if rest.len() < 2 {
                        return Parse::Incomplete;
                    }
                    match rest[1] {
                        Key::N => Parse::Op(Op::RclYears),
                        Key::I => Parse::Op(Op::RclYearlyRate),
                        Key::Pmt => Parse::Op(Op::RclFlow),
                        Key::Fv => Parse::Op(Op::RclFlowCount),
                        _ => Parse::Invalid,
                    }
                } else {
                    Parse::Invalid
                }
            }
            _ => {
                if !rest.is_empty() {
                    return Parse::Invalid;
                }
                if let Some(digit) = first.digit() {
                    return Parse::Op(Op::Digit(digit));
                }
                if let Some(f) = Fn::plain(first) {
                    return Parse::Op(Op::Fn(f));
                }
                match first {
                    Key::Dot => Parse::Op(Op::Dot),
                    Key::Eex => Parse::Op(Op::Eex),
                    Key::Chs => Parse::Op(Op::Chs),
                    Key::Enter => Parse::Op(Op::Enter),
                    Key::Clx => Parse::Op(Op::Clx),
                    Key::Sst => Parse::Op(Op::Sst),
                    _ => Parse::Invalid,
                }
            }
        }
    }

    /// g GTO and two digits, or g GTO, the point and two digits to go to a line by hand.
    fn goto_line(keys: &[Key]) -> Parse {
        let mut digits: Vec<Key> = keys.to_vec();
        let by_hand = digits.first() == Some(&Key::Dot);
        if by_hand {
            digits.remove(0);
        }
        if !digits.iter().all(|k| k.digit().is_some()) {
            return Parse::Invalid;
        }
        if digits.len() != 2 {
            return if digits.len() < 2 { Parse::Incomplete } else { Parse::Invalid };
        }
        let tens = digits[0].digit().unwrap();
        let units = digits[1].digit().unwrap();
        let line = (tens as usize) * 10 + (units as usize);
        Parse::Op(if by_hand { Op::GotoLine(line) } else { Op::Gto(line) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_single_keys() {
        assert_eq!(Op::classify(&[Key::D7]), Parse::Op(Op::Digit(7)));
        assert_eq!(Op::classify(&[Key::Add]), Parse::Op(Op::Fn(Fn::Add)));
        assert_eq!(Op::classify(&[Key::Dot]), Parse::Op(Op::Dot));
        assert_eq!(Op::classify(&[]), Parse::Incomplete);
    }

    #[test]
    fn classify_shifted_keys() {
        assert_eq!(Op::classify(&[Key::ShiftF, Key::N]), Parse::Op(Op::Fn(Fn::Amortize)));
        assert_eq!(Op::classify(&[Key::ShiftF, Key::D3]), Parse::Op(Op::Fix(3)));
        assert_eq!(Op::classify(&[Key::ShiftG, Key::Yx]), Parse::Op(Op::Fn(Fn::Sqrt)));
        assert_eq!(Op::classify(&[Key::ShiftG, Key::RollDown, Key::D1, Key::D2]), Parse::Op(Op::Gto(12)));
        assert_eq!(Op::classify(&[Key::ShiftG, Key::RollDown, Key::Dot, Key::D1, Key::D2]), Parse::Op(Op::GotoLine(12)));
        assert_eq!(Op::classify(&[Key::ShiftF]), Parse::Incomplete);
    }

    #[test]
    fn classify_storage_keys() {
        assert_eq!(Op::classify(&[Key::Sto, Key::D3]), Parse::Op(Op::Sto(3, None)));
        assert_eq!(Op::classify(&[Key::Sto, Key::Dot, Key::D5]), Parse::Op(Op::Sto(15, None)));
        assert_eq!(Op::classify(&[Key::Sto, Key::Add, Key::D3]), Parse::Op(Op::Sto(3, Some(Arithmetic::Add))));
        assert_eq!(Op::classify(&[Key::Sto, Key::Pv]), Parse::Op(Op::StoFinancial(2)));
        assert_eq!(Op::classify(&[Key::Rcl, Key::Dot, Key::D5]), Parse::Op(Op::Rcl(15)));
        assert_eq!(Op::classify(&[Key::Rcl, Key::ShiftG, Key::N]), Parse::Op(Op::RclYears));
    }

    #[test]
    fn fn_codes_match_keycodes() {
        // f n = AMORT: gold prefix 42 then the n key's row-column code 11.
        assert_eq!(Fn::Amortize.codes(), vec!["42", "11"]);
        // g 7 = BEGIN: blue prefix 43 then a space and the digit.
        assert_eq!(Fn::Begin.codes(), vec!["43", " 7"]);
        // yx = POWER: plain, just the keycode 21.
        assert_eq!(Fn::Power.codes(), vec!["21"]);
    }

    #[test]
    fn op_codes() {
        assert_eq!(Op::Sto(15, None).codes(), vec!["44", "48", "5"]);
        assert_eq!(Op::Gto(7).codes(), vec!["43", "33", "07"]);
        assert_eq!(Op::Fix(2).codes(), vec!["42", "2"]);
    }
}
