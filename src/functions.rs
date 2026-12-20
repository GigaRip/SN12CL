// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! What each instruction does. (Port of Calculator+Functions.swift.)

use crate::calculator::{CalcError, Calculator};
use crate::decimal::DecimalFloat;
use crate::firmware::{self, Extended, RealResult};
use crate::op::{Arithmetic, Fn, Op};

/// The sums in R1 to R6 and the combinations of them the formulas use, worked out
/// to thirteen digits from the ten-digit sums.
struct Sums {
    n: Extended,
    sum_x: Extended,
    sum_y: Extended,
    m: Extended,
    nn: Extended,
    p: Extended,
}

impl Calculator {
    /// Executes an instruction, from the keyboard or from a program line.
    pub fn perform(&mut self, op: Op, in_program: bool) -> Result<(), CalcError> {
        let solving = self.financial_pending;
        self.financial_pending = false;
        match op {
            Op::Digit(digit) => self.enter_digit(digit as i32),
            Op::Dot => self.enter_point(),
            Op::Eex => self.enter_exponent(),
            Op::Chs => {
                if self.entering {
                    if self.entry.exponent.is_some() {
                        self.entry.exponent_negative = !self.entry.exponent_negative;
                    } else {
                        self.entry.negative = !self.entry.negative;
                    }
                    self.update_entry();
                } else {
                    self.x = self.x.negated();
                    self.lift_enabled = true;
                }
            }
            Op::Enter => {
                self.end_entry();
                self.lift();
                self.lift_enabled = false;
            }
            Op::Clx => self.clear_x(),
            Op::Sto(register, arithmetic) => {
                self.end_entry();
                if let Some(arithmetic) = arithmetic {
                    // Only R0 to R4 take storage arithmetic.
                    if register > 4 {
                        return Err(CalcError::Code(4));
                    }
                    let current = self.registers[register];
                    let (value, overflow) = match arithmetic {
                        Arithmetic::Add => DecimalFloat::add(current, self.x),
                        Arithmetic::Subtract => DecimalFloat::subtract(current, self.x),
                        Arithmetic::Multiply => DecimalFloat::multiply(current, self.x),
                        Arithmetic::Divide => match DecimalFloat::divide(current, self.x) {
                            Some(quotient) => quotient,
                            None => return Err(CalcError::Code(0)),
                        },
                    };
                    if overflow {
                        return Err(CalcError::Code(1));
                    }
                    self.registers[register] = value;
                } else {
                    if register >= self.register_count() {
                        return Err(CalcError::Code(6));
                    }
                    self.registers[register] = self.x;
                }
                self.lift_enabled = true;
            }
            Op::Rcl(register) => {
                self.end_entry();
                if register >= self.register_count() {
                    return Err(CalcError::Code(6));
                }
                self.push(self.registers[register]);
            }
            Op::StoFinancial(index) => {
                self.end_entry();
                // The same as pressing the key itself to store.
                self.financial[index] = self.x;
                self.lift_enabled = false;
                self.financial_pending = true;
            }
            Op::RclFinancial(index) => {
                self.end_entry();
                self.push(self.financial[index]);
            }
            Op::RclYears => {
                self.end_entry();
                self.push(
                    DecimalFloat::divide(self.financial[0], DecimalFloat::from(12))
                        .map(|(value, _)| value)
                        .unwrap_or(DecimalFloat::ZERO),
                );
            }
            Op::RclYearlyRate => {
                self.end_entry();
                self.push(DecimalFloat::multiply(self.financial[1], DecimalFloat::from(12)).0);
            }
            Op::RclFlow => {
                self.end_entry();
                let index = self.flow_index()?;
                self.push(self.flow(index)?);
                self.financial[0] = DecimalFloat::from(index as i64 - 1);
            }
            Op::RclFlowCount => {
                self.end_entry();
                let index = self.flow_index()?;
                self.push(self.flow_counts[index]);
            }
            Op::Fix(digits) => {
                self.end_entry();
                self.places = digits;
                self.scientific = false;
            }
            Op::Sci => {
                self.end_entry();
                self.scientific = true;
            }
            Op::Fn(f) => self.function(f, solving, in_program)?,
            _ => {}
        }
        Ok(())
    }

