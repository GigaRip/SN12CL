// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! The underside of the calculator: the quick-reference label on the real machine's
//! back. (Port of BackView.swift.) It has worked examples for dates, simple interest,
//! amortization, bonds and depreciation, and where the statistics are kept.

use egui::{Color32, Rect, Vec2};

/// The label is printed in gold.
const INK: Color32 = Color32::from_rgb(227, 222, 194);
const CASE_TOP: Color32 = Color32::from_rgb(34, 34, 34);
const CASE_BOTTOM: Color32 = Color32::from_rgb(20, 20, 20);
const STICKER: Color32 = Color32::from_rgb(11, 11, 11);

/// One worked example: what is given, and the numbered steps that work it out.
struct Example {
    given: &'static [&'static str],
    steps: &'static [(&'static str, &'static str)],
}

/// The label's sections, each with its examples.
const SECTIONS: &[(&str, &[&[Example]])] = &[
    (
        "DATE",
        &[&[
            Example {
                given: &["5/31/81 + 120 = ?", "(31/5/81 + 120 = ?)"],
                steps: &[
                    ("1)", "5.311981 [ENTER] 120"),
                    ("", "(31.051981 [ENTER] 120)"),
                    ("2)", "[g][DATE]"),
                ],
            },
            Example {
                given: &["6/3/83 -> 10/15/84 *", "= ? ADYS"],
                steps: &[
                    ("1)", "6.031983 [ENTER] 10.151984"),
                    ("2)", "[g][ADYS] -> ADYS (365)"),
                    ("(3)", "[x<>y] -> ADYS (360)"),
                ],
            },
        ]],
    ),
    (
        "INT",
        &[&[Example {
            given: &["N = 60 DYS", "I = 7%", "PV = 450"],
            steps: &[
                ("1)", "60 [n] 7 [i] 450 [CHS][PV]"),
                ("2)", "[f][INT] -> INT (360)"),
                ("(3A)", "[+] -> PV + INT (360)"),
                ("(3B)", "[Rdn][x<>y] -> INT (365)"),
            ],
        }]],
    ),
    (
        "AMORT",
        &[&[Example {
            given: &["N = 30", "I = 13.75 %", "PV = 50 000", "PMT's = 12"],
            steps: &[
                ("1)", "30 [g][12x] 13.75 [g][12/div] 50000 [PV]"),
                ("2)", "[PMT] 0 [n]"),
                ("3)", "12 [f][AMORT] -> PMT INT"),
                ("4)", "[x<>y] -> PMT PV"),
            ],
        }]],
    ),
    (
        "BOND",
        &[&[
            Example {
                given: &["YTM = 8.25 %", "COUPON = 6.75 %"],
                steps: &[
                    ("1)", "8.25 [i] 6.75 [PMT]"),
                    ("2)", "4.281982 [ENTER] 6.041996"),
                    ("3)", "[f][PRICE]"),
                ],
            },
            Example {
                given: &["PRICE = 88.5 %", "COUPON = 6.75 %"],
                steps: &[
                    ("1)", "88.5 [PV] 6.75 [PMT]"),
                    ("2)", "4.281982 [ENTER] 6.041996"),
                    ("3)", "[f][YTM]"),
                ],
            },
        ]],
    ),
    (
        "DEPR",
        &[&[Example {
            given: &["COST = 10 000", "SALV = 500", "LIFE = 5 YRS", "% DB = 125", "YR # = 1"],
            steps: &[
                ("1)", "10000 [PV] 500 [FV] 5 [n]"),
                ("(2A)", "1 [f][SL] -> DEP (SL)"),
                ("(2B)", "1 [f][SOYD] -> DEP (SOYD)"),
                ("(2C)", "125 [i] 1 [f][DB] -> DEP (DB)"),
                ("(3)", "[x<>y] -> RDV"),
            ],
        }]],
    ),
];

/// Draws the back label into `rect`.
pub fn draw(ui: &egui::Ui, rect: Rect) {
    let painter = ui.painter();

    // The case.
    vertical_gradient(painter, rect, 6, CASE_TOP, CASE_BOTTOM);
    painter.rect_stroke(rect, 12.0, egui::Stroke::new(1.0_f32, Color32::from_rgb(69, 69, 69)));

    // The printed label: a matte black sticker.
    let sticker = rect.shrink(24.0);
    painter.rect_filled(sticker, 6.0, STICKER);
    painter.rect_stroke(sticker, 6.0, egui::Stroke::new(0.8_f32, Color32::from_rgb(43, 43, 43)));

    draw_sums(painter, sticker);
    draw_examples(ui, painter, sticker);

    // The credit, up the right-hand side.
    painter.text(
        egui::pos2(sticker.max.x - 14.0, sticker.center().y),
        egui::Align2::RIGHT_CENTER,
        "Built with admiration and care by softwarenerd using AI.",
        egui::FontId::proportional(9.0),
        INK,
    );
}

