// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! Key legends set from the markup in `layout`. (Port of `Legend` and `LegendText`
//! in KeyView.swift.)
//!
//! Markup: `{x}` italic serif variable, `«x»` the heavier serif of a key face,
//! `‹x›` a large serif letter, `<x>` a raised power, `[n]` a subscript, `~n!~` a
//! slanted sans. Several symbols are drawn as shapes, because no font has the
//! Voyager forms: `≷` (exchange), `↓` / `↑` (solid arrows), `Δ`, `≤`, `=`, one
//! over (`1/`), `√{x}` (a radical with its bar) and the barred and hatted x and y.
//!
//! The Mac app sets the legends in Helvetica, Helvetica Neue, Times and Georgia.
//! Liberation Sans and Serif, bundled with the app, are metric clones of Helvetica
//! and Times; Gelasio is one of Georgia. All are under the SIL Open Font License.

use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontFamily, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// The faces the legends are set in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    /// Helvetica, Helvetica Neue.
    Sans,
    /// Helvetica-Bold.
    SansBold,
    /// Helvetica Neue Medium, which Liberation has no cut of: the regular face,
    /// struck twice to land between Regular and Bold.
    SansMedium,
    /// Helvetica-BoldOblique.
    SansBoldItalic,
    /// Times New Roman Bold Italic.
    SerifBoldItalic,
    /// Georgia Bold Italic: the heavy, low-contrast letters of the key faces and
    /// of a power's base (Gelasio).
    GeorgiaBoldItalic,
    /// Times New Roman Bold (the sigma).
    SerifBold,
}

impl Face {
    fn name(self) -> &'static str {
        match self {
            Face::Sans => "sans",
            Face::SansBold => "sans-bold",
            Face::SansMedium => "sans-medium",
            Face::SansBoldItalic => "sans-bold-italic",
            Face::SerifBoldItalic => "serif-bold-italic",
            Face::SerifBold => "serif-bold",
            Face::GeorgiaBoldItalic => "georgia-bold-italic",
        }
    }
}

/// A font of one of the legend faces.
pub fn font(face: Face, size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(face.name().into()))
}

/// Registers the bundled faces with egui. Each named family falls back to egui's
/// own fonts for any glyph it lacks; the proportional family, used by the back
/// label, leads with Liberation Sans in place of egui's Ubuntu-Light.
pub fn install(ctx: &egui::Context) {
    const FACES: &[(Face, &[u8])] = &[
        (Face::Sans, include_bytes!("../../assets/fonts/LiberationSans-Regular.ttf")),
        (Face::SansBold, include_bytes!("../../assets/fonts/LiberationSans-Bold.ttf")),
        (Face::SansMedium, include_bytes!("../../assets/fonts/LiberationSans-Regular.ttf")),
        (
            Face::SansBoldItalic,
            include_bytes!("../../assets/fonts/LiberationSans-BoldItalic.ttf"),
        ),
        (
            Face::SerifBoldItalic,
            include_bytes!("../../assets/fonts/LiberationSerif-BoldItalic.ttf"),
        ),
        (Face::SerifBold, include_bytes!("../../assets/fonts/LiberationSerif-Bold.ttf")),
        (
            Face::GeorgiaBoldItalic,
            include_bytes!("../../assets/fonts/Gelasio-BoldItalic.ttf"),
        ),
    ];
    let mut defs = egui::FontDefinitions::default();
    let fallbacks = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for (face, bytes) in FACES {
        defs.font_data
            .insert(face.name().to_owned(), egui::FontData::from_static(bytes));
        let mut list = vec![face.name().to_owned()];
        list.extend(fallbacks.iter().cloned());
        defs.families.insert(FontFamily::Name(face.name().into()), list);
    }
    if let Some(list) = defs.families.get_mut(&FontFamily::Proportional) {
        list.insert(0, Face::Sans.name().to_owned());
    }
    ctx.set_fonts(defs);
}

/// A legend's weight, after `Legend.Weight`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    #[allow(dead_code)]
    Regular,
    Medium,
    Bold,
}

impl Weight {
    fn face(self) -> Face {
        match self {
            Weight::Regular => Face::Sans,
            Weight::Medium => Face::SansMedium,
            Weight::Bold => Face::SansBold,
        }
    }
}