    /// X rounded to what the display shows, as RND and AMORT round.
    pub fn rounded_for_display(&self, value: DecimalFloat) -> DecimalFloat {
        // With an exponent showing, nothing is rounded.
        if self.scientific {
            value
        } else {
            value.rounded_decimal_places(self.places)
        }
    }

    fn result(&self, real: RealResult) -> Result<DecimalFloat, CalcError> {
        if let Some(code) = real.error {
            return Err(CalcError::Code(code));
        }
        Ok(real.value)
    }

    /// Two results placed in X and Y, lifting the stack for each as stack lift allows.
    fn push_pair(&mut self, first: DecimalFloat, second: DecimalFloat) {
        self.push(second);
        self.lift_enabled = true;
        self.push(first);
    }

    fn function(&mut self, f: Fn, solving: bool, in_program: bool) -> Result<(), CalcError> {
        if let Some(index) = f.financial() {
            return self.financial_key(index, solving);
        }
        self.end_entry();
        let mut lifts: Option<bool> = Some(true);
        match f {
            Fn::Add => self.binary(DecimalFloat::add(self.y, self.x).0),
            Fn::Subtract => self.binary(DecimalFloat::subtract(self.y, self.x).0),
            Fn::Multiply => self.binary(DecimalFloat::multiply(self.y, self.x).0),
            Fn::Divide => {
                let quotient = match DecimalFloat::divide(self.y, self.x) {
                    Some(quotient) => quotient,
                    None => return Err(CalcError::Code(0)),
                };
                self.binary(quotient.0);
            }
            Fn::Power => self.binary(self.result(firmware::real_power(self.y, self.x))?),
            Fn::Reciprocal => self.unary(self.result(firmware::real_reciprocal(self.x))?),
            Fn::Sqrt => self.unary(self.result(firmware::real_sqrt(self.x))?),
            Fn::Exp => self.unary(self.result(firmware::real_exp(self.x))?),
            Fn::Ln => self.unary(self.result(firmware::real_ln(self.x))?),
            Fn::Percent => self.unary(self.result(firmware::real_percent(self.y, self.x))?),
            Fn::PercentChange => self.unary(self.result(firmware::real_percent_change(self.y, self.x))?),
            Fn::PercentTotal => {
                // Divided first, so that a total too large to show overflows as the original's does.
                let quotient = match DecimalFloat::divide(self.x, self.y) {
                    Some(quotient) => quotient,
                    None => return Err(CalcError::Code(0)),
                };
                self.unary(DecimalFloat::multiply(quotient.0, DecimalFloat::from(100)).0);
            }
            Fn::Frac => self.unary(self.x.fractional_part()),
            Fn::Int => self.unary(self.x.integer_part()),
            Fn::Round => self.unary(self.rounded_for_display(self.x)),
            Fn::Factorial => {
                if !self.x.is_integer() || self.x.negative {
                    return Err(CalcError::Code(0));
                }
                // Past 69! the answer is the largest number there is.
                if let Some(value) = self.x.integer_magnitude() {
                    if value <= 69 {
                        self.unary(self.result(firmware::real_factorial(self.x))?);
                    } else {
                        self.unary(DecimalFloat::LARGEST);
                    }
                } else {
                    self.unary(DecimalFloat::LARGEST);
                }
            }
            Fn::RollDown => {
                let (x, y, z, t) = (self.y, self.z, self.t, self.x);
                (self.x, self.y, self.z, self.t) = (x, y, z, t);
            }
            Fn::Swap => {
                let (x, y) = (self.y, self.x);
                (self.x, self.y) = (x, y);
            }
            Fn::LastX => self.push(self.last_x),
            Fn::XLessEqualY => {
                if in_program && DecimalFloat::compare(self.x, self.y) == std::cmp::Ordering::Greater {
                    self.skip_line();
                }
                lifts = None;
            }
            Fn::XEqualZero => {
                if in_program && !self.x.is_zero() {
                    self.skip_line();
                }
                lifts = None;
            }
            Fn::Begin => {
                // BEG and END leave a financial key ready to calculate again.
                self.begin = true;
                self.financial_pending = solving;
                lifts = None;
            }
            Fn::End => {
                self.begin = false;
                self.financial_pending = solving;
                lifts = None;
            }
            Fn::DayMonthYear => {
                self.day_month_year = true;
                lifts = None;
            }
            Fn::MonthDayYear => {
                self.day_month_year = false;
                lifts = None;
            }
            Fn::Pse => {
                self.pausing = in_program;
                lifts = None;
            }
            Fn::RunStop => {
                lifts = None;
            }

            // Statistics.
            Fn::SigmaPlus | Fn::SigmaMinus => {
                self.accumulate(f == Fn::SigmaMinus)?;
                lifts = Some(false);
            }
            Fn::Mean => {
                let n = Extended::from_decimal(self.registers[1]);
                if n.is_zero() {
                    return Err(CalcError::Code(2));
                }
                let first = (Extended::from_decimal(self.registers[2]) / n).result().0;
                let second = (Extended::from_decimal(self.registers[4]) / n).result().0;
                self.push_pair(first, second);
            }
            Fn::StandardDeviation => {
                // n times the sum of squares, less the square of the sum, is divided by n and
                // then by n less one. That is rounded to ten digits before its root is taken.
                let sums = self.sums();
                let less = sums.n - Extended::from_decimal(DecimalFloat::ONE);
                if sums.n.is_zero() || less.is_zero() {
                    return Err(CalcError::Code(2));
                }
                let variance_x = (sums.m / sums.n / less).rounded_to_ten();
                let variance_y = (sums.nn / sums.n / less).rounded_to_ten();
                if variance_x.negative || variance_y.negative {
                    return Err(CalcError::Code(2));
                }
                let first = variance_x.square_root().result().0;
                let second = variance_y.square_root().result().0;
                self.push_pair(first, second);
            }
            Fn::YEstimate | Fn::XEstimate => {
                let value = Extended::from_decimal(self.x);
                let sums = self.sums();
                // The product is rounded to ten digits before its root is taken.
                let product = (sums.m * sums.nn).rounded_to_ten();
                if product.is_zero() || product.negative {
                    return Err(CalcError::Code(2));
                }
                let correlation = sums.p / product.square_root();
                let estimate: Extended;
                if f == Fn::YEstimate {
                    if sums.m.is_zero() || sums.n.is_zero() {
                        return Err(CalcError::Code(2));
                    }
                    estimate = (sums.m * sums.sum_y + sums.p * (sums.n * value - sums.sum_x)) / sums.m / sums.n;
                } else {
                    // The same line, read the other way.
                    if sums.p.is_zero() || sums.n.is_zero() {
                        return Err(CalcError::Code(2));
                    }
                    estimate = (sums.p * sums.sum_x + sums.m * (sums.n * value - sums.sum_y)) / sums.p / sums.n;
                }
                // The estimate replaces X, and the correlation coefficient goes in above it.
                self.last_x = self.x;
                self.t = self.z;
                self.z = self.y;
                self.y = correlation.result().0;
                self.x = estimate.result().0;
            }
            Fn::WeightedMean => {
                let weights = Extended::from_decimal(self.registers[2]);
                if weights.is_zero() {
                    return Err(CalcError::Code(2));
                }
                let value = (Extended::from_decimal(self.registers[6]) / weights).result().0;
                self.push(value);
            }
            Fn::ClearSigma => {
                for index in 1..=6 {
                    self.registers[index] = DecimalFloat::ZERO;
                }
                self.x = DecimalFloat::ZERO;
                self.y = DecimalFloat::ZERO;
                self.z = DecimalFloat::ZERO;
                self.t = DecimalFloat::ZERO;
            }
            Fn::ClearFinancial => {
                self.financial = vec![DecimalFloat::ZERO; 5];
                lifts = None;
            }
            Fn::ClearRegisters => {
                self.registers = vec![DecimalFloat::ZERO; 20];
                self.financial = vec![DecimalFloat::ZERO; 5];
                self.flow_counts = vec![DecimalFloat::ONE; 21];
                self.x = DecimalFloat::ZERO;
                self.y = DecimalFloat::ZERO;
                self.z = DecimalFloat::ZERO;
                self.t = DecimalFloat::ZERO;
                self.last_x = DecimalFloat::ZERO;
            }

            // Finance and the calendar.
            Fn::TwelveTimes => {
                self.unary(DecimalFloat::multiply(self.x, DecimalFloat::from(12)).0);
                self.financial[0] = self.x;
                self.financial_pending = true;
                lifts = Some(false);
            }
            Fn::TwelveDivide => {
                self.unary(
                    DecimalFloat::divide(self.x, DecimalFloat::from(12))
                        .map(|(value, _)| value)
                        .unwrap_or(DecimalFloat::ZERO),
                );
                self.financial[1] = self.x;
                self.financial_pending = true;
                lifts = Some(false);
            }
            Fn::FirstFlow => {
                self.registers[0] = self.x;
                self.flow_counts[0] = DecimalFloat::ONE;
                self.financial[0] = DecimalFloat::ZERO;
            }
            Fn::NextFlow => {
                let index = (self.flow_index_allow(-1)? + 1) as usize;
                self.set_flow(index, self.x)?;
                self.flow_counts[index] = DecimalFloat::ONE;
                self.financial[0] = DecimalFloat::from(index as i64);
            }
            Fn::FlowCount => {
                let index = self.flow_index()?;
                match self.x.integer_magnitude() {
                    Some(count) if self.x.is_integer() && !self.x.negative && count <= 99 => {
                        self.flow_counts[index] = self.x;
                    }
                    _ => return Err(CalcError::Code(6)),
                }
            }
            Fn::Amortize => self.amortize()?,
            Fn::Interest => self.simple_interest()?,
            Fn::NetPresentValue => {
                let value = self.net_present_value()?;
                self.financial[2] = value;
                self.push(value);
            }
            Fn::RateOfReturn => match self.rate_of_return() {
                Ok(value) => {
                    self.financial[1] = value;
                    self.push(value);
                }
                Err(CalcError::NothingToSearch) => {
                    self.financial[1] = DecimalFloat::ZERO;
                    self.x = DecimalFloat::ZERO;
                    self.push(DecimalFloat::ZERO);
                }
                Err(CalcError::Search(estimate)) => {
                    self.financial[1] = estimate;
                    self.push(estimate);
                    return Err(CalcError::Code(3));
                }
                Err(other) => return Err(other),
            },
            Fn::BondPrice | Fn::BondYield => self.bond(f == Fn::BondYield)?,
            Fn::StraightLine | Fn::SumOfYears | Fn::DecliningBalance => self.depreciation(f)?,
            Fn::Date => self.add_days()?,
            Fn::DaysBetween => self.days_between()?,
            _ => {}
        }
        if let Some(lifts) = lifts {
            self.lift_enabled = lifts;
        }
        Ok(())
    }

