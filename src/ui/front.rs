// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! The calculator's face: the case, the bezel and its LCD window, the keyboard panel
//! and its 39 keys. (Port of CalculatorView.swift and KeyView.swift.)
//!
//! The layout is computed once from the area it is given and drawn with the painter;
//! the keys are hit-tested against the same rectangles.

use egui::{Color32, Rect, Vec2};

use super::layout::{self, KeySpec};
use super::lcd;
use super::Model;
use sn12c::calculator::Key;

// MARK: - Metrics (points, after CalculatorView.Metrics)

pub const KEY_W: f32 = 56.0;
pub const KEY_H: f32 = 54.0;
pub const LEGEND_H: f32 = 26.0;
pub const PITCH_X: f32 = 74.0;
pub const PITCH_Y: f32 = 88.0;
pub const KEYBOARD_W: f32 = PITCH_X * 9.0 + KEY_W;
pub const KEYBOARD_H: f32 = PITCH_Y * 3.0 + LEGEND_H + KEY_H;
const PANEL_PAD: f32 = 24.0;
const CASE_MARGIN: f32 = 16.0;
const PANEL_W: f32 = KEYBOARD_W + 2.0 * PANEL_PAD;
const CASE_W: f32 = PANEL_W + 2.0 * CASE_MARGIN;
const BEZEL_H: f32 = 150.0;
const PANEL_H: f32 = KEYBOARD_H + 12.0 + 26.0;
/// The size the whole face is laid out at.
pub const DESIGN: Vec2 = Vec2::new(CASE_W, BEZEL_H + PANEL_H + 14.0);

const LCD_W: f32 = 400.0;

// MARK: - Palette (after CalculatorView.Palette)

pub const PANEL: Color32 = Color32::from_rgb(29, 29, 31);
pub const GOLD: Color32 = Color32::from_rgb(232, 168, 56);
pub const BLUE: Color32 = Color32::from_rgb(56, 158, 230);
pub const LEGEND: Color32 = Color32::from_rgb(232, 232, 232);
const BODY_TOP: Color32 = Color32::from_rgb(33, 33, 33);
const BODY_BOTTOM: Color32 = Color32::from_rgb(13, 13, 13);

/// The 12C's trim is gold where the other Voyagers' is silver: a grey tinted gold.
fn metal(white: f32) -> Color32 {
    Color32::from_rgb(
        (white * 255.0) as u8,
        (white * 0.87 * 255.0) as u8,
        (white * 0.62 * 255.0) as u8,
    )
}

// MARK: - Layout

/// Where every piece of the face sits, computed from the area it is drawn in.
pub struct Layout {
    pub case: Rect,
    pub bezel: Rect,
    pub lcd: Rect,
    pub panel: Rect,
    pub badge: Rect,
    pub keys: Vec<KeyRect>,
}

/// One key's rectangles: the cap, and the legend strip above it.
pub struct KeyRect {
    pub spec: &'static KeySpec,
    /// The key cap itself.
    pub cap: Rect,
}

impl Layout {
    /// Lays the face out inside `area`, keeping its proportions and centring it.
    pub fn new(area: Rect) -> Layout {
        let scale = (area.width() / DESIGN.x).min(area.height() / DESIGN.y);
        let w = DESIGN.x * scale;
        let h = DESIGN.y * scale;
        let case = Rect::from_center_size(area.center(), Vec2::new(w, h));
        let s = |v: f32| v * scale;

        let bezel = Rect::from_min_size(
            case.min,
            Vec2::new(case.width(), s(BEZEL_H)),
        );
        let lcd_h = LCD_W / lcd::ASPECT_RATIO;
        let lcd = Rect::from_min_size(
            egui::pos2(case.min.x + s(70.0), bezel.center().y - s(lcd_h) / 2.0),
            Vec2::new(s(LCD_W), s(lcd_h)),
        );
        let panel = Rect::from_min_size(
            egui::pos2(case.center().x - s(PANEL_W) / 2.0, bezel.max.y + s(7.0)),
            Vec2::new(s(PANEL_W), s(PANEL_H)),
        );
        let badge = Rect::from_min_size(
            egui::pos2(case.max.x - s(82.0), case.min.y + s(20.0)),
            Vec2::new(s(66.0), s(66.0)),
        );

        let keys = layout::KEYS
            .iter()
            .map(|spec| {
                // The keyboard sits inside the panel's padding, below the legend strip.
                let x = panel.min.x + s(PANEL_PAD) + s(PITCH_X) * spec.col as f32;
                let y = panel.min.y + s(12.0) + s(LEGEND_H) + s(PITCH_Y) * spec.row as f32;
                // The ENTER key is tall: it reaches down into the row below.
                let height = if spec.key == Key::Enter {
                    s(KEY_H) + s(PITCH_Y)
                } else {
                    s(KEY_H)
                };
                KeyRect {
                    spec,
                    cap: Rect::from_min_size(egui::pos2(x, y), Vec2::new(s(KEY_W), height)),
                }
            })
            .collect();

        Layout {
            case,
            bezel,
            lcd,
            panel,
            badge,
            keys,
        }
    }

