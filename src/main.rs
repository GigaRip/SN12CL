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
            // Only the case is drawn: around its rounded corners the desktop shows through,
            // as in the Swift app's window and its screenshots.
            .with_transparent(true)
            .with_title("SN-12C")
            // Matches the .desktop file, so launchers and docks pair the window with it.
            .with_app_id("com.gigarip.sn12c"),
        ..Default::default()
    };
    eframe::run_native(
        "SN-12C",
        options,
        Box::new(|cc| {
            ui::legend::install(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}

struct App {
    model: Model,
    /// True while the calculator is turned over to show its back.
    showing_back: bool,
    /// The key the pointer is holding, so its up can be reported once.
    captured_key: Option<Key>,
}

impl App {
    fn new() -> App {
        App {
            model: Model::load(),
            showing_back: false,
            captured_key: None,
        }
    }

    /// The pointer: a key goes down under it and up when the button is released. Presses
    /// and releases are taken from the frame's events in order, so a quick tap whose
    /// press and release arrive in the same frame still reaches the calculator.
    fn handle_pointer(&mut self, ctx: &Context, layout: &Layout) {
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            let egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                ..
            } = event
            else {
                continue;
            };
            if pressed {
                if self.showing_back {
                    // Any press turns it face up again.
                    self.showing_back = false;
                } else if layout.badge.contains(pos) {
                    // The badge turns the calculator over.
                    self.showing_back = true;
                } else if let Some(spec) = layout.key_at(pos) {
                    self.captured_key = Some(spec.key);
                    self.model.key_down(spec.key);
                }
            } else if self.captured_key.take().is_some() {
                self.model.key_up();
            }
        }
        // A release that never arrived (the pointer left the window, say) still lets go.
        let down = ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
        if !down && self.captured_key.take().is_some() {
            self.model.key_up();
        }
    }

    /// The Mac's keyboard, mapped to the calculator's keys after CalculatorView.shortcut.
    /// Down and up are reported separately so a key can be held; the system's own key
    /// repeat is left out, as in the Swift app.
    fn handle_keyboard(&mut self, ctx: &Context) {
        let events = ctx.input(|i| i.events.clone());
        // Whether the last key reported going down was a repeat. egui-winit sends a
        // key's Text right after its Key event, and only the Key event says it repeats.
        let mut repeating = false;
        for event in events {
            match event {
                // Typed characters, pressed a moment at a time.
                egui::Event::Text(text) => {
                    if repeating {
                        continue;
                    }
                    for c in text.chars() {
                        if let Some(key) = text_shortcut(c) {
                            self.model.press(key);
                        }
                    }
                }
                // The control keys, reported going down and coming up.
                egui::Event::Key {
                    key,
                    pressed,
                    repeat,
                    ..
                } => {
                    if pressed {
                        repeating = repeat;
                    }
                    if repeat {
                        continue;
                    }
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
    /// Nothing behind the case, so its rounded corners show the desktop.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let layout = Layout::new(ui.max_rect());
                if self.showing_back {
                    ui::back::draw(ui, layout.case);
                    self.handle_pointer(ctx, &layout);
                } else {
                    front::draw(ui, &layout, &self.model, self.captured_key);
                    self.handle_pointer(ctx, &layout);
                    // The pointer may have turned it over; keys only reach the face.
                    if !self.showing_back {
                        self.handle_keyboard(ctx);
                    }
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