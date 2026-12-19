// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! Legends and grid position for one key on the 4 × 10 keyboard. (Port of
//! KeyLayout.swift.)
//!
//! The legend strings keep the original's markup so the two can be diffed side by
//! side; `simplify` turns that markup into plain text egui can draw.

use sn12c::calculator::Key;

/// One key's legends and grid position.
pub struct KeySpec {
    pub key: Key,
    /// The main legend, printed on the key's top face.
    pub label: &'static str,
    /// The gold f-shift legend, above the key.
    pub f_label: Option<&'static str>,
    /// The blue g-shift legend, on the key's slanted front face.
    pub g_label: Option<&'static str>,
    pub row: usize,
    pub col: usize,
}

const fn spec(
    key: Key,
    label: &'static str,
    f_label: Option<&'static str>,
    g_label: Option<&'static str>,
    row: usize,
    col: usize,
) -> KeySpec {
    KeySpec {
        key,
        label,
        f_label,
        g_label,
        row,
        col,
    }
}

/// A gold bracket grouping several f-shifted legends: BOND, DEPRECIATION and CLEAR.
pub struct KeyGroup {
    pub title: &'static str,
    pub row: usize,
    pub first_col: usize,
    pub last_col: usize,
}

/// The 39 keys, in the HP-12C arrangement.
pub const KEYS: &[KeySpec] = &[
    spec(Key::N, "n", Some("AMORT"), Some("12×"), 0, 0),
    spec(Key::I, "i", Some("INT"), Some("12÷"), 0, 1),
    spec(Key::Pv, "PV", Some("NPV"), Some("CFo"), 0, 2),
    spec(Key::Pmt, "PMT", Some("RND"), Some("CFj"), 0, 3),
    spec(Key::Fv, "FV", Some("IRR"), Some("Nj"), 0, 4),
    spec(Key::Chs, "CHS", None, Some("DATE"), 0, 5),
    spec(Key::D7, "7", None, Some("BEG"), 0, 6),
    spec(Key::D8, "8", None, Some("END"), 0, 7),
    spec(Key::D9, "9", None, Some("MEM"), 0, 8),
    spec(Key::Divide, "÷", None, None, 0, 9),
    spec(Key::Yx, "«y»<x>", Some("PRICE"), Some("√{x}"), 1, 0),
    spec(Key::Inv, "1/«x»", Some("YTM"), Some("{e}<x>"), 1, 1),
    spec(Key::PercentT, "%T", Some("SL"), Some("LN"), 1, 2),
    spec(Key::DeltaPercent, "Δ%", Some("SOYD"), Some("FRAC"), 1, 3),
    spec(Key::Percent, "%", Some("DB"), Some("INTG"), 1, 4),
    spec(Key::Eex, "EEX", None, Some("ΔDYS"), 1, 5),
    spec(Key::D4, "4", None, Some("D.MY"), 1, 6),
    spec(Key::D5, "5", None, Some("M.DY"), 1, 7),
    spec(Key::D6, "6", None, Some("{x̄}\u{2009}w"), 1, 8),
    spec(Key::Multiply, "×", None, None, 1, 9),
    spec(Key::Rs, "R/S", Some("P/R"), Some("PSE"), 2, 0),
    spec(Key::Sst, "SST", Some("Σ"), Some("BST"), 2, 1),
    spec(Key::RollDown, "R↓", Some("PRGM"), Some("GTO"), 2, 2),
    spec(Key::Swap, "«x»≷«y»", Some("FIN"), Some("‹x›≤‹y›"), 2, 3),
    spec(Key::Clx, "CL\u{200A}‹x›", Some("REG"), Some("‹x›=0"), 2, 4),
    spec(Key::Enter, "ENTER", Some("PREFIX"), Some("LST\u{200A}‹x›"), 2, 5),
    spec(Key::D1, "1", None, Some("{x̂}\u{2009},\u{2009}{r}"), 2, 6),
    spec(Key::D2, "2", None, Some("{ŷ}\u{2009},\u{2009}{r}"), 2, 7),
    spec(Key::D3, "3", None, Some("~n!~"), 2, 8),
    spec(Key::Subtract, "−", None, None, 2, 9),
    spec(Key::On, "ON", None, None, 3, 0),
    spec(Key::ShiftF, "f", None, None, 3, 1),
    spec(Key::ShiftG, "g", None, None, 3, 2),
    spec(Key::Sto, "STO", None, None, 3, 3),
    spec(Key::Rcl, "RCL", None, None, 3, 4),
    spec(Key::D0, "0", None, Some("{x̄}"), 3, 6),
    spec(Key::Dot, "•", None, Some("s"), 3, 7),
    spec(Key::SigmaPlus, "Σ+", None, Some("Σ−"), 3, 8),
    spec(Key::Add, "+", None, None, 3, 9),
];

/// The gold brackets, as the original prints them.
pub const GROUPS: &[KeyGroup] = &[
    KeyGroup {
        title: "BOND",
        row: 1,
        first_col: 0,
        last_col: 1,
    },
    KeyGroup {
        title: "DEPRECIATION",
        row: 1,
        first_col: 2,
        last_col: 4,
    },
    KeyGroup {
        title: "CLEAR",
        row: 2,
        first_col: 1,
        last_col: 5,
    },
];

/// Turns a legend's markup into plain text egui can draw.
///
/// The original sets variables in italic serif and powers raised or lowered; egui has
/// one face, so the markup's braces and angle brackets are dropped, a raised power is
/// written with a superscript character, and the special symbols are written the way
/// the key is named in the handbook.
pub fn simplify(markup: &str) -> String {
    let mut out = String::new();
    let mut chars = markup.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // Markup delimiters carry no lettering of their own.
            '{' | '}' | '«' | '»' | '‹' | '›' | '[' | ']' | '|' | '~' => {}
            // A raised power, `<x>`, becomes a superscript character.
            '<' => {
                let mut power = String::new();
                for ch in chars.by_ref() {
                    if ch == '>' {
                        break;
                    }
                    power.push(ch);
                }
                out.push_str(&superscript(&power));
            }
            '>' => {}
            // Thin and hair spaces become ordinary spaces.
            '\u{2009}' | '\u{200A}' => out.push(' '),
            // The exchange sign is drawn in the original; the handbook calls it x<>y.
            '≷' => out.push_str("<>"),
            // A radical over a group keeps its bar but drops the braces.
            '√' => {
                out.push('√');
                if chars.peek() == Some(&'{') {
                    chars.next();
                }
            }
            _ => out.push(c),
        }
    }
    // Collapse the spaces the markup's thin spaces left around a lone variable.
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The superscript form of a power's body, for the powers the 12C's legends use.
fn superscript(body: &str) -> &'static str {
    match body {
        "x" => "ˣ",
        "y" => "ʸ",
        "2" => "²",
        "-1" => "⁻¹",
        _ => "^",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_thirty_nine_keys() {
        assert_eq!(KEYS.len(), 39);
    }

    #[test]
    fn markup_becomes_plain_text() {
        assert_eq!(simplify("«y»<x>"), "yˣ");
        assert_eq!(simplify("{e}<x>"), "eˣ");
        assert_eq!(simplify("1/«x»"), "1/x");
        assert_eq!(simplify("√{x}"), "√x");
        assert_eq!(simplify("«x»≷«y»"), "x<>y");
        assert_eq!(simplify("Δ%"), "Δ%");
        assert_eq!(simplify("R↓"), "R↓");
        assert_eq!(simplify("~n!~"), "n!");
    }
}