    /// The key whose cap contains `pos`, if any.
    pub fn key_at(&self, pos: egui::Pos2) -> Option<&'static KeySpec> {
        self.keys
            .iter()
            .find(|k| k.cap.contains(pos))
            .map(|k| k.spec)
    }
}
// MARK: - Drawing

/// Draws the whole face. `pressed` is the key the pointer is holding, to sink it.
pub fn draw(ui: &egui::Ui, layout: &Layout, model: &Model, pressed: Option<Key>) {
    let painter = ui.painter();

    draw_case(painter, layout);
    draw_bezel(painter, layout);
    draw_keyboard_panel(painter, layout);
    draw_brackets(painter, layout);

    // The LCD glass, with its held or blinking display.
    lcd::draw(ui, layout.lcd, &model.lcd());

    for key in &layout.keys {
        draw_key(painter, key, pressed == Some(key.spec.key));
    }

    draw_badge(painter, layout);
    draw_nameplate(painter, layout);
}

/// The black case, with a soft vertical gradient and a lit top edge.
fn draw_case(painter: &egui::Painter, layout: &Layout) {
    let r = layout.case;
    vertical_gradient(painter, r, 5, BODY_TOP, BODY_BOTTOM);
    painter.rect_filled(
        Rect::from_min_size(r.min, Vec2::new(r.width(), 11.0)),
        5.0,
        Color32::from_rgba_unmultiplied(255, 255, 255, 18),
    );
    painter.rect_stroke(r, 5.0, egui::Stroke::new(1.0_f32, Color32::from_rgb(60, 60, 60)));
}

/// The brushed-gold bezel around the LCD.
fn draw_bezel(painter: &egui::Painter, layout: &Layout) {
    let r = layout.bezel;
    // A soft vertical gradient under fine horizontal streaks.
    vertical_gradient(
        painter,
        r,
        6,
        metal(0.86),
        metal(0.66),
    );
    let mut seed: u64 = 0x12C;
    let mut y = r.min.y;
    while y < r.max.y {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let frac = ((seed >> 33) as f32 / (1u64 << 31) as f32).fract();
        let shade = if (seed >> 20) % 2 == 0 {
            Color32::from_rgba_unmultiplied(255, 255, 255, 8)
        } else {
            Color32::from_rgba_unmultiplied(0, 0, 0, 8)
        };
        painter.line_segment(
            [egui::pos2(r.min.x, y), egui::pos2(r.max.x, y)],
            egui::Stroke::new(0.5_f32, shade),
        );
        y += 0.5 + frac;
    }
    // The crease along the top and a shadow along the bottom.
    painter.line_segment(
        [egui::pos2(r.min.x, r.min.y + 10.0), egui::pos2(r.max.x, r.min.y + 10.0)],
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 60)),
    );
    painter.line_segment(
        [egui::pos2(r.min.x, r.max.y - 1.0), egui::pos2(r.max.x, r.max.y - 1.0)],
        egui::Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 110)),
    );
}

/// The dark keyboard panel with its gold frame.
fn draw_keyboard_panel(painter: &egui::Painter, layout: &Layout) {
    let r = layout.panel;
    painter.rect_filled(r, 8.0, PANEL);
    painter.rect_stroke(
        r,
        8.0,
        egui::Stroke::new(3.0_f32, metal(0.80)),
    );
    painter.rect_stroke(
        r,
        8.0,
        egui::Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 150)),
    );
}

/// The gold brackets grouping the BOND, DEPRECIATION and CLEAR legends.
fn draw_brackets(painter: &egui::Painter, layout: &Layout) {
    let gold = egui::Stroke::new(1.0_f32, GOLD);
    for group in layout::GROUPS {
        let first = &layout.keys[group.row * 10 + group.first_col];
        let last = &layout.keys[group.row * 10 + group.last_col];
        let left = first.cap.min.x;
        let right = last.cap.max.x;
        let top = first.cap.min.y - 3.0;
        let bottom = top + 11.0;
        // An open-topped bracket: up the left, across, down the right.
        painter.line_segment([egui::pos2(left, bottom), egui::pos2(left, top)], gold);
        painter.line_segment([egui::pos2(left, top), egui::pos2(right, top)], gold);
        painter.line_segment([egui::pos2(right, top), egui::pos2(right, bottom)], gold);
        // The title, set into the top line.
        let font = egui::FontId::proportional(10.0);
        let centre = egui::pos2((left + right) / 2.0, top);
        painter.text(centre, egui::Align2::CENTER_CENTER, group.title, font, GOLD);
    }
}