/// A run of text in one font, raised (or, negative, lowered) off the baseline.
struct Run {
    text: String,
    font: FontId,
    raise: f32,
    kern: f32,
}

/// How far, as a fraction of the font size, a serif legend is struck a second
/// time to the right, standing in for the stem thickening macOS gives text.
const EMBOLDEN: f32 = 0.025;

/// How far, as a fraction of its size, a run in this font is struck again: the
/// serif faces a little, the stand-in medium more, so it reads as a medium.
fn embolden(font: &FontId) -> f32 {
    let FontFamily::Name(name) = &font.family else { return 0.0 };
    if name.as_ref() == Face::SansMedium.name() {
        MEDIUM
    } else if [Face::GeorgiaBoldItalic, Face::SerifBoldItalic, Face::SerifBold]
        .iter()
        .any(|face| face.name() == name.as_ref())
    {
        EMBOLDEN
    } else {
        0.0
    }
}

/// How far the regular sans is struck again to stand in for a medium weight.
const MEDIUM: f32 = 0.04;

/// Port of `Legend.text`: the styled runs for a piece of markup.
fn runs(markup: &str, size: f32, weight: Weight, tracking: f32) -> Vec<Run> {
    let base = weight.face();
    let mut result = vec![];
    let mut run = String::new();
    let mut style = ' ';

    let flush = |run: &mut String, style: char, result: &mut Vec<Run>| {
        if run.is_empty() {
            return;
        }
        let mut raise = 0.0;
        let font = match style {
            '{' => {
                // Serif italics have a smaller x-height, so they are set larger to match.
                // The base of a power is a sturdier letter, as the original draws it.
                if markup.ends_with("<x>") {
                    font(Face::GeorgiaBoldItalic, size * 1.14)
                } else {
                    font(Face::SerifBoldItalic, size * 1.3)
                }
            }
            '|' => font(Face::SerifBold, size * 1.1),
            // A slanted sans, as the original sets the factorial.
            '~' => font(Face::SansBoldItalic, size * 1.08),
            '«' => {
                // The exchange key's letters are heavy and sturdy. The y that carries a power
                // is set a size up, as the original draws it.
                let power_base = run == "y" && markup.ends_with("<x>");
                font(Face::GeorgiaBoldItalic, size * if power_base { 1.30 } else { 1.12 })
            }
            // Large enough that the lowercase letter stands as tall as a capital of the legend.
            '‹' => font(Face::SerifBoldItalic, size * 1.64),
            '<' => {
                // A key face's superscript: the same heavy letter as a variable.
                if markup.contains('{') {
                    raise = size * 0.36;
                    font(Face::GeorgiaBoldItalic, size * 1.14)
                } else {
                    let b = if markup.contains('«') { size } else { size * 15.5 / 17.5 };
                    raise = b * 0.30;
                    font(Face::GeorgiaBoldItalic, b * 1.12)
                }
            }
            '[' => {
                raise = -size * 0.16;
                font(base, size * 0.72)
            }
            _ => font(base, size),
        };
        // The slanted sans is set close, as the original's is.
        let kern = if style == '~' { 0.0 } else { tracking };
        result.push(Run {
            text: std::mem::take(run),
            font,
            raise,
            kern,
        });
    };

    let mut previous = ' ';
    for c in markup.chars() {
        match c {
            '×' | '÷' if previous == '2' => {
                // The sign after the 12 is larger than the font's, centred on the digits.
                flush(&mut run, style, &mut result);
                result.push(Run {
                    text: c.to_string(),
                    font: font(base, size * 1.3),
                    raise: size * 0.02,
                    kern: tracking,
                });
            }
            '+' | '−' if previous == 'Σ' => {
                // The sign after a sigma is larger than the font's, centred on the sigma.
                flush(&mut run, style, &mut result);
                result.push(Run {
                    text: c.to_string(),
                    font: font(base, size * 1.25),
                    raise: size * 0.07,
                    kern: tracking,
                });
            }
            'Σ' => {
                // The original's sigma is a bold serif, as tall as the capitals beside it.
                flush(&mut run, style, &mut result);
                result.push(Run {
                    text: "Σ".into(),
                    font: font(Face::SerifBold, size * 1.09),
                    raise: 0.0,
                    kern: tracking,
                });
            }
            '{' | '[' | '<' | '‹' | '«' => {
                flush(&mut run, style, &mut result);
                if c == '<' {
                    // A sliver of space, so the superscript stands clear of its base.
                    // A leaning serif letter reaches into it, so there it is wider.
                    let gap = if markup.contains('{') { 0.60 } else { 0.35 };
                    result.push(Run {
                        text: " ".into(),
                        font: font(base, size * gap),
                        raise: 0.0,
                        kern: 0.0,
                    });
                }
                style = c;
            }
            '}' | ']' | '>' | '›' | '»' => {
                flush(&mut run, style, &mut result);
                style = ' ';
            }
            '|' | '~' => {
                flush(&mut run, style, &mut result);
                style = if style == c { ' ' } else { c };
            }
            '\u{2009}' | '\u{200A}' => {
                // A thin space and a hair space, each an ordinary space set small.
                flush(&mut run, style, &mut result);
                let gap = if c == '\u{2009}' { 0.88 } else { 0.44 };
                result.push(Run {
                    text: " ".into(),
                    font: font(base, size * gap),
                    raise: 0.0,
                    kern: 0.0,
                });
            }
            _ => run.push(c),
        }
        previous = c;
    }
    flush(&mut run, style, &mut result);
    result
}