    // MARK: - Statistics

    /// The sums in R1 to R6 and the combinations of them the formulas use, worked out
    /// to thirteen digits from the ten-digit sums.
    fn sums(&self) -> Sums {
        let n = Extended::from_decimal(self.registers[1]);
        let sum_x = Extended::from_decimal(self.registers[2]);
        let sum_x2 = Extended::from_decimal(self.registers[3]);
        let sum_y = Extended::from_decimal(self.registers[4]);
        let sum_y2 = Extended::from_decimal(self.registers[5]);
        let sum_xy = Extended::from_decimal(self.registers[6]);
        Sums {
            n,
            sum_x,
            sum_y,
            m: n * sum_x2 - sum_x * sum_x,
            nn: n * sum_y2 - sum_y * sum_y,
            p: n * sum_xy - sum_x * sum_y,
        }
    }

    /// Σ+ and Σ−: adds the point in X and Y to the sums, or takes it out, and shows n.
    fn accumulate(&mut self, removing: bool) -> Result<(), CalcError> {
        if self.register_count() < 7 {
            return Err(CalcError::Code(6));
        }
        let ea = Extended::from_decimal(self.x);
        let eb = Extended::from_decimal(self.y);
        let terms = [
            Extended::from_decimal(DecimalFloat::ONE),
            ea,
            ea * ea,
            eb,
            eb * eb,
            ea * eb,
        ];
        let mut updated = self.registers.clone();
        for (offset, term) in terms.iter().enumerate() {
            let current = Extended::from_decimal(self.registers[1 + offset]);
            // A sum too large to hold is kept as the largest number, with no error.
            let summed = if removing { current - *term } else { current + *term };
            updated[1 + offset] = summed.result().0;
        }
        self.registers = updated;
        self.last_x = self.x;
        self.x = self.registers[1];
        Ok(())
    }
}