/// Fills `rect` with a vertical gradient from `top` to `bottom`, in `bands` steps.
fn vertical_gradient(painter: &egui::Painter, rect: Rect, bands: usize, top: Color32, bottom: Color32) {
    for band in 0..bands {
        let t0 = band as f32 / bands as f32;
        let t1 = (band + 1) as f32 / bands as f32;
        let y0 = rect.min.y + rect.height() * t0;
        let y1 = rect.min.y + rect.height() * t1;
        let colour = mix(top, bottom, t0);
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(rect.min.x, y0), egui::pos2(rect.max.x, y1)),
            0.0,
            colour,
        );
    }
}

/// Linear blend between two colours.
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}

/// The shades for a key's face: dark for the plain keys, gold for f, blue for g.
struct KeyColors {
    bevel: Color32,
    face: Color32,
    front: Color32,
    legend: Color32,
}

fn colors_for(key: Key) -> KeyColors {
    match key {
        Key::ShiftF => KeyColors {
            bevel: Color32::from_rgb(250, 194, 92),
            face: Color32::from_rgb(235, 163, 38),
            front: Color32::from_rgb(204, 138, 26),
            legend: Color32::BLACK,
        },
        Key::ShiftG => KeyColors {
            bevel: Color32::from_rgb(133, 199, 247),
            face: Color32::from_rgb(56, 153, 230),
            front: Color32::from_rgb(28, 120, 199),
            legend: Color32::BLACK,
        },
        _ => KeyColors {
            bevel: Color32::from_rgb(87, 87, 87),
            face: Color32::from_rgb(48, 48, 48),
            front: Color32::from_rgb(24, 29, 31),
            legend: LEGEND,
        },
    }
}

/// One key: its recessed well, its cap with the main legend, and the gold f-legend
/// above and blue g-legend on it.
fn draw_key(painter: &egui::Painter, key: &KeyRect, pressed: bool) {
    let spec = key.spec;
    let colors = colors_for(spec.key);

    // The well, a touch larger than the cap.
    let well = key.cap.expand(3.5);
    painter.rect_filled(well, 8.0, Color32::from_rgb(5, 5, 5));
    painter.rect_stroke(well, 8.0, egui::Stroke::new(1.0_f32, Color32::from_rgb(50, 50, 50)));

    // The cap, sunk a little while it is held.
    let sink = if pressed { 1.5 } else { 0.0 };
    let cap = Rect::from_min_size(key.cap.min + Vec2::new(0.0, sink), key.cap.size());
    let face = if pressed { darken(colors.face) } else { colors.face };
    let bevel = if pressed { darken(colors.bevel) } else { colors.bevel };
    let front = if pressed { darken(colors.front) } else { colors.front };

    // The cap: a rounded face whose bevel runs across the top and sinks to the front.
    painter.rect_filled(cap, 4.5, face);
    let bands = 14;
    for band in 0..bands {
        let t0 = band as f32 / bands as f32;
        let t1 = (band + 1) as f32 / bands as f32;
        let colour = if t1 <= 0.12 {
            mix(bevel, face, t0 / 0.12)
        } else if t0 >= 0.6 {
            mix(face, front, (t0 - 0.6) / 0.4)
        } else {
            face
        };
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(cap.min.x, cap.min.y + cap.height() * t0),
                egui::pos2(cap.max.x, cap.min.y + cap.height() * t1),
            ),
            0.0,
            colour,
        );
    }
    // The rounded outline over the flat bands hides their square corners.
    painter.rect_stroke(cap, 4.5, egui::Stroke::new(1.0_f32, darken(face)));

    // The main legend, centred on the top face above the slanted front.
    let top_h = cap.height() - 19.0;
    let legend_centre = egui::pos2(cap.center().x, cap.min.y + top_h / 2.0);
    let size = main_legend_size(spec);
    let font = egui::FontId::proportional(size);
    painter.text(
        legend_centre,
        egui::Align2::CENTER_CENTER,
        layout::simplify(spec.label),
        font,
        colors.legend,
    );

    // The blue g-legend, on the slanted front face.
    if let Some(g) = spec.g_label {
        let font = egui::FontId::proportional(if g == "s" { 12.5 } else { 10.5 });
        painter.text(
            egui::pos2(cap.center().x, cap.max.y - 9.5),
            egui::Align2::CENTER_CENTER,
            layout::simplify(g),
            font,
            BLUE,
        );
    }

    // The gold f-legend, in the strip above the cap.
    if let Some(f) = spec.f_label {
        let font = egui::FontId::proportional(11.5);
        painter.text(
            egui::pos2(cap.center().x, cap.min.y - 13.0),
            egui::Align2::CENTER_CENTER,
            layout::simplify(f),
            font,
            GOLD,
        );
    }
}

