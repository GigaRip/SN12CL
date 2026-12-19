# AGENTS.md — SN12C Linux (Rust port of the HP-12C emulator)

Instructions for AI agents working in this repository. Read this before changing code.

## What this project is

A Linux rewrite of [SN12C](https://github.com/GigaRip/SN12C), a macOS SwiftUI recreation
of the HP-12C financial calculator. The original is by GigaRip LLC, licensed
MIT OR Apache-2.0 — this port keeps the same dual license and copyright notices.

The goal is a faithful port: same calculator behavior, same displays, same
financial-engine arithmetic. It is **not** a redesign. When porting, preserve the
original's semantics exactly, including quirks that mimic the HP firmware.

## Repository layout

```
~/Documents/SN12CL/
├── AGENTS.md            ← this file
├── Cargo.toml           ← Rust crate (workspace root = crate root)
├── src/
│   ├── lib.rs           ← engine re-exports; module map below
│   ├── decimal.rs       ← port of SN12C/DecimalFloat.swift
│   ├── firmware.rs      ← port of SN12C/Firmware.swift (+ Extended.swift)
│   ├── calculator.rs    ← port of SN12C/Calculator.swift (state, keys, LCD)
│   ├── functions.rs     ← port of SN12C/Calculator+Functions.swift
│   ├── finance.rs       ← port of SN12C/Calculator+Finance.swift
│   ├── program.rs       ← port of SN12C/Calculator+Program.swift
│   ├── op.rs            ← port of SN12C/Operation.swift (Fn, Arithmetic, Op)
│   ├── main.rs          ← egui GUI binary
│   └── ui/              ← GUI modules (face, LCD, legends, back label)
├── assets/
│   ├── fonts/           ← bundled Liberation Sans/Serif and Gelasio (OFL) for the legends
│   └── icons/hicolor/   ← app icons (from upstream's AppIcon set)
├── packaging/
│   ├── linux/           ← .desktop, AppStream metainfo, tarball install.sh
│   ├── flatpak/         ← Flatpak manifest
│   ├── build-linux.sh   ← tarball/.deb/.rpm/AppImage (run on Ubuntu 22.04)
│   ├── build-in-docker.sh ← runs build-linux.sh in an ubuntu:22.04 container
│   └── build-flatpak.sh ← .flatpak bundle
├── .github/workflows/linux-packages.yml ← builds all of the above; releases on v* tags
├── tests/
│   ├── fixtures/        ← recorded HP firmware displays (the oracle, DO NOT EDIT)
│   ├── machine.rs       ← shared test harness (port of CalculatorTests Machine)
│   ├── calculator.rs    ← port of SN12CTests/CalculatorTests.swift
│   └── firmware.rs      ← port of SN12CTests/FirmwareTests.swift (replays fixtures)
└── SN12C/               ← gitignored clone of the original Swift app (REFERENCE ONLY)
```

`SN12C/` is the upstream Swift source, kept locally for reference and listed in
`.gitignore`. Never edit it; never commit it. It is the source of truth for porting:
every Rust module above names the Swift file it comes from.

If `SN12C/` is missing (fresh clone), re-add it with:

```bash
git clone https://github.com/GigaRip/SN12C SN12C
```

## Source of truth and fidelity rules

1. **The Swift code defines behavior.** When a Rust implementation is in doubt, read
   the corresponding Swift file line by line. Do not "improve" arithmetic, rounding,
   or error behavior — the HP-12C firmware's exact quirks are the spec.
2. **The fixtures are the oracle.** `tests/fixtures/*.txt` were recorded by running HP's
   original microcode on a processor simulator. They contain key sequences and the exact
   displays (and annunciators) the real calculator showed after every key. The Rust port
   must reproduce them, including the two documented known differences (below).
3. **Keep the header comments.** Swift files carry explanatory comments that describe
   firmware behavior; carry the equivalent knowledge into Rust doc comments.
4. **Licensing:** keep `// SPDX-License-Identifier: MIT OR Apache-2.0` headers with
   `Copyright © 2026 GigaRip LLC.` on ported files, matching the original.

## Engine architecture (mirror of the Swift design)

- `DecimalFloat` — the stored number type: sign + 10-digit mantissa (`u64`) +
  2-digit exponent. Exact decimal, round half-up to 10 digits. Swift used `UInt128`
  intermediates; Rust has `u128` natively.
- `Firmware::Number` (Swift `Extended`) — 13-digit working precision, digits dropped
  not rounded; rounded to 10 only when stored. All financial kernels are integer
  microcode step-by-step.
- `Calculator` — the full machine state: stack (x/y/z/t/lastX), registers R0–R9 and
  R.0–R.9 (indices 0–19), financial registers (n/i/PV/PMT/FV), flow counts N0–N20,
  display mode (FIX/SCI/ENG), program memory (8 lines initially, +7 per register
  consumed, max 99), entry state, flags (BEGIN, D.MY, compound C, user, f, g, ...).
- Key handling: `key_down` / `key_up` / `press`. Some displays exist only while a key
  is held (transient); SST/BST/R/S act on key *release*.
- `Op` — program instructions with keycodes; `Op::classify` parses keyed-in sequences.
- Display (`LCD`) — 11 cells (sign position + 10 digits), each with char/dot/comma,
  plus annunciators; `LCD::text` is the trimmed plain-text form used by tests.

State is persisted between launches (continuous memory) via serde (JSON), replacing
Swift's `Codable` + UserDefaults. In the GUI, store under
`~/.local/share/sn12c/state.json` (XDG data dir).

## GUI (egui)

- `egui`/`eframe` on Winit: works on X11 and Wayland. Fixed-layout calculator face:
  39 keys in the HP-12C arrangement, 11-cell LCD with annunciators, click-to-flip
  back label (quick-reference), keyboard mapping from the Swift `KeyableWindow`/
  `SN12CApp` (Mac keys → HP keys; e.g. `.` and `-` mappings, Enter, etc.).
- Keep GUI code thin: it renders `Calculator` state and forwards key events. All logic
  lives in the engine. Do not put calculator behavior in `src/ui/`.
- Key sounds (Swift `KeySound`) are optional; skip unless asked.

## Build and test

```bash
cargo build            # debug
cargo test             # engine tests + fixture replays (the fidelity gate)
cargo run              # the GUI (needs a display; system libs for egui/winit)
```

Linux GUI system deps (if missing): `libwayland-dev`, `libx11-dev`, `libxcursor-dev`,
`libxi-dev`, `libxkbcommon-dev`, `libgl1-mesa-dri` / mesa, `libfontconfig1`,
`libfreetype6` (package names vary by distro; this machine is Arch:
`mesa`, `libx11`, `libxcursor`, `libxi`, `libxkbcommon`, `fontconfig`, `freetype2`,
`wayland`).

Tests must pass before considering any porting task done. `cargo test` compares
fixture displays position-for-position after every key, like the Swift test suite.

## Packaging

`README.md` holds the full instructions for users and for whoever builds the
downloads. The key points for agents:

- App ID `io.github.guirossibrum.SN12C`. It appears in the file names under
  `packaging/` and `assets/icons/`, in `Cargo.toml` package metadata, in the scripts,
  in the workflow, and in `with_app_id` in `src/main.rs`. Change it everywhere or
  nowhere.
- Release binaries must be built on Ubuntu 22.04 (CI runner or
  `packaging/build-in-docker.sh`), never directly on this Arch machine: its glibc
  is too new for other distros.
- `desktop-file-validate packaging/linux/*.desktop` and
  `appstreamcli validate --no-net packaging/linux/*.metainfo.xml` must pass.
- `dist/` and the `.flatpak-*` build trees are gitignored.

## Fixture format (tests/fixtures/*.txt)

Two lines per recorded sequence:

1. Keys, space-separated key names (`d8`, `dot`, `enter`, `add`, `shiftF`, `shiftG`,
   `chs`, `eex`, `rollDown`, `swap`, `inv`, `yx`, `percentT`, ...).
2. Tab-separated entries, one per key: `display|annunciators`, optionally
   `|held display|held annunciators|kind` when the display differs while the key is
   down. Display is 11 positions; `.` and `,` follow the position they belong to.
   Annunciator letters: `f`, `g`, `B` (BEGIN), `D` (D.MY), `C`, `P` (PRGM).

Lines starting with `#` are comments; a line starting with `!` marks the *next*
sequence as a known difference (see below). The test asserts exact equality and flags
both mismatches and "no longer differs" regressions.

## Known differences from the HP firmware (documented upstream, keep as-is)

| Area | Behavior |
| --- | --- |
| Bonds | After `YTM` on a bond yielding over 100%, the price left in PV differs in its ninth digit. |
| Cash flows | When an `IRR` search runs away and ends in `Error 3`, the number left in X and i differs from firmware. |

## Porting workflow for new modules

1. Read the Swift file completely (they are heavily commented — the comments are spec).
2. Port types first, then logic; keep Swift function names as Rust `snake_case` names
   where reasonable so the two can be diffed side by side.
3. After each module: `cargo build`, then run the relevant fixture subset
   (`cargo test firmware::<name>`), then the whole suite.
4. Swift `Codable` → `#[derive(Serialize, Deserialize)]`; Swift value semantics are
   natural in Rust; Swift `throws` → `Result`; Swift optional chaining → `Option`.
5. Beware Swift integer traps that Rust would mask: Swift's default is checked-ish
   (crashes), Rust wraps in release. The firmware code relies on *dropped* digits
   (explicit modulo), which ports directly — but audit any place Swift traps on
   overflow and decide deliberately.

## Status tracker

Update this table as work lands. (Legend: ✅ done, 🚧 in progress, ⬜ not started)

| Component | Swift source | Rust target | Status |
| --- | --- | --- | --- |
| DecimalFloat | DecimalFloat.swift | src/decimal.rs | ✅ |
| Extended/Firmware numbers + kernels | Firmware.swift, Extended.swift, DoubleDouble.swift | src/firmware.rs, src/dd.rs | ✅ |
| Calculator state, keys, LCD | Calculator.swift | src/calculator.rs | ✅ |
| Math functions (yx, sqrt, ln, ...) | Calculator+Functions.swift | src/functions.rs | ✅ |
| Finance (TVM, AMORT, NPV, IRR, bonds, SL/SOYD/DB) | Calculator+Finance.swift | src/finance.rs | ✅ |
| Program execution | Calculator+Program.swift | src/program.rs | ✅ |
| Ops/keycodes | Operation.swift | src/op.rs | ✅ |
| Continuous memory (persistence) | CalculatorModel.swift | lib (serde) + GUI | ✅ |
| Test harness + CalculatorTests | SN12CTests/CalculatorTests.swift | tests/machine.rs, tests/calculator.rs | ✅ |
| Fixture replay tests | SN12CTests/FirmwareTests.swift | tests/firmware.rs | ✅ |
| GUI: face, LCD, keys, keyboard | KeyView/LCDView/CalculatorView/KeyLayout/KeyableWindow/SN12CApp | src/main.rs, src/ui/ | ✅ |
| GUI: back label flip | BackView.swift | src/ui/back.rs | ✅ |
| Packaging (README, .desktop, Flatpak, deb/rpm/AppImage, CI) | README.md | README.md, packaging/, .github/ | ✅ |

Not in scope (macOS-specific, do not port): Sparkle auto-update
(`CheckForUpdatesView.swift`), window shadow, app icons/packaging tooling.

## Upstream notes

- Upstream README says `Firmware.swift` still holds SN-15C trigonometry the 12C never
  uses — port it for completeness but it is dead code on the 12C.
- Two known-difference fixture entries exist in `bonds.txt` and `cash-flows.txt`
  (marked with `!` lines); the replay test expects them to still differ.
- Original test approach: HP firmware on a processor simulator, recordings replayed
  into SN-12C, displays compared after every key. Our fixture replay does the same
  against the recordings.
