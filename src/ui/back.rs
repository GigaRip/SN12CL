// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! The underside of the calculator: the quick-reference label on the real machine's
//! back, on the moulded case. (Port of BackView.swift.) It has worked examples for
//! dates, simple interest, amortization, bonds and depreciation, each with the keys to
//! press, and where the statistics are kept.
//!
//! The Swift view draws on a Canvas 802 × 562 points, scaled to the view; every
//! coordinate here is that Canvas's, and `Canvas` does the scaling. The case, the
//! battery diagram and the drawing helpers are the same as SN15CL's back label.

use std::f32::consts::PI;

use egui::epaint::{Mesh, TextShape, Vertex};
use egui::{Align2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use super::legend::{self, Face};

/// The size the label is laid out at. It is scaled to whatever size it is given.
pub const SIZE: Vec2 = Vec2::new(802.0, 562.0);
const LINE: f32 = 1.4;

const fn grey(white: f32) -> Color32 {
    let v = (white * 255.0 + 0.5) as u8;
    Color32::from_rgb(v, v, v)
}

const fn rgb(r: f32, g: f32, b: f32) -> Color32 {
    Color32::from_rgb((r * 255.0 + 0.5) as u8, (g * 255.0 + 0.5) as u8, (b * 255.0 + 0.5) as u8)
}

/// The label is printed in gold.
const INK: Color32 = rgb(0.89, 0.87, 0.76);

/// Helvetica-Bold, Helvetica-BoldOblique and Times-Bold.
const BOLD: Face = Face::SansBold;
const OBLIQUE: Face = Face::SansBoldItalic;
const SERIF: Face = Face::SerifBold;

/// Draws the back into `rect`.
pub fn draw(ui: &egui::Ui, rect: Rect) {
    let c = Canvas {
        painter: ui.painter(),
        origin: rect.min,
        sx: rect.width() / SIZE.x,
        sy: rect.height() / SIZE.y,
    };
    draw_case(&c);
    draw_battery_diagram(&c);
    draw_sums_table(&c);
    draw_examples(&c);
    draw_credit(&c);
}

// MARK: - The canvas

/// A painter working in the label's own points.
struct Canvas<'a> {
    painter: &'a Painter,
    origin: Pos2,
    sx: f32,
    sy: f32,
}

type P = (f32, f32);