/// The main legend's size, after KeyCapStyle.plainSize.
fn main_legend_size(spec: &KeySpec) -> f32 {
    match spec.key {
        Key::Enter | Key::ShiftF | Key::ShiftG => 17.5,
        Key::Add | Key::Subtract => 28.0,
        _ => {
            if spec.label.contains('{') || spec.label.contains('«') {
                15.5
            } else if spec.label.chars().count() > 1 {
                17.5
            } else {
                20.5
            }
        }
    }
}

/// A colour a touch darker, for a held key.
fn darken(c: Color32) -> Color32 {
    Color32::from_rgb((c.r() as f32 * 0.9) as u8, (c.g() as f32 * 0.9) as u8, (c.b() as f32 * 0.9) as u8)
}

/// The corner badge: an "sn" roundel above the model number.
fn draw_badge(painter: &egui::Painter, layout: &Layout) {
    let r = layout.badge;
    painter.rect_filled(r, 7.0, Color32::from_rgb(13, 13, 13));
    painter.rect_stroke(r, 7.0, egui::Stroke::new(0.5_f32, Color32::from_rgb(89, 89, 89)));
    let panel = Rect::from_min_size(r.min + Vec2::new(4.0, 4.0), Vec2::new(r.width() - 8.0, 34.0));
    vertical_gradient(painter, panel, 4, metal(0.60), metal(0.90));
    let circle = Rect::from_center_size(panel.center(), Vec2::splat(28.0));
    painter.circle_filled(circle.center(), 14.0, Color32::from_rgb(18, 18, 18));
    painter.text(
        panel.center() + Vec2::new(0.0, -1.0),
        egui::Align2::CENTER_CENTER,
        "sn",
        egui::FontId::proportional(21.0),
        Color32::from_rgb(240, 240, 240),
    );
    let model = Rect::from_min_size(
        egui::pos2(r.min.x + 4.0, r.min.y + 40.0),
        Vec2::new(r.width() - 8.0, 22.0),
    );
    vertical_gradient(painter, model, 3, metal(0.72), metal(0.86));
    painter.text(
        model.center(),
        egui::Align2::CENTER_CENTER,
        "12C",
        egui::FontId::proportional(16.0),
        Color32::from_rgb(18, 18, 18),
    );
}

/// The name set into the bottom edge of the keyboard frame.
fn draw_nameplate(painter: &egui::Painter, layout: &Layout) {
    let r = layout.panel;
    let plate = Rect::from_min_size(
        egui::pos2(r.center().x - 120.0, r.max.y - 13.0),
        Vec2::new(240.0, 13.0),
    );
    painter.rect_filled(plate, 0.0, PANEL);
    painter.text(
        plate.center(),
        egui::Align2::CENTER_CENTER,
        "S O F T W A R E  •  N E R D",
        egui::FontId::proportional(9.0),
        Color32::from_rgb(204, 181, 128),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_places_thirty_nine_keys() {
        let area = Rect::from_min_size(egui::pos2(0.0, 0.0), DESIGN);
        let layout = Layout::new(area);
        assert_eq!(layout.keys.len(), 39);
        // Every key sits inside the case.
        for key in &layout.keys {
            assert!(area.contains(key.cap.center()), "key {:?} is outside", key.spec.key);
        }
    }

    #[test]
    fn the_lcd_sits_in_the_bezel() {
        let area = Rect::from_min_size(egui::pos2(0.0, 0.0), DESIGN);
        let layout = Layout::new(area);
        assert!(layout.bezel.contains(layout.lcd.center()));
        assert!(layout.lcd.width() > 0.0 && layout.lcd.height() > 0.0);
    }

    #[test]
    fn a_key_is_found_under_its_centre() {
        let area = Rect::from_min_size(egui::pos2(0.0, 0.0), DESIGN);
        let layout = Layout::new(area);
        let centre = layout.keys[0].cap.center();
        let found = layout.key_at(centre).expect("a key at its own centre");
        assert_eq!(found.key, layout.keys[0].spec.key);
        // Nothing lives outside the keyboard.
        assert!(layout.key_at(egui::pos2(-100.0, -100.0)).is_none());
    }

    #[test]
    fn the_design_keeps_its_proportions_when_scaled() {
        // A smaller area scales the whole face down but keeps the aspect ratio.
        let area = Rect::from_min_size(egui::pos2(0.0, 0.0), DESIGN * 0.5);
        let layout = Layout::new(area);
        let ratio = layout.case.width() / layout.case.height();
        let expected = DESIGN.x / DESIGN.y;
        assert!((ratio - expected).abs() < 0.01);
    }
}