/// A shape drawn in place of a font's glyph.
#[derive(Clone, Copy)]
enum Glyph {
    Exchange { stroke: f32 },
    Delta { stroke: f32 },
    LessOrEqual { stroke: f32 },
    Equals { stroke: f32 },
    Arrow { up: bool },
    Slash { stroke: f32 },
}

/// What a decorated variable carries: a radical over it, a bar or a hat.
#[derive(Clone, Copy)]
enum Mark {
    Radical,
    Bar,
    HatX,
    HatY,
}

/// One piece of a legend's line.
enum Piece {
    Text(Vec<Run>),
    /// A drawn symbol: its frame, the padding either side, and how far its bottom
    /// sits below the baseline.
    Glyph {
        glyph: Glyph,
        size: Vec2,
        pad: (f32, f32),
        drop: f32,
    },
    /// Text with a mark drawn over it, padded either side.
    Marked {
        runs: Vec<Run>,
        mark: Mark,
        pad: (f32, f32),
    },
}

/// Port of `LegendText.pieces` and the layout in its body.
fn pieces(markup: &str, size: f32, weight: Weight, tracking: f32) -> Vec<Piece> {
    let s = size;
    let mut result = vec![];
    let mut run = String::new();
    let chars: Vec<char> = markup.chars().collect();
    let mut i = 0;

    let flush = |run: &mut String, result: &mut Vec<Piece>| {
        if run.is_empty() {
            return;
        }
        // The zero of a comparison is set a size up, to hold its own beside the tall x.
        let zero = run == "0" && markup.contains('‹');
        result.push(Piece::Text(runs(
            run,
            if zero { s * 1.14 } else { s },
            weight,
            tracking,
        )));
        run.clear();
    };
    let rest_starts = |i: usize, prefix: &str| -> bool {
        let p: Vec<char> = prefix.chars().collect();
        chars.len() >= i + p.len() && chars[i..i + p.len()] == p[..]
    };

    while i < chars.len() {
        let c = chars[i];
        i += 1;
        match c {
            '≷' => {
                flush(&mut run, &mut result);
                // Between a key face's heavy letters the sign is heavier and more compact.
                let heavy = markup.contains('«');
                let side = s * if heavy { 0.10 } else { 0.17 };
                result.push(Piece::Glyph {
                    glyph: Glyph::Exchange {
                        stroke: s * if heavy { 0.115 } else { 0.105 },
                    },
                    size: Vec2::new(s * if heavy { 0.42 } else { 0.46 }, s * if heavy { 0.60 } else { 0.76 }),
                    pad: (side, side + if heavy { 0.5 } else { 0.0 }),
                    drop: s * 0.04,
                });
            }
            'Δ' => {
                flush(&mut run, &mut result);
                // An open triangle with even strokes. On a key face it stands a little
                // taller than the capitals; in a blue legend it is their height.
                let small = weight == Weight::Bold;
                result.push(Piece::Glyph {
                    glyph: Glyph::Delta { stroke: s * 0.125 },
                    size: Vec2::new(s * if small { 0.86 } else { 0.91 }, s * if small { 0.78 } else { 0.82 }),
                    pad: (0.0, s * if small { 0.14 } else { 0.05 }),
                    drop: if small { -s * 0.02 } else { s * 0.04 },
                });
            }
            '≤' => {
                flush(&mut run, &mut result);
                result.push(Piece::Glyph {
                    glyph: Glyph::LessOrEqual { stroke: s * 0.11 },
                    size: Vec2::new(s * 0.64, s * 0.68),
                    // More room on the right, where the tail of an italic letter leans in.
                    pad: (s * 0.12, s * 0.22),
                    drop: -s * 0.02,
                });
            }
            '=' => {
                flush(&mut run, &mut result);
                result.push(Piece::Glyph {
                    glyph: Glyph::Equals { stroke: s * 0.11 },
                    size: Vec2::new(s * 0.64, s * 0.50),
                    pad: (s * 0.08, s * 0.25),
                    drop: -s * 0.12,
                });
            }
            '↓' | '↑' => {
                flush(&mut run, &mut result);
                let up = c == '↑';
                result.push(Piece::Glyph {
                    glyph: Glyph::Arrow { up },
                    size: Vec2::new(s * if up { 0.50 } else { 0.60 }, s * if up { 0.79 } else { 0.75 }),
                    pad: (s * 0.08, 0.0),
                    drop: 0.0,
                });
            }
            '1' if chars.get(i) == Some(&'/') => {
                // One over: a raised 1 against a long slash, as the original draws it.
                flush(&mut run, &mut result);
                let mut one = runs("1", s * 0.96, weight, 0.0);
                one[0].raise = s * 0.17;
                result.push(Piece::Text(one));
                result.push(Piece::Glyph {
                    glyph: Glyph::Slash { stroke: s * 0.12 },
                    size: Vec2::new(s * 0.42, s * 1.06),
                    pad: (-s * 0.06, -s * 0.04),
                    drop: s * 0.14,
                });
                i += 1;
            }
            '√' => {
                flush(&mut run, &mut result);
                // The radical covers the group that follows it.
                let mut group = String::new();
                if let Some(&open) = chars.get(i) {
                    if open == '{' || open == '«' {
                        let close = if open == '{' { '}' } else { '»' };
                        while i < chars.len() {
                            group.push(chars[i]);
                            i += 1;
                            if chars[i - 1] == close {
                                break;
                            }
                        }
                    }
                }
                result.push(Piece::Marked {
                    runs: runs(&group, s, weight, tracking),
                    mark: Mark::Radical,
                    pad: (s * 0.56, s * 0.16),
                });
            }
            '{' if rest_starts(i, "x\u{0304}}") || rest_starts(i, "x\u{0302}}") || rest_starts(i, "ŷ}") => {
                // The font's macron and circumflex are narrow and close to the letter, so the
                // bar and the hat are drawn.
                flush(&mut run, &mut result);
                let (letter, mark, skip) = if rest_starts(i, "ŷ}") {
                    ("{y}", Mark::HatY, 2)
                } else if chars[i + 1] == '\u{0304}' {
                    ("{x}", Mark::Bar, 3)
                } else {
                    ("{x}", Mark::HatX, 3)
                };
                result.push(Piece::Marked {
                    runs: runs(letter, s, weight, tracking),
                    mark,
                    pad: (0.0, 0.0),
                });
                i += skip;
            }
            _ => run.push(c),
        }
    }
    flush(&mut run, &mut result);
    result
}