impl Canvas<'_> {
    fn p(&self, (x, y): P) -> Pos2 {
        Pos2::new(self.origin.x + x * self.sx, self.origin.y + y * self.sy)
    }

    /// A length: line widths and font sizes, which SwiftUI scales with the drawing.
    fn s(&self, v: f32) -> f32 {
        v * (self.sx + self.sy) / 2.0
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.p((x, y)), self.p((x + w, y + h)))
    }

    fn stroke(&self, points: &[P], width: f32) {
        self.stroke_in(points, width, INK);
    }

    fn stroke_in(&self, points: &[P], width: f32, color: Color32) {
        let points = points.iter().map(|&q| self.p(q)).collect();
        self.painter.add(Shape::line(points, Stroke::new(self.s(width), color)));
    }

    fn stroke_closed(&self, points: &[P], width: f32, color: Color32) {
        let points = points.iter().map(|&q| self.p(q)).collect();
        self.painter.add(Shape::closed_line(points, Stroke::new(self.s(width), color)));
    }

    fn stroke_rect(&self, x: f32, y: f32, w: f32, h: f32, width: f32) {
        self.stroke_closed(&rect_points(x, y, w, h), width, INK);
    }

    /// Fills a simple polygon, convex or not, in one colour.
    fn fill(&self, points: &[P], color: Color32) {
        self.fill_with(points, |_| color);
    }

    /// Fills a simple polygon with a colour worked out at each corner. Within each
    /// triangle the colour is interpolated, which is exact for a two-colour linear gradient.
    fn fill_with(&self, points: &[P], color: impl Fn(P) -> Color32) {
        let mut mesh = Mesh::default();
        for &q in points {
            mesh.vertices.push(Vertex {
                pos: self.p(q),
                uv: egui::epaint::WHITE_UV,
                color: color(q),
            });
        }
        mesh.indices = triangulate(points);
        self.painter.add(Shape::mesh(mesh));
    }

    /// `text` in Swift's BackView: one string, its point at `anchor` of its frame.
    fn text(&self, string: &str, at: P, size: f32, anchor: Align2) {
        self.painter
            .text(self.p(at), anchor, string, legend::font(BOLD, self.s(size)), INK);
    }

    fn galley(&self, piece: &Piece) -> std::sync::Arc<egui::Galley> {
        self.painter
            .layout_no_wrap(piece.string.clone(), legend::font(piece.face, self.s(piece.size)), INK)
    }

    /// The pieces' width, in the label's points.
    fn width(&self, pieces: &[Piece]) -> f32 {
        pieces.iter().map(|piece| self.galley(piece).size().x).sum::<f32>() / self.sx
    }

    /// Draws the pieces one after another along a line, each centred on it vertically.
    /// `anchor` 0 starts them at the point, 0.5 centres them on it and 1 ends them there.
    /// Returns where they ended.
    fn run(&self, pieces: &[Piece], (x, y): P, anchor: f32) -> f32 {
        let mut x = x - self.width(pieces) * anchor;
        for piece in pieces {
            let galley = self.galley(piece);
            let width = galley.size().x / self.sx;
            let at = self.p((x, y + piece.drop));
            self.painter
                .galley(Pos2::new(at.x, at.y - galley.size().y / 2.0), galley, INK);
            x += width;
        }
        x
    }

    /// A line with an arrowhead at its far end.
    fn arrow(&self, start: P, end: P, head: f32, width: f32) {
        let angle = (end.1 - start.1).atan2(end.0 - start.0);
        let base = (end.0 - angle.cos() * head, end.1 - angle.sin() * head);
        self.stroke(&[start, base], width);
        let tip = vec![
            self.p(end),
            self.p((base.0 - angle.sin() * head * 0.5, base.1 + angle.cos() * head * 0.5)),
            self.p((base.0 + angle.sin() * head * 0.5, base.1 - angle.cos() * head * 0.5)),
        ];
        self.painter.add(Shape::convex_polygon(tip, INK, Stroke::NONE));
    }

    /// The pieces turned a quarter turn to read up the page, centred on the point.
    fn run_up(&self, pieces: &[Piece], (x, y): P) {
        // Turned, the pieces run up from the bottom of their span, each centred on x.
        let mut along = y + self.width(pieces) / 2.0;
        for piece in pieces {
            let galley = self.galley(piece);
            let (w, h) = (galley.size().x, galley.size().y);
            // The galley's top left, which the turn is made about, sits half its height
            // left of the line it is centred on.
            let at = self.p((x + piece.drop, along));
            let pos = Pos2::new(at.x - h / 2.0, at.y);
            self.painter
                .add(TextShape::new(pos, galley, INK).with_angle(-PI / 2.0));
            along -= w / self.sy;
        }
    }

    /// The width of a stretch of plain lettering, `≷` included.
    fn plain_width(&self, string: &str, size: f32) -> f32 {
        string
            .split('≷')
            .map(|part| if part.is_empty() { 0.0 } else { self.width(&[Piece::plain(part, size)]) })
            .sum::<f32>()
            + string.matches('≷').count() as f32 * exchange_width(size)
    }

    /// Plain lettering starting at the point. No font here has `≷`, so it is drawn: a
    /// "greater than" over a "less than", as Helvetica sets it. Returns where it ended.
    fn plain(&self, string: &str, (x, y): P, size: f32) -> f32 {
        let mut x = x;
        for (index, part) in string.split('≷').enumerate() {
            if index > 0 {
                let w = exchange_width(size);
                let (left, right) = (x + size * 0.07, x + w - size * 0.07);
                let (top, bottom) = (y - size * 0.40, y + size * 0.36);
                let half = (bottom - top) * 0.44;
                let width = size * 0.085;
                self.stroke(&[(left, top), (right, top + half / 2.0), (left, top + half)], width);
                self.stroke(&[(right, bottom - half), (left, bottom - half / 2.0), (right, bottom)], width);
                x += w;
            }
            if !part.is_empty() {
                x = self.run(&[Piece::plain(part, size)], (x, y), 0.0);
            }
        }
        x
    }

    /// A line of the label's lettering with keys and arrows in it. In the markup a key
    /// is written in square brackets, a subscript in braces, and → is drawn as an arrow.
    /// Returns where it ended.
    fn line(&self, markup: &str, (x, y): P, size: f32) -> f32 {
        let mut x = x;
        let mut plain = String::new();
        let mut chars = markup.chars();
        while let Some(character) = chars.next() {
            match character {
                '[' | '{' => {
                    if !plain.is_empty() {
                        x = self.plain(&plain, (x, y), size);
                        plain.clear();
                    }
                    let close = if character == '[' { ']' } else { '}' };
                    let inner: String = chars.by_ref().take_while(|&c| c != close).collect();
                    if character == '[' {
                        let legend = size - 1.2;
                        let (bx, by) = (x + 0.8, y - size * 0.62);
                        let (bw, bh) = (self.plain_width(&inner, legend) + 4.6, size * 1.24);
                        self.stroke_rect(bx, by, bw, bh, 0.9);
                        let start = bx + bw / 2.0 - self.plain_width(&inner, legend) / 2.0;
                        self.plain(&inner, (start, y + 0.2), legend);
                        x = bx + bw + 1.4;
                    } else {
                        x = self.run(&[Piece::low_at(&inner, size * 0.66)], (x + 0.4, y), 0.0);
                    }
                }
                '→' => {
                    if !plain.is_empty() {
                        x = self.plain(&plain, (x, y), size);
                        plain.clear();
                    }
                    self.arrow((x + 1.0, y), (x + 13.0, y), 4.6, 1.2);
                    x += 14.0;
                }
                _ => plain.push(character),
            }
        }
        if !plain.is_empty() {
            x = self.plain(&plain, (x, y), size);
        }
        x
    }
}

