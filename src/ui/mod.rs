// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! The desktop app's model and view modules. (Port of CalculatorModel.swift and the
//! SwiftUI views.) The engine stays in the library; this only renders its state and
//! forwards key events, as AGENTS.md asks.

pub mod back;
pub mod front;
pub mod lcd;
pub mod layout;
pub mod legend;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use sn12c::calculator::{Calculator, Key, Lcd, LcdCell};

/// How long each half of a blink or the "running" flash lasts.
const FLASH_INTERVAL: Duration = Duration::from_millis(300);
/// How long a display shown only while a key is held stays up for a plain press.
const HOLD_RELEASE: Duration = Duration::from_millis(1200);
/// How long PSE holds the display before the program carries on.
const PAUSE_DISPLAY: Duration = Duration::from_millis(1000);
/// Program steps taken per frame while a program runs.
const RUN_BATCH: usize = 2_000;

/// Owns the calculator state, persists it (continuous memory), and handles what takes
/// time: keys being held, the blink after an overflow, and programs running.
/// (Port of CalculatorModel.swift.)
pub struct Model {
    pub calc: Calculator,
    /// Where the state is kept between launches.
    path: PathBuf,
    /// False during the dark half of the "running" flash.
    running_shown: bool,
    run_phase_start: Instant,
    /// False during the dark half of the blink that follows an overflow.
    blink_shown: bool,
    blink_phase_start: Instant,
    /// When a plain press's held display should go away.
    hold_release_at: Option<Instant>,
    /// PSE holds the display until this moment.
    pause_until: Option<Instant>,
}

impl Model {
    /// A model that picks up where the last one left off, in the app's data directory.
    pub fn load() -> Model {
        let path = state_path();
        let calc = std::fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice::<Calculator>(&data).ok())
            .map(|mut saved| {
                saved.transient = None;
                saved.held_action = None;
                // Like the real machine, it always wakes up in Run mode with nothing running.
                saved.program_mode = false;
                saved.running = false;
                saved.pausing = false;
                saved.waking_with_on = None;
                saved.self_test = None;
                saved.entry_keys = vec![];
                saved
            })
            .unwrap_or_default();
        Model {
            calc,
            path,
            running_shown: true,
            run_phase_start: Instant::now(),
            blink_shown: true,
            blink_phase_start: Instant::now(),
            hold_release_at: None,
            pause_until: None,
        }
    }

    /// What the display shows: the calculator's own LCD, with "running" blinking while
    /// a program runs and an overflowed number blinks after one.
    pub fn lcd(&self) -> Lcd {
        let mut lcd = self.calc.lcd();
        let hidden = if self.calc.running {
            self.calc.error.is_none() && !self.running_shown
        } else {
            self.calc.blinking() && !self.blink_shown
        };
        if hidden {
            lcd.cells = vec![LcdCell::BLANK; Lcd::CELL_COUNT];
        }
        lcd
    }

    /// A key goes down. Returns whether the calculator took it.
    pub fn key_down(&mut self, key: Key) -> bool {
        self.hold_release_at = None;
        let handled = self.calc.key_down(key);
        self.save();
        self.run_phase_start = Instant::now();
        self.blink_phase_start = Instant::now();
        handled
    }

    /// The key comes back up: held displays go away, and SST, R/S, GSB act.
    pub fn key_up(&mut self) {
        self.hold_release_at = None;
        self.calc.key_up();
        self.save();
        self.run_phase_start = Instant::now();
        self.blink_phase_start = Instant::now();
    }

    /// A press with nothing to say how long the key was down. Anything shown only while
    /// a key is held stays up for a moment, standing in for the hold.
    pub fn press(&mut self, key: Key) {
        self.key_down(key);
        if self.calc.transient.is_some() {
            self.hold_release_at = Some(Instant::now() + HOLD_RELEASE);
        }
    }

    /// Advances the blink, the "running" flash and any running program. Returns true if
    /// the display needs redrawing next frame.
    pub fn tick(&mut self) -> bool {
        let now = Instant::now();
        let mut repaint = false;

        // A plain press's held display goes away on its own.
        if let Some(at) = self.hold_release_at {
            if now >= at {
                self.key_up();
            }
            repaint = true;
        }

        if self.calc.running {
            if self.calc.pausing {
                // PSE: show X for about a second, then carry on.
                if self.pause_until.is_none() {
                    self.pause_until = Some(now + PAUSE_DISPLAY);
                }
                if now >= self.pause_until.take().unwrap() {
                    self.calc.pausing = false;
                    self.calc.running = true;
                }
            } else {
                // Step in small batches so the display stays live and any key can stop it.
                self.calc.run(RUN_BATCH);
                // Flash "running" on and off.
                let phase = (now - self.run_phase_start).as_millis() / FLASH_INTERVAL.as_millis();
                let shown = phase.is_multiple_of(2);
                self.running_shown = shown;
            }
            repaint = true;
        } else if self.calc.blinking() {
            // Toggle on and off every interval from a fixed reference.
            let phase = (now - self.blink_phase_start).as_millis() / FLASH_INTERVAL.as_millis();
            self.blink_shown = phase.is_multiple_of(2);
            repaint = true;
        }
        repaint
    }

    /// Writes the state to disk, so the next launch picks up where this one left off.
    pub fn save(&self) {
        if let Ok(data) = serde_json::to_vec(&self.calc) {
            if let Some(dir) = self.path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&self.path, data);
        }
    }
}

/// Where the state is kept: `$XDG_DATA_HOME/sn12c/state.json`, else `~/.local/share/...`.
fn state_path() -> PathBuf {
    let base = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".local/share")
        });
    base.join("sn12c").join("state.json")
}