/// A run laid out: its galley, and where its baseline sits from the galley's top.
struct Laid {
    galley: Arc<Galley>,
    baseline: f32,
    raise: f32,
    /// How far right the run is struck a second time; 0 for none.
    embolden: f32,
}

fn lay(painter: &Painter, run: &Run, color: Color32) -> Laid {
    let mut job = LayoutJob::default();
    job.append(
        &run.text,
        0.0,
        TextFormat {
            font_id: run.font.clone(),
            extra_letter_spacing: run.kern,
            color,
            ..Default::default()
        },
    );
    let galley = painter.layout_job(job);
    let baseline = galley
        .rows
        .first()
        .and_then(|row| row.glyphs.first())
        .map(|g| g.pos.y)
        .unwrap_or(galley.size().y * 0.8);
    Laid {
        galley,
        baseline,
        raise: run.raise,
        embolden: run.font.size * embolden(&run.font),
    }
}

/// Where a font's baseline sits in its line box, and the box's height.
pub fn line_box(painter: &Painter, font: FontId) -> (f32, f32) {
    let laid = lay(
        painter,
        &Run {
            text: "H".into(),
            font,
            raise: 0.0,
            kern: 0.0,
        },
        Color32::WHITE,
    );
    (laid.baseline, laid.galley.size().y)
}

