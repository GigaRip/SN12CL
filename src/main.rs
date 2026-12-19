// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! The SN-12C desktop app. (Port of SN12CApp.swift and CalculatorView.swift.)
//!
//! The window is the calculator's face: it draws the engine's state and forwards key
//! events, mouse and keyboard, to it. All the calculator's behaviour lives in the
//! library; nothing here decides what a key does.

mod ui;

use egui::Context;
use sn12c::calculator::Key;
use ui::front::{self, Layout};
use ui::Model;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([front::DESIGN.x, front::DESIGN.y])
            .with_resizable(false)
            .with_title("SN-12C"),
        ..Default::default()
    };
    eframe::run_native(
        "SN-12C",
        options,
        Box::new(|cc| {
            install_fallback_fonts(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}

/// Adds a system font as a fallback for the glyphs egui's bundled Ubuntu-Light
/// lacks: the superscripts ˣ and ʸ, the R↓ arrow, and the combining macron and
/// circumflex over the x in the statistics legends. egui walks a family's fonts
/// in order, so the bundled face stays primary and a fallback only supplies the
/// glyphs it is missing. The fonts are found by path and skipped when absent;
/// with none installed the app still runs, minus those few characters.
fn install_fallback_fonts(ctx: &Context) {
    const CANDIDATES: &[(&str, &str)] = &[
        (
            "LiberationSans",
            "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        ),
        (
            "DejaVuSans",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ),
        (
            "NotoSans",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ),
    ];

    let mut defs = egui::FontDefinitions::default();
    let mut added = false;
    for (name, path) in CANDIDATES {
        if let Ok(bytes) = std::fs::read(path) {
            defs.font_data
                .insert((*name).to_owned(), egui::FontData::from_owned(bytes));
            added = true;
        }
    }
    if !added {
        return;
    }
    for family in [
        egui::FontFamily::Proportional,
        egui::FontFamily::Monospace,
    ] {
        if let Some(list) = defs.families.get_mut(&family) {
            for (name, _) in CANDIDATES {
                if defs.font_data.contains_key(*name) {
                    list.push((*name).to_owned());
                }
            }
        }
    }
    ctx.set_fonts(defs);
}

struct App {
    model: Model,
    /// True while the calculator is turned over to show its back.
    showing_back: bool,
    /// The key the pointer is holding, so its up can be reported once.
    captured_key: Option<Key>,
    prev_pointer_down: bool,
}

impl App {
    fn new() -> App {
        App {
            model: Model::load(),
            showing_back: false,
            captured_key: None,
            prev_pointer_down: false,
        }
    }

    /// The pointer over the face: a key goes down under it and up when it leaves.
    fn handle_pointer(&mut self, ctx: &Context, layout: &Layout) {
        let down = ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
        let pos = ctx.input(|i| i.pointer.latest_pos());
        let just_down = down && !self.prev_pointer_down;
        self.prev_pointer_down = down;

        if just_down {
            if let Some(pos) = pos {
                if layout.badge.contains(pos) {
                    // The badge turns the calculator over.
                    self.showing_back = true;
                    return;
                }
                if let Some(spec) = layout.key_at(pos) {
                    self.captured_key = Some(spec.key);
                    self.model.key_down(spec.key);
                }
            }
        }
        if !down && self.captured_key.take().is_some() {
            self.model.key_up();
        }
    }

    /// The Mac's keyboard, mapped to the calculator's keys after CalculatorView.shortcut.
    fn handle_keyboard(&mut self, ctx: &Context) {
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            match event {
                // Typed characters, pressed a moment at a time.
                egui::Event::Text(text) => {
                    for c in text.chars() {
                        if let Some(key) = text_shortcut(c) {
                            self.model.press(key);
                        }
                    }
                }
                // The control keys, reported going down and coming up.
                egui::Event::Key { key, pressed, .. } => {
                    match key {
                        egui::Key::Enter => {
                            if pressed {
                                self.model.key_down(Key::Enter);
                            } else {
                                self.model.key_up();
                            }
                        }
                        egui::Key::Backspace => {
                            if pressed {
                                self.model.press(Key::Clx);
                            }
                        }
                        egui::Key::Space => {
                            if pressed {
                                self.model.key_down(Key::Rs);
                            } else {
                                self.model.key_up();
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let layout = Layout::new(ui.max_rect());
                if self.showing_back {
                    ui::back::draw(ui, layout.case);
                    // Any press turns it face up again.
                    let just_down = ctx.input(|i| {
                        i.pointer.button_down(egui::PointerButton::Primary) && !self.prev_pointer_down
                    });
                    self.prev_pointer_down =
                        ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
                    if just_down {
                        self.showing_back = false;
                    }
                } else {
                    front::draw(ui, &layout, &self.model, self.captured_key);
                    self.handle_pointer(ctx, &layout);
                    self.handle_keyboard(ctx);
                }
                if self.model.tick() {
                    ctx.request_repaint();
                }
            });
    }
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}

/// The calculator key a typed character stands for, and the character it typed.
fn text_shortcut(c: char) -> Option<Key> {
    Some(match c {
        '0' => Key::D0,
        '1' => Key::D1,
        '2' => Key::D2,
        '3' => Key::D3,
        '4' => Key::D4,
        '5' => Key::D5,
        '6' => Key::D6,
        '7' => Key::D7,
        '8' => Key::D8,
        '9' => Key::D9,
        '+' => Key::Add,
        '-' => Key::Subtract,
        '*' => Key::Multiply,
        '/' => Key::Divide,
        '.' => Key::Dot,
        'e' | 'E' => Key::Eex,
        'f' | 'F' => Key::ShiftF,
        'g' | 'G' => Key::ShiftG,
        's' | 'S' => Key::Sto,
        'r' | 'R' => Key::Rcl,
        'n' | 'N' => Key::Chs,
        _ => return None,
    })
}