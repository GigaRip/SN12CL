// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! The handbook's worked examples, driven by key names. (Port of
//! SN12CTests/CalculatorTests.swift.) Every display expected below is what HP's own
//! firmware showed for the same keys.

#[path = "machine.rs"]
mod machine;

use machine::Machine;

#[test]
fn stack_arithmetic() {
    let mut m = Machine::default();
    assert_eq!(m.press("1 ENTER 2 +"), "3.00");
    assert_eq!(m.press("9 ENTER 17 + 4 - 4 /"), "5.50");
    assert_eq!(m.press("2 g yx"), "1.41");
    assert_eq!(m.press("g ENTER"), "2.00");
    assert_eq!(m.press("3 ENTER 4 x<>y"), "3.00");
    assert_eq!(m.press("Rdn"), "4.00");
}

#[test]
fn percentages() {
    let mut m = Machine::default();
    assert_eq!(m.press("200 ENTER 25 %"), "50.00");
    assert_eq!(m.press("+"), "250.00");
    assert_eq!(m.press("15.76 ENTER 14.12 D%"), "-10.41");
    assert_eq!(m.press("250 ENTER 50 %T"), "20.00");
}

#[test]
fn number_functions() {
    let mut m = Machine::default();
    assert_eq!(m.press("5 g 3"), "120.00");
    assert_eq!(m.press("2 ENTER 10 yx"), "1,024.00");
    assert_eq!(m.press("4 1/x"), "0.25");
    assert_eq!(m.press("1 g 1/x"), "2.72");
    assert_eq!(m.press("g %T"), "1.00");
    assert_eq!(m.press("3.75 g D%"), "0.75");
    assert_eq!(m.press("3.75 g %"), "3.00");
    assert_eq!(m.press("2 ENTER 3 / f PMT"), "0.67");
}

#[test]
fn display_formats() {
    let mut m = Machine::default();
    assert_eq!(m.press("3.14159265 f 4"), "3.1416");
    assert_eq!(m.press("f 9"), "3.141592650");
    assert_eq!(m.press("f ."), "3.141592 00");
    assert_eq!(m.press("f 2"), "3.14");
    assert_eq!(m.press("1 EEX 12 ENTER"), "1.000000 12");
    assert_eq!(m.press("12345.678 CHS"), "-12,345.678");
}

#[test]
fn registers() {
    let mut m = Machine::default();
    assert_eq!(m.press("5 STO 1 3 STO + 1 RCL 1"), "8.00");
    assert_eq!(m.press("7 STO . 5 CLx RCL . 5"), "7.00");
    assert_eq!(m.press("2 STO * 1 RCL 1"), "16.00");
    assert_eq!(m.press("4 STO / 1 RCL 1"), "4.00");
    assert_eq!(m.press("1 STO - 1 RCL 1"), "3.00");
}

#[test]
fn a_mortgage_payment() {
    let mut m = Machine::default();
    assert_eq!(m.press("f CLx 360 n .5 i 100000 PV PMT"), "-599.55");
    assert_eq!(m.press("g 7 PMT"), "-596.57");
    assert_eq!(m.press("g 8 PMT"), "-599.55");
}

#[test]
fn solving_for_the_other_four() {
    let mut m = Machine::default();
    assert_eq!(m.press("f CLx 1 i 1000 CHS PV 2000 FV n"), "70.00");
    assert_eq!(m.press("f CLx 12 n 1000 CHS PV 1200 FV i"), "1.53");
    assert_eq!(m.press("f CLx 10 n 5 i 100 CHS PMT PV"), "772.17");
    assert_eq!(m.press("f CLx 10 n 5 i 100 CHS PMT FV"), "1,257.79");
    assert_eq!(m.press("30 g n"), "360.00");
    assert_eq!(m.press("6 g i"), "0.50");
}

#[test]
fn amortization() {
    let mut m = Machine::default();
    assert_eq!(m.press("f CLx 360 n .5 i 100000 PV PMT 12 f n"), "-5,966.60");
    assert_eq!(m.press("x<>y"), "-1,228.00");
    assert_eq!(m.press("RCL PV"), "98,772.00");
    assert_eq!(m.press("RCL n"), "372.00");
}

#[test]
fn simple_interest() {
    let mut m = Machine::default();
    assert_eq!(m.press("f CLx 60 n 7 i 450 CHS PV f i"), "5.25");
    assert_eq!(m.press("Rdn"), "450.00");
    assert_eq!(m.press("Rdn"), "5.18");
}

#[test]
fn net_present_value_and_rate_of_return() {
    let mut m = Machine::default();
    assert_eq!(
        m.press("f CLx 1000 CHS g PV 300 g PMT 400 g PMT 500 g PMT 10 i f PV"),
        "-21.04"
    );
    assert_eq!(m.press("f FV"), "8.90");
    assert_eq!(m.press("RCL n"), "3.00");
}