/// The baseline that centres a legend of this size and weight on `centre_y`, as
/// SwiftUI centres a line of text by its line box.
pub fn centred_baseline(painter: &Painter, size: f32, weight: Weight, centre_y: f32) -> f32 {
    let (ascent, height) = line_box(painter, font(weight.face(), size));
    centre_y - height / 2.0 + ascent
}

/// One piece laid out, ready to draw from its left edge.
enum Placed {
    Text(Vec<Laid>),
    Glyph {
        glyph: Glyph,
        size: Vec2,
        pad: (f32, f32),
        drop: f32,
    },
    Marked {
        laid: Vec<Laid>,
        mark: Mark,
        pad: (f32, f32),
    },
}

fn runs_width(laid: &[Laid]) -> f32 {
    laid.iter().map(|l| l.galley.size().x).sum()
}

impl Placed {
    fn width(&self) -> f32 {
        match self {
            Placed::Text(laid) => runs_width(laid),
            Placed::Glyph { size, pad, .. } => pad.0 + size.x + pad.1,
            Placed::Marked { laid, pad, .. } => pad.0 + runs_width(laid) + pad.1,
        }
    }
}

/// A legend laid out on one line.
pub struct Legend {
    placed: Vec<Placed>,
    size: f32,
    color: Color32,
}

impl Legend {
    pub fn new(painter: &Painter, markup: &str, size: f32, weight: Weight, tracking: f32, color: Color32) -> Legend {
        let placed = pieces(markup, size, weight, tracking)
            .into_iter()
            .map(|piece| match piece {
                Piece::Text(runs) => Placed::Text(runs.iter().map(|r| lay(painter, r, color)).collect()),
                Piece::Glyph { glyph, size, pad, drop } => Placed::Glyph { glyph, size, pad, drop },
                Piece::Marked { runs, mark, pad } => Placed::Marked {
                    laid: runs.iter().map(|r| lay(painter, r, color)).collect(),
                    mark,
                    pad,
                },
            })
            .collect();
        Legend { placed, size, color }
    }

    pub fn width(&self) -> f32 {
        self.placed.iter().map(Placed::width).sum()
    }

    /// Draws the legend centred on `centre_x`, standing on `baseline`.
    pub fn draw(&self, painter: &Painter, centre_x: f32, baseline: f32) {
        let s = self.size;
        let color = self.color;
        let mut x = centre_x - self.width() / 2.0;
        for piece in &self.placed {
            match piece {
                Placed::Text(laid) => {
                    x = draw_runs(painter, laid, x, baseline, color);
                }
                Placed::Glyph { glyph, size, pad, drop } => {
                    let bottom = baseline + drop;
                    let frame = Rect::from_min_size(
                        Pos2::new(x + pad.0, bottom - size.y),
                        *size,
                    );
                    draw_glyph(painter, *glyph, frame, color);
                    x += pad.0 + size.x + pad.1;
                }
                Placed::Marked { laid, mark, pad } => {
                    // The text's frame: the line box of its tallest run.
                    let ascent = laid.iter().map(|l| l.baseline).fold(0.0, f32::max);
                    let height = laid.iter().map(|l| l.galley.size().y).fold(0.0, f32::max);
                    let top = baseline - ascent;
                    let text_x = x + pad.0;
                    let end = draw_runs(painter, laid, text_x, baseline, color);
                    let frame = Rect::from_min_max(Pos2::new(x, top), Pos2::new(end + pad.1, top + height));
                    match mark {
                        Mark::Radical => {
                            // The bar runs half a point past the legend's own width.
                            let r = Rect::from_min_max(frame.min, frame.max + Vec2::new(0.5, 0.0));
                            radical(painter, r, Stroke::new(s * 0.135, color));
                        }
                        Mark::Bar => {
                            let bar = Rect::from_min_size(
                                Pos2::new(frame.min.x - s * 0.01, frame.min.y + s * 0.26),
                                Vec2::new(s * 0.78, s * 0.10),
                            );
                            painter.rect_filled(bar, 0.0, color);
                        }
                        Mark::HatX | Mark::HatY => {
                            let (w, dx) = if matches!(mark, Mark::HatX) { (0.70, 0.04) } else { (0.62, 0.11) };
                            let r = Rect::from_min_size(
                                Pos2::new(frame.min.x + s * dx, frame.min.y + s * 0.18),
                                Vec2::new(s * w, s * 0.17),
                            );
                            hat(painter, r, Stroke::new(s * 0.085, color));
                        }
                    }
                    x = end + pad.1;
                }
            }
        }
    }
}