/// The statistics registers: which sum is kept where.
fn draw_sums(painter: &egui::Painter, sticker: Rect) {
    let frame = Rect::from_min_size(
        egui::pos2(sticker.min.x + 16.0, sticker.center().y - 80.0),
        Vec2::new(80.0, 160.0),
    );
    painter.rect_stroke(frame, 2.0, egui::Stroke::new(1.6_f32, INK));
    let header = 22.0;
    painter.line_segment(
        [
            egui::pos2(frame.min.x, frame.min.y + header),
            egui::pos2(frame.max.x, frame.min.y + header),
        ],
        egui::Stroke::new(1.4_f32, INK),
    );
    painter.text(
        egui::pos2(frame.center().x, frame.min.y + header / 2.0),
        egui::Align2::CENTER_CENTER,
        "\u{3a3}",
        egui::FontId::proportional(14.0),
        INK,
    );
    let sums = ["n", "\u{3a3}x", "\u{3a3}x\u{00b2}", "\u{3a3}y", "\u{3a3}y\u{00b2}", "\u{3a3}xy"];
    let row = (frame.height() - header - 8.0) / sums.len() as f32;
    for (index, sum) in sums.iter().enumerate() {
        let y = frame.min.y + header + 4.0 + row * (index as f32 + 0.5);
        painter.text(
            egui::pos2(frame.min.x + 34.0, y),
            egui::Align2::RIGHT_CENTER,
            sum,
            egui::FontId::proportional(10.0),
            INK,
        );
        painter.text(
            egui::pos2(frame.min.x + 52.0, y),
            egui::Align2::LEFT_CENTER,
            format!("R{}", index + 1),
            egui::FontId::proportional(10.0),
            INK,
        );
    }
}

/// The worked examples, one table with a row per section.
fn draw_examples(ui: &egui::Ui, painter: &egui::Painter, sticker: Rect) {
    let left = sticker.min.x + 120.0;
    let right = sticker.max.x - 40.0;
    let top = sticker.min.y + 16.0;
    let pitch = 12.0;
    let section_font = egui::FontId::proportional(9.5);
    let row_font = egui::FontId::proportional(9.0);

    let mut y = top;
    for (name, examples) in SECTIONS {
        let section_top = y;
        for example in examples[0] {
            let rows = example.given.len().max(example.steps.len());
            for (row, given) in example.given.iter().enumerate() {
                painter.text(
                    egui::pos2(left + 90.0, y + pitch * (row as f32 + 0.5)),
                    egui::Align2::LEFT_CENTER,
                    given,
                    row_font.clone(),
                    INK,
                );
            }
            for (row, (number, keys)) in example.steps.iter().enumerate() {
                let at = y + pitch * (row as f32 + 0.5);
                if !number.is_empty() {
                    painter.text(
                        egui::pos2(left + 150.0, at),
                        egui::Align2::LEFT_CENTER,
                        number,
                        row_font.clone(),
                        INK,
                    );
                }
                painter.text(
                    egui::pos2(left + 180.0, at),
                    egui::Align2::LEFT_CENTER,
                    keys,
                    row_font.clone(),
                    INK,
                );
            }
            y += pitch * rows as f32 + 8.0;
        }
        if section_top > top {
            painter.line_segment(
                [egui::pos2(left, section_top - 4.0), egui::pos2(right, section_top - 4.0)],
                egui::Stroke::new(1.0_f32, INK),
            );
        }
        // The section's name reads up the side.
        painter.text(
            egui::pos2(left + 20.0, (section_top + y) / 2.0),
            egui::Align2::CENTER_CENTER,
            *name,
            section_font.clone(),
            INK,
        );
    }

    // The table's border.
    painter.rect_stroke(
        Rect::from_min_max(egui::pos2(left, top - 8.0), egui::pos2(right, y)),
        0.0,
        egui::Stroke::new(1.6_f32, INK),
    );
    let _ = ui;
}

/// Fills `rect` with a vertical gradient, in `bands` steps.
fn vertical_gradient(painter: &egui::Painter, rect: Rect, bands: usize, top: Color32, bottom: Color32) {
    for band in 0..bands {
        let t0 = band as f32 / bands as f32;
        let t1 = (band + 1) as f32 / bands as f32;
        let colour = mix(top, bottom, t0);
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(rect.min.x, rect.min.y + rect.height() * t0),
                egui::pos2(rect.max.x, rect.min.y + rect.height() * t1),
            ),
            0.0,
            colour,
        );
    }
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}