#[test]
fn grouped_cash_flows() {
    let mut m = Machine::default();
    assert_eq!(
        m.press("f CLx 5000 CHS g PV 1500 g PMT 3 g FV 2000 g PMT 8 i f PV"),
        "335.71"
    );
    assert_eq!(m.press("f FV"), "10.85");
}

#[test]
fn straight_line_sum_of_years_and_declining_balance() {
    let mut m = Machine::default();
    assert_eq!(m.press("f CLx 10000 PV 500 FV 5 n 1 f %T"), "1,900.00");
    assert_eq!(m.press("x<>y"), "7,600.00");
    assert_eq!(m.press("2 f D%"), "2,533.33");
    assert_eq!(m.press("x<>y"), "3,800.00");
    assert_eq!(m.press("200 i 1 f %"), "4,000.00");
    assert_eq!(m.press("x<>y"), "5,500.00");
}

#[test]
fn bond_price_and_yield() {
    let mut m = Machine::default();
    assert_eq!(
        m.press("f CLx 4.75 i 6.75 PMT 4.282004 ENTER 6.042018 f yx"),
        "120.38"
    );
    assert_eq!(m.press("+"), "123.07");
    assert_eq!(
        m.press("f CLx 122.125 PV 6.75 PMT 4.282004 ENTER 6.042018 f 1/x"),
        "4.60"
    );
}

#[test]
fn a_date_some_days_on() {
    let mut m = Machine::default();
    assert_eq!(m.press("4.192004 ENTER 30 g CHS"), "5,19,2004 3");
    assert_eq!(m.press("g 4 19.042004 ENTER 30 g CHS"), "19,05,2004 3");
    assert_eq!(m.press("g 5"), "19.05");
}

#[test]
fn days_between_dates() {
    let mut m = Machine::default();
    assert_eq!(m.press("1.012000 ENTER 12.252000 g EEX"), "359.00");
    assert_eq!(m.press("x<>y"), "354.00");
}

#[test]
fn a_date_that_does_not_exist() {
    let mut m = Machine::default();
    assert_eq!(m.press("2.302001 ENTER 1 g CHS"), "Error 8");
}

#[test]
fn mean_and_deviation() {
    let mut m = Machine::default();
    assert_eq!(m.press("f SST 1 ENTER 2 S+ 3 ENTER 4 S+ 5 ENTER 7 S+"), "3.00");
    assert_eq!(m.press("g 0"), "4.33");
    assert_eq!(m.press("x<>y"), "3.00");
    assert_eq!(m.press("g ."), "2.52");
    assert_eq!(m.press("x<>y"), "2.00");
}

#[test]
fn estimates_and_correlation() {
    let mut m = Machine::default();
    assert_eq!(m.press("f SST 1 ENTER 2 S+ 3 ENTER 4 S+ 5 ENTER 7 S+ 4 g 2"), "2.74");
    assert_eq!(m.press("x<>y"), "0.99");
    assert_eq!(m.press("4 g 1"), "5.60");
    assert_eq!(m.press("9 ENTER 9 g S+ RCL 1"), "2.00");
}

#[test]
fn weighted_mean() {
    let mut m = Machine::default();
    assert_eq!(m.press("f SST 3 ENTER 1 S+ 4 ENTER 2 S+ 5 ENTER 7 S+ g 6"), "4.60");
}

#[test]
fn too_few_points() {
    let mut m = Machine::default();
    assert_eq!(m.press("f SST g 0"), "Error 2");
}

#[test]
fn a_program_that_doubles() {
    let mut m = Machine::default();
    assert_eq!(m.press("f R/S f Rdn 2"), "01-      2");
    assert_eq!(m.press("*"), "02-     20");
    assert_eq!(m.press("g Rdn 00"), "03-43,33 00");
    assert_eq!(m.press("f R/S 5 R/S"), "10.00");
    assert_eq!(m.press("21 R/S"), "42.00");
}

#[test]
fn memory_grows_by_seven_lines() {
    let mut m = Machine::default();
    assert_eq!(m.press("f R/S f Rdn 1 2 3 4 5 6 7 8"), "08-      8");
    assert_eq!(m.press("9"), "09-      9");
}

#[test]
fn a_conditional_skips_a_line() {
    let mut m = Machine::default();
    assert_eq!(m.press("f R/S f Rdn g CLx 1 2 g Rdn 00 f R/S 0 R/S"), "12.00");
    assert_eq!(m.press("5 R/S"), "2.00");
}

#[test]
fn stepping_through_a_program() {
    let mut m = Machine::default();
    assert_eq!(m.press("f R/S f Rdn 2 * g Rdn 00 f R/S 4 SST"), "42.");
    assert_eq!(m.press("SST"), "0.00");
    assert_eq!(m.press("SST"), "0.00");
}