/// Draws runs side by side from `x` on `baseline`; returns where they end.
fn draw_runs(painter: &Painter, laid: &[Laid], mut x: f32, baseline: f32, color: Color32) -> f32 {
    for l in laid {
        let pos = Pos2::new(x, baseline - l.raise - l.baseline);
        painter.galley(pos, l.galley.clone(), color);
        // The Mac thickens text as it draws it, and egui renders it light: thin
        // letters are struck again a fraction of a pixel to the right.
        if l.embolden > 0.0 {
            painter.galley(pos + Vec2::new(l.embolden, 0.0), l.galley.clone(), color);
        }
        x += l.galley.size().x;
    }
    x
}

/// Draws a legend from markup centred on `centre_x`, its line box centred on `centre_y`.
#[allow(clippy::too_many_arguments)]
pub fn draw_centred(
    painter: &Painter,
    markup: &str,
    size: f32,
    weight: Weight,
    tracking: f32,
    color: Color32,
    centre: Pos2,
) {
    let legend = Legend::new(painter, markup, size, weight, tracking, color);
    let baseline = centred_baseline(painter, size, weight, centre.y);
    legend.draw(painter, centre.x, baseline);
}

fn draw_glyph(painter: &Painter, glyph: Glyph, r: Rect, color: Color32) {
    let p = |x: f32, y: f32| Pos2::new(x, y);
    match glyph {
        Glyph::Exchange { stroke } => {
            // A "greater than" stacked over a "less than".
            let half = r.height() * 0.42;
            let st = Stroke::new(stroke, color);
            painter.add(Shape::line(
                vec![p(r.min.x, r.min.y), p(r.max.x, r.min.y + half / 2.0), p(r.min.x, r.min.y + half)],
                st,
            ));
            painter.add(Shape::line(
                vec![p(r.max.x, r.max.y - half), p(r.min.x, r.max.y - half / 2.0), p(r.max.x, r.max.y)],
                st,
            ));
        }
        Glyph::Delta { stroke } => {
            // Drawn inside its frame so the stroke stays within it.
            let inset = r.height() * 0.07;
            painter.add(Shape::closed_line(
                vec![
                    p(r.center().x, r.min.y + inset * 1.6),
                    p(r.max.x - inset * 1.2, r.max.y - inset),
                    p(r.min.x + inset * 1.2, r.max.y - inset),
                ],
                Stroke::new(stroke, color),
            ));
        }
        Glyph::LessOrEqual { stroke } => {
            // The lower bar slanted to run parallel to the lower arm.
            let h = r.height();
            let st = Stroke::new(stroke, color);
            painter.add(Shape::line(
                vec![p(r.max.x, r.min.y), p(r.min.x, r.min.y + h * 0.35), p(r.max.x, r.min.y + h * 0.70)],
                st,
            ));
            painter.line_segment([p(r.min.x, r.min.y + h * 0.65), p(r.max.x, r.max.y)], st);
        }
        Glyph::Equals { stroke } => {
            for level in [0.27, 0.73] {
                let y = r.min.y + r.height() * level;
                painter.line_segment([p(r.min.x, y), p(r.max.x, y)], Stroke::new(stroke, color));
            }
        }
        Glyph::Slash { stroke } => {
            painter.line_segment([p(r.min.x, r.max.y), p(r.max.x, r.min.y)], Stroke::new(stroke, color));
        }
        Glyph::Arrow { up } => {
            // A short thick stem with a broad solid head. Drawn pointing down, then
            // mirrored for up.
            let stem = r.width() * if up { 0.34 } else { 0.30 };
            let neck = r.height() * 0.46;
            let flip = |q: Pos2| if up { p(q.x, r.min.y + r.max.y - q.y) } else { q };
            let cx = r.center().x;
            let stem_poly = vec![
                p(cx - stem / 2.0, r.min.y),
                p(cx + stem / 2.0, r.min.y),
                p(cx + stem / 2.0, r.min.y + neck + 0.5),
                p(cx - stem / 2.0, r.min.y + neck + 0.5),
            ];
            let head = vec![p(r.max.x, r.min.y + neck), p(cx, r.max.y), p(r.min.x, r.min.y + neck)];
            for poly in [stem_poly, head] {
                painter.add(Shape::convex_polygon(
                    poly.into_iter().map(flip).collect(),
                    color,
                    Stroke::NONE,
                ));
            }
        }
    }
}