/// How much room a drawn `≷` takes at a size.
fn exchange_width(size: f32) -> f32 {
    size * 0.58
}

fn rect_points(x: f32, y: f32, w: f32, h: f32) -> Vec<P> {
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// Points along a circular arc, as SwiftUI's `addArc(center:radius:startAngle:endAngle:clockwise:)`
/// draws it in a view's flipped coordinates: `clockwise` false runs the angle up, true down.
fn arc(centre: P, radius: f32, start: f32, end: f32, clockwise: bool) -> Vec<P> {
    let mut end = end;
    if clockwise {
        while end > start {
            end -= 2.0 * PI;
        }
    } else {
        while end < start {
            end += 2.0 * PI;
        }
    }
    let steps = ((end - start).abs() * radius / 2.0).ceil().clamp(8.0, 96.0) as usize;
    (0..=steps)
        .map(|i| {
            let a = start + (end - start) * i as f32 / steps as f32;
            (centre.0 + radius * a.cos(), centre.1 + radius * a.sin())
        })
        .collect()
}

/// Points along a quadratic curve from `a` to `b` with control `c`, `a` left out.
fn quad(a: P, c: P, b: P) -> Vec<P> {
    (1..=12)
        .map(|i| {
            let t = i as f32 / 12.0;
            let u = 1.0 - t;
            (
                u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0,
                u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1,
            )
        })
        .collect()
}

/// Ear-clipping triangulation of a simple polygon: indices into `points`.
fn triangulate(points: &[P]) -> Vec<u32> {
    let n = points.len();
    if n < 3 {
        return vec![];
    }
    let cross = |o: P, a: P, b: P| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let area: f32 = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    let sign = if area >= 0.0 { 1.0 } else { -1.0 };
    let mut left: Vec<usize> = (0..n).collect();
    let mut indices = vec![];
    let mut guard = 0;
    while left.len() > 3 && guard < n * n {
        guard += 1;
        let m = left.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (left[(i + m - 1) % m], left[i], left[(i + 1) % m]);
            let (a, b, c) = (points[ia], points[ib], points[ic]);
            if cross(a, b, c) * sign <= 1e-6 {
                continue;
            }
            let inside = left.iter().any(|&j| {
                if j == ia || j == ib || j == ic {
                    return false;
                }
                let q = points[j];
                cross(a, b, q) * sign >= 0.0 && cross(b, c, q) * sign >= 0.0 && cross(c, a, q) * sign >= 0.0
            });
            if inside {
                continue;
            }
            indices.extend([ia as u32, ib as u32, ic as u32]);
            left.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if left.len() == 3 {
        indices.extend(left.iter().map(|&i| i as u32));
    }
    indices
}

// MARK: - Case

/// The label's outline: one sticker, notched at the corners to clear the feet and
/// stepped at the top left to clear the battery door, every corner rounded a little,
/// as a die-cut label has.
fn sticker() -> Vec<P> {
    // Outer edges line up with the feet's outer edges; each notch clears its foot by 4 points.
    let corners: [P; 12] = [
        (10.0, 110.0),
        (210.0, 110.0),
        (210.0, 54.0),
        (714.0, 54.0),
        (714.0, 110.0),
        (792.0, 110.0),
        (792.0, 448.0),
        (714.0, 448.0),
        (714.0, 522.0),
        (88.0, 522.0),
        (88.0, 448.0),
        (10.0, 448.0),
    ];
    let radius = 5.0;
    let n = corners.len();
    let mut points = vec![];
    for i in 0..n {
        let (a, b, c) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
        let unit = |from: P, to: P| {
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let length = (dx * dx + dy * dy).sqrt();
            (dx / length, dy / length)
        };
        // Every corner is square, so the arc's centre is a radius in along both edges.
        let (ua, uc) = (unit(b, a), unit(b, c));
        let centre = (b.0 + (ua.0 + uc.0) * radius, b.1 + (ua.1 + uc.1) * radius);
        for step in 0..=6 {
            let t = step as f32 / 6.0 * PI / 2.0;
            points.push((
                centre.0 - radius * (uc.0 * t.cos() + ua.0 * t.sin()),
                centre.1 - radius * (uc.1 * t.cos() + ua.1 * t.sin()),
            ));
        }
    }
    points
}

fn draw_case(c: &Canvas) {
    let (w, h) = (SIZE.x, SIZE.y);
    let body = c.rect(0.0, 0.0, w, h);
    let radius = c.s(12.0);
    super::front::rounded_gradient(
        c.painter,
        body,
        radius,
        &[(0.0, grey(0.135)), (0.5, grey(0.115)), (1.0, grey(0.085))],
        true,
    );
    c.painter
        .rect_stroke(body, radius, Stroke::new(c.s(1.0), grey(0.27)));

    // The lip along the front edge.
    c.stroke_in(&[(10.0, 544.0), (w - 10.0, 544.0)], 1.5, grey(0.05));

    // Battery door: it runs up to the top edge, with three grip ridges near the top.
    let door = [(89.0, 0.0), (89.0, 16.0), (94.0, 16.0), (94.0, 106.0), (206.0, 106.0), (206.0, 0.0)];
    c.fill(&door, grey(0.145));
    c.stroke_in(&door, 1.5, grey(0.04));
    for index in 0..3 {
        let y = 41.0 + index as f32 * 7.0;
        c.stroke_in(&[(99.0, y), (201.0, y)], 2.5, grey(0.06));
        c.stroke_in(&[(99.0, y + 2.0), (201.0, y + 2.0)], 0.7, grey(0.22));
    }

    // Along the top the case slopes away to a thinner edge. The slope catches the
    // light, and ends in a crease that runs the full width, door included, just above
    // the grips. The slope is the band above the crease, inside the case's round corners.
    let crease = 33.0;
    let mut slope = arc((12.0, 12.0), 12.0, PI, 1.5 * PI, false);
    slope.extend(arc((w - 12.0, 12.0), 12.0, 1.5 * PI, 2.0 * PI, false));
    slope.extend([(w, crease), (0.0, crease)]);
    // White at that opacity, blended as SwiftUI blends it, in sRGB. (`from_white_alpha`
    // takes the opacity as linear light, which comes out about twice as bright.)
    let white = |opacity: f32| {
        let a = (opacity * 255.0).round() as u8;
        Color32::from_rgba_premultiplied(a, a, a, a)
    };
    let (top, bottom) = (white(0.075), white(0.03));
    c.fill_with(&slope, |(_, y)| lerp(top, bottom, y / crease));
    c.stroke_in(&[(1.0, crease), (w - 1.0, crease)], 1.5, grey(0.05));
    c.stroke_in(&[(1.0, crease + 1.5), (w - 1.0, crease + 1.5)], 0.7, grey(0.2));

    // Rubber feet, one in each corner.
    for (x, y) in [(10.0, 58.0), (718.0, 58.0), (10.0, 452.0), (718.0, 452.0)] {
        let foot = c.rect(x, y, 74.0, 48.0);
        super::front::rounded_gradient(
            c.painter,
            foot,
            c.s(4.0),
            &[(0.0, rgb(0.20, 0.21, 0.24)), (1.0, rgb(0.15, 0.16, 0.18))],
            true,
        );
        c.painter
            .rect_stroke(foot, c.s(4.0), Stroke::new(c.s(1.0), grey(0.05)));
    }

    // The printed label: a matte black sticker, darker than the case it is stuck to.
    let sticker = sticker();
    c.fill(&sticker, grey(0.045));
    c.stroke_closed(&sticker, 0.8, grey(0.17));
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

// MARK: - Drawing pieces

/// One piece of a line of mixed lettering: its font and size, and how far it is
/// dropped below the line, for subscripts, or raised above it.
#[derive(Clone)]
struct Piece {
    string: String,
    face: Face,
    size: f32,
    drop: f32,
}

impl Piece {
    fn new(string: &str, size: f32, drop: f32) -> Piece {
        Piece {
            string: string.into(),
            face: BOLD,
            size,
            drop,
        }
    }

    fn plain(string: &str, size: f32) -> Piece {
        Piece::new(string, size, 0.0)
    }

    fn variable(string: &str, size: f32) -> Piece {
        Piece {
            face: OBLIQUE,
            ..Piece::plain(string, size)
        }
    }

    fn serif(string: &str, size: f32) -> Piece {
        Piece {
            face: SERIF,
            ..Piece::plain(string, size)
        }
    }

    /// A subscript, 7 points unless given.
    fn low(string: &str) -> Piece {
        Piece::new(string, 7.0, 3.0)
    }

    fn low_at(string: &str, size: f32) -> Piece {
        Piece::new(string, size, 3.0)
    }

    /// A superscript.
    fn high_at(string: &str, size: f32) -> Piece {
        Piece::new(string, size, -3.5)
    }
}

// MARK: - Battery

fn draw_battery_diagram(c: &Canvas) {
    // The mark beside the cells, with its number.
    let mark = (36.0, 150.0, 25.0, 25.0);
    let centre = (mark.0 + mark.2 / 2.0, mark.1 + mark.3 / 2.0);
    c.painter
        .circle_stroke(c.p(centre), c.s(12.5), Stroke::new(c.s(1.3), INK));
    c.painter
        .circle_stroke(c.p(centre), c.s(8.5), Stroke::new(c.s(1.0), INK));
    c.stroke(&arc(centre, 4.5, 200f32.to_radians(), 20f32.to_radians(), false), 1.0);
    c.text("871B", (mark.0 + mark.2 + 1.0, mark.1 + mark.3 - 1.0), 7.5, Align2::LEFT_CENTER);

    // Three cells side by side, each with a rounded end and its terminal cap.
    for index in 0..3 {
        let x = 104.0 + index as f32 * 39.0;
        let (top, bottom) = (130.0, 198.0);
        let mut cell = vec![(x, top), (x + 17.0, top)];
        cell.extend(quad((x + 17.0, top), (x + 26.0, top), (x + 26.0, top + 10.0)));
        cell.push((x + 26.0, bottom - 10.0));
        cell.extend(quad((x + 26.0, bottom - 10.0), (x + 26.0, bottom), (x + 17.0, bottom)));
        cell.push((x, bottom));
        c.stroke_closed(&cell, 1.4, INK);
        let mut cap = vec![(x + 26.0, top + 10.0)];
        cap.extend(quad((x + 26.0, top + 10.0), (x + 31.0, top + 10.0), (x + 31.0, top + 16.0)));
        cap.push((x + 31.0, bottom - 16.0));
        cap.extend(quad((x + 31.0, bottom - 16.0), (x + 31.0, bottom - 10.0), (x + 26.0, bottom - 10.0)));
        c.stroke(&cap, 1.1);
    }
    c.text("#1", (195.0, 165.0), 9.5, Align2::CENTER_CENTER);
}


// MARK: - Statistics registers

fn draw_sums_table(c: &Canvas) {
    let header = 24.0;
    let (bx, by, bw, bh) = (122.0, 251.0, 72.0, 171.0);
    c.stroke_rect(bx, by, bw, bh, 1.6);
    c.stroke(&[(bx, by + header), (bx + bw, by + header)], LINE);
    c.run(&[Piece::serif("Σ", 14.0)], (bx + bw / 2.0, by + header / 2.0), 0.5);
    let size = 10.0;
    let sigma = || Piece::serif("Σ", size + 1.0);
    let sums: Vec<Vec<Piece>> = vec![
        vec![Piece::variable("n", size)],
        vec![sigma(), Piece::variable("x", size)],
        vec![sigma(), Piece::variable("x", size), Piece::high_at("2", 6.5)],
        vec![sigma(), Piece::variable("y", size)],
        vec![sigma(), Piece::variable("y", size), Piece::high_at("2", 6.5)],
        vec![sigma(), Piece::variable("xy", size)],
    ];
    let row = (bh - header - 8.0) / sums.len() as f32;
    for (index, sum) in sums.iter().enumerate() {
        let y = by + header + 4.0 + row * (index as f32 + 0.5);
        c.run(sum, (bx + 30.0, y), 1.0);
        c.arrow((bx + 33.0, y), (bx + 48.0, y), 5.0, 1.3);
        c.run(
            &[Piece::plain("R", size), Piece::low(&(index + 1).to_string())],
            (bx + 51.0, y),
            0.0,
        );
    }
}

// MARK: - Worked examples

/// One example: the height it is given, what is given, and the numbered steps that
/// work it out.
struct Example {
    height: f32,
    given: &'static [&'static str],
    steps: &'static [(&'static str, &'static str)],
}

/// The label's sections, each with its examples.
const SECTIONS: &[(&str, &[Example])] = &[
    (
        "DATE",
        &[
            Example {
                height: 46.0,
                given: &["5/31/81 + 120 = ? *", "(31/5/81 + 120 = ?)†"],
                steps: &[
                    ("1)", "5.311981 [ENTER] 120"),
                    ("", "(31.051981 [ENTER] 120)"),
                    ("2)", "[g][DATE]"),
                ],
            },
            Example {
                height: 59.0,
                given: &["6/3/83 → 10/15/84 *", "(3/6/83 → 15/10/84)†", "= ? ΔDYS"],
                steps: &[
                    ("1)", "6.031983 [ENTER] 10.151984"),
                    ("", "(3.061983 [ENTER] 15.101984)"),
                    ("2)", "[g][ΔDYS] → ΔDYS (365)"),
                    ("(3)", "[x≷y] → ΔDYS (360)"),
                ],
            },
        ],
    ),
    (
        "INT",
        &[Example {
            height: 72.0,
            given: &["N = 60 DYS", "I = 7%", "PV = 450"],
            steps: &[
                ("1)", "60 [n] 7 [i] 450 [CHS][PV]"),
                ("2)", "[f][INT] → INT (360)"),
                ("(3A)", "[+] → PV + INT (360)"),
                ("(3B)", "[R↓][x≷y] → INT (365)"),
                ("(3C)", "[R↓][+] → PV + INT (365)"),
            ],
        }],
    ),
    (
        "AMORT",
        &[Example {
            height: 57.0,
            given: &["N = 30", "I = 13¾ %", "PV = 50 000", "# PMT\u{2019}S = 12"],
            steps: &[
                ("1)", "30 [g][12×] 13.75 [g][12÷] 50000 [PV]"),
                ("2)", "[PMT] 0 [n]"),
                ("3)", "12 [f][AMORT] → PMT{INT}"),
                ("4)", "[x≷y] → PMT{PV}"),
            ],
        }],
    ),
    (
        "BOND",
        &[
            Example {
                height: 58.0,
                given: &["YTM = 8¼ %", "COUPON = 6¾ %", "4/28/82 → 6/4/96 *", "(28/4/82 → 4/6/96)†"],
                steps: &[
                    ("1)", "8.25 [i] 6.75 [PMT]"),
                    ("2)", "4.281982 [ENTER] 6.041996"),
                    ("", "(28.041982 [ENTER] 4.061996)"),
                    ("3)", "[f][PRICE]"),
                ],
            },
            Example {
                height: 57.0,
                given: &["PRICE = 88½ %", "COUPON = 6¾ %", "4/28/82 → 6/4/96 *", "(28/4/82 → 4/6/96)†"],
                steps: &[
                    ("1)", "88.5 [PV] 6.75 [PMT]"),
                    ("2)", "4.281982 [ENTER] 6.041996"),
                    ("", "(28.041982 [ENTER] 4.061996)"),
                    ("3)", "[f][YTM]"),
                ],
            },
        ],
    ),
    (
        "DEPR",
        &[Example {
            height: 70.0,
            given: &["COST = 10 000", "SALV = 500", "LIFE = 5 YRS", "% DB = 125", "YR # = 1"],
            steps: &[
                ("1)", "10000 [PV] 500 [FV] 5 [n]"),
                ("(2A)", "1 [f][SL] → DEP{1} (SL)"),
                ("(2B)", "1 [f][SOYD] → DEP{1} (SOYD)"),
                ("(2C)", "125 [i] 1 [f][DB] → DEP{1} (DB)"),
                ("(3)", "[x≷y] → RDV{1}"),
            ],
        }],
    ),
];

fn draw_examples(c: &Canvas) {
    let (left, right, top) = (290.0, 650.0, 76.0);
    let names = left + 21.0;
    let given = names + 8.0;
    let numbers = left + 160.0;
    let keys = left + 190.0;
    let pitch = 11.9;
    let size = 9.2;
    let mut y = top;
    for (name, examples) in SECTIONS {
        let section_top = y;
        for (index, example) in examples.iter().enumerate() {
            if index > 0 {
                c.stroke(&[(names, y), (right, y)], LINE);
            }
            let count = example.given.len().max(example.steps.len()) as f32;
            let first = y + (example.height - pitch * count) / 2.0 + pitch / 2.0 + 0.3;
            for (row, string) in example.given.iter().enumerate() {
                c.line(string, (given, first + pitch * row as f32), size);
            }
            for (row, (number, step)) in example.steps.iter().enumerate() {
                let at = first + pitch * row as f32;
                // A step in brackets starts a little to the left, so the digits line up.
                let x = if number.starts_with('(') { numbers - 6.0 } else { numbers };
                c.line(number, (x, at), size);
                c.line(step, (keys, at), size);
            }
            y += example.height;
        }
        if section_top > top {
            c.stroke(&[(left, section_top), (right, section_top)], LINE);
        }
        // The section's name reads up the side.
        c.run_up(&[Piece::plain(name, size)], ((left + names) / 2.0 + 0.3, (section_top + y) / 2.0));
    }
    c.stroke_rect(left, top, right - left, y - top, 1.6);
    c.stroke(&[(names, top), (names, y)], LINE);

    // Which date format each mark stands for.
    c.line("*  [g][M.DY]", (left + 16.0, y + 10.5), 8.4);
    c.line("†  [g][D.MY]", (left + 88.0, y + 10.5), 8.4);
}

// MARK: - Credit

/// Where the real label has its notice of compliance, up the right-hand side.
fn draw_credit(c: &Canvas) {
    let lines = ["\u{201C}Built with admiration and care", "by softwarenerd using AI.\u{201D}"];
    for (index, string) in lines.iter().enumerate() {
        // Turned a quarter turn about (684, 396); each line's top left in the turned frame
        // is (0 or 5, 13.5 per line), which lands here on the page.
        let along = if index == 0 { 0.0 } else { 5.0 };
        let at = c.p((684.0 + index as f32 * 13.5, 396.0 - along));
        let mut job = egui::text::LayoutJob::default();
        job.append(
            string,
            0.0,
            egui::TextFormat {
                font_id: legend::font(BOLD, c.s(9.5)),
                extra_letter_spacing: c.s(0.6),
                color: INK,
                ..Default::default()
            },
        );
        let galley = c.painter.layout_job(job);
        c.painter
            .add(TextShape::new(at, galley, INK).with_angle(-PI / 2.0));
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_is_two_triangles() {
        assert_eq!(triangulate(&rect_points(0.0, 0.0, 2.0, 2.0)).len(), 6);
    }

    #[test]
    fn the_sticker_and_the_door_triangulate_whole() {
        // A simple polygon of n corners is n − 2 triangles, whichever way it winds.
        let sticker = sticker();
        assert_eq!(triangulate(&sticker).len(), (sticker.len() - 2) * 3);
        let door = [(89.0, 0.0), (89.0, 16.0), (94.0, 16.0), (94.0, 106.0), (206.0, 106.0), (206.0, 0.0)];
        assert_eq!(triangulate(&door).len(), (door.len() - 2) * 3);
        let mut reversed = door.to_vec();
        reversed.reverse();
        assert_eq!(triangulate(&reversed).len(), (door.len() - 2) * 3);
    }

    #[test]
    fn arcs_run_the_way_swiftui_draws_them() {
        // Counterclockwise in angle (clockwise false) from -90° to 90° bulges right.
        let bulge = arc((0.0, 0.0), 10.0, -PI / 2.0, PI / 2.0, false);
        assert!(bulge.iter().all(|&(x, _)| x >= -1e-4));
        // Clockwise from 0 to a negative angle rises (y down).
        let rise = arc((0.0, 0.0), 10.0, 0.0, -0.5, true);
        assert!(rise.iter().all(|&(_, y)| y <= 1e-4));
        assert_eq!(rise.len(), 9);
    }
}