/// A radical whose bar runs over the text its frame covers.
fn radical(painter: &Painter, r: Rect, stroke: Stroke) {
    let h = r.height();
    let bar = r.min.y + h * 0.235;
    let foot = r.min.y + h * 0.81;
    painter.add(Shape::line(
        vec![
            Pos2::new(r.min.x + h * 0.02, r.min.y + h * 0.52),
            Pos2::new(r.min.x + h * 0.15, foot),
            Pos2::new(r.min.x + h * 0.33, bar),
            Pos2::new(r.max.x, bar),
            Pos2::new(r.max.x, bar + h * 0.13),
        ],
        stroke,
    ));
}

/// The hat over x̂ and ŷ: a shallow arch.
fn hat(painter: &Painter, r: Rect, stroke: Stroke) {
    let quad = |a: Pos2, c: Pos2, b: Pos2, t: f32| {
        let u = 1.0 - t;
        Pos2::new(
            u * u * a.x + 2.0 * u * t * c.x + t * t * b.x,
            u * u * a.y + 2.0 * u * t * c.y + t * t * b.y,
        )
    };
    let left = Pos2::new(r.min.x, r.max.y);
    let top = Pos2::new(r.center().x, r.min.y);
    let right = Pos2::new(r.max.x, r.max.y);
    let c1 = Pos2::new(r.min.x + r.width() * 0.30, r.min.y + r.height() * 0.15);
    let c2 = Pos2::new(r.max.x - r.width() * 0.30, r.min.y + r.height() * 0.15);
    let mut points = vec![];
    for i in 0..=8 {
        points.push(quad(left, c1, top, i as f32 / 8.0));
    }
    for i in 1..=8 {
        points.push(quad(top, c2, right, i as f32 / 8.0));
    }
    painter.add(Shape::line(points, stroke));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(markup: &str) -> Vec<String> {
        runs(markup, 10.0, Weight::Medium, 0.0).into_iter().map(|r| r.text).collect()
    }

    #[test]
    fn markup_splits_into_styled_runs() {
        assert_eq!(texts("{e}<x>"), ["e", " ", "x"]);
        assert_eq!(texts("12×"), ["12", "×"]);
        assert_eq!(texts("Σ+"), ["Σ", "+"]);
        assert_eq!(texts("~n!~"), ["n!"]);
    }

    #[test]
    fn a_power_is_raised() {
        let r = runs("«y»<x>", 10.0, Weight::Medium, 0.0);
        assert_eq!(r.last().unwrap().text, "x");
        assert!(r.last().unwrap().raise > 0.0);
    }

    #[test]
    fn drawn_symbols_become_glyphs() {
        let p = pieces("«x»≷«y»", 16.5, Weight::Medium, 0.5);
        assert_eq!(p.len(), 3);
        assert!(matches!(p[1], Piece::Glyph { glyph: Glyph::Exchange { .. }, .. }));
        let p = pieces("{x̄}\u{2009}w", 10.5, Weight::Bold, 0.7);
        assert!(matches!(p[0], Piece::Marked { mark: Mark::Bar, .. }));
        let p = pieces("√{x}", 10.5, Weight::Bold, 0.7);
        assert_eq!(p.len(), 1);
        assert!(matches!(p[0], Piece::Marked { mark: Mark::Radical, .. }));
        let p = pieces("1/«x»", 15.5, Weight::Medium, 0.5);
        assert!(matches!(p[1], Piece::Glyph { glyph: Glyph::Slash { .. }, .. }));
    }
}
