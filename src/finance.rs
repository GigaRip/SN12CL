// -----------------------------------------------------------------------------
// Copyright © 2026 GigaRip LLC.
//
// Licensed under the MIT License or the Apache License, Version 2.0, at your
// option. See LICENSE-MIT and LICENSE-APACHE in the repository root.
//
// SPDX-License-Identifier: MIT OR Apache-2.0
// -----------------------------------------------------------------------------

//! The financial functions and the calendar. (Port of Calculator+Finance.swift.)

use crate::calculator::{CalcError, Calculator, ShownDate};
use crate::dd::Dd;
use crate::decimal::DecimalFloat;
use crate::firmware::{self, Number};
use crate::op::Fn;

/// Turns a firmware failure into a calculator error of the same number.
fn fw<T>(result: Result<T, firmware::Failure>) -> Result<T, CalcError> {
    result.map_err(|failure| CalcError::Code(failure.code))
}

/// A day of the Gregorian calendar and its count from a fixed day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CalendarDay {
    year: i32,
    month: i32,
    day: i32,
}

impl CalendarDay {
    /// Days from 1 January 1970, which was a Thursday.
    fn number(self) -> i32 {
        let y = if self.month <= 2 { self.year - 1 } else { self.year };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let year_of_era = y - era * 400;
        let day_of_year = (153 * (self.month + if self.month > 2 { -3 } else { 9 }) + 2) / 5 + self.day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// 1 for Monday to 7 for Sunday.
    fn weekday(self) -> i32 {
        ((self.number() % 7) + 7 + 3) % 7 + 1
    }

    fn from_number(number: i32) -> CalendarDay {
        let z = number + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let day_of_era = z - era * 146_097;
        let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted + 2) / 5 + 1;
        let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
        let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
        CalendarDay { year, month, day }
    }

    fn days_in(month: i32, year: i32) -> i32 {
        match month {
            2 => {
                if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                    29
                } else {
                    28
                }
            }
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// The same day of the month so many months away, or the month's last day if it has no such day.
    fn adding_months(self, months: i32) -> CalendarDay {
        let total = self.year * 12 + (self.month - 1) + months;
        let new_year = total / 12;
        let new_month = total % 12 + 1;
        CalendarDay {
            year: new_year,
            month: new_month,
            day: self.day.min(Self::days_in(new_month, new_year)),
        }
    }
}

/// The first and last days the calendar functions take: 15 October 1582 and 25 November 4046.
fn first_day() -> i32 {
    CalendarDay {
        year: 1582,
        month: 10,
        day: 15,
    }
    .number()
}

fn last_day() -> i32 {
    CalendarDay {
        year: 4046,
        month: 11,
        day: 25,
    }
    .number()
}

impl Calculator {
    fn dd(&self, index: usize) -> Dd {
        self.financial[index].dd()
    }

    // MARK: - The financial keys

    /// n, i, PV, PMT or FV: stores X, or straight after another of them works the value out.
    pub fn financial_key(&mut self, index: usize, solving: bool) -> Result<(), CalcError> {
        self.end_entry();
        if solving {
            let value = self.time_value(index)?;
            self.financial[index] = value;
            self.push(value);
        } else {
            // A number keyed next takes the place of the one just stored.
            self.financial[index] = self.x;
            self.lift_enabled = false;
        }
        self.financial_pending = true;
        Ok(())
    }

    fn time_value(&self, unknown: usize) -> Result<DecimalFloat, CalcError> {
        let rate = self.dd(1) / Dd::new(100.0);
        let pv = self.dd(2);
        let pmt = self.dd(3);
        let fv = self.dd(4);
        let growth = Dd::ONE + rate;
        if unknown != 1 && (growth.is_negative() || growth.is_zero()) {
            return Err(CalcError::Code(5));
        }
        let timing = if self.begin { growth } else { Dd::ONE };
        match unknown {
            0 => {
                let periods: Dd;
                if rate.is_zero() {
                    if pmt.is_zero() {
                        return Err(CalcError::Code(5));
                    }
                    periods = (pv + fv).negated() / pmt;
                } else {
                    let level = timing * pmt / rate;
                    let below = level + pv;
                    if below.is_zero() {
                        return Err(CalcError::Code(5));
                    }
                    let ratio = (level - fv) / below;
                    if ratio.is_negative() || ratio.is_zero() {
                        return Err(CalcError::Code(5));
                    }
                    periods = ratio.logarithm() / growth.logarithm();
                }
                if periods.is_negative() {
                    return Err(CalcError::Code(5));
                }
                // n is rounded up to a whole number of periods, unless it is barely past one.
                let floor = periods.truncated();
                let periods = if (periods - floor) < Dd::new(0.005) { floor } else { floor + Dd::ONE };
                Ok(self.rounded(periods))
            }
            1 => {
                let found = self.periodic_rate(
                    self.financial[0],
                    Number::from_decimal(&self.financial[2]),
                    Number::from_decimal(&self.financial[3]),
                    Number::from_decimal(&self.financial[4]),
                    self.begin,
                    self.compound,
                )?;
                let hundred = Number::from_decimal(&DecimalFloat::from(100));
                Ok(firmware::real_result(Number::multiply(found, hundred).rounded_to_ten()).value)
            }
            _ => self.amount(unknown),
        }
    }

    /// PV, PMT or FV from the other four values, in the original's own thirteen-digit
    /// steps, so that the last digit agrees.
    fn amount(&self, unknown: usize) -> Result<DecimalFloat, CalcError> {
        let whole = Number::from_decimal(&self.financial[0].integer_part());
        let part = Number::from_decimal(&self.financial[0].fractional_part());
        let hundred = Number::from_decimal(&DecimalFloat::from(100));
        let rate = fw(Number::divide(Number::from_decimal(&self.financial[1]), hundred))?;
        let pv = Number::from_decimal(&self.financial[2]);
        let pmt = Number::from_decimal(&self.financial[3]);
        let fv = Number::from_decimal(&self.financial[4]);
        let growth = Number::add(Number::ONE, rate);
        if growth.is_zero() || growth.negative {
            return Err(CalcError::Code(5));
        }
        let log = if rate.is_zero() {
            Number::ZERO
        } else {
            fw(firmware::natural_log_one_plus(rate))?
        };
        // An odd first period earns simple interest, or compound interest with C lit.
        let mut odd = Number::ONE;
        if !part.is_zero() {
            odd = if self.compound {
                fw(firmware::exponential_of_product(log, part))?
            } else {
                Number::add(Number::ONE, Number::multiply(part, rate))
            };
        }
        if unknown == 4 {
            let mut power = Number::ONE;
            let mut paid = Number::multiply(pmt, whole);
            if !rate.is_zero() {
                let compounded = fw(firmware::exponential_of_product_and_minus_one(log, whole))?;
                power = compounded.0;
                paid = Number::multiply(fw(Number::divide(compounded.1, rate))?, pmt);
            }
            if self.begin {
                paid = Number::multiply(paid, growth);
            }
            let grown = Number::multiply(Number::multiply(pv, odd), power);
            return Ok(firmware::real_result(Number::add(paid, grown).negated()).value);
        }
        // The annuity is kept with its sign reversed, as the original has it.
        let mut discount = Number::ONE;
        let mut annuity = whole.negated();
        if !rate.is_zero() {
            let discounted = fw(firmware::exponential_of_product_and_minus_one(log, whole.negated()))?;
            discount = discounted.0;
            annuity = fw(Number::divide(discounted.1, rate))?;
        }
        if self.begin {
            annuity = Number::multiply(annuity, growth);
        }
        let end = Number::multiply(fv, discount);
        if unknown == 2 {
            let numerator = Number::add(Number::multiply(pmt, annuity), end.negated());
            return Ok(firmware::real_result(fw(Number::divide(numerator, odd))?).value);
        }
        if annuity.is_zero() {
            return Err(CalcError::Code(5));
        }
        let numerator = Number::add(Number::multiply(pv, odd), end);
        Ok(firmware::real_result(fw(Number::divide(numerator, annuity))?).value)
    }

    /// The rate per period, as a fraction, found by the original's own search.
    #[allow(dead_code)]
    pub fn periodic_rate(
        &self,
        periods: DecimalFloat,
        present: Number,
        payment: Number,
        future: Number,
        begin: bool,
        compound: bool,
    ) -> Result<Number, CalcError> {
        Ok(self.rate_search(periods, present, payment, future, begin, compound)?.0)
    }

    /// The search behind `periodic_rate`, which also gives the rate the last pass started
    /// from. Newton's method on the logarithm of one plus the rate, worked in thirteen-digit
    /// steps: following the original's steps is what makes the last digits agree.
    fn rate_search(
        &self,
        periods: DecimalFloat,
        present: Number,
        payment: Number,
        future: Number,
        begin: bool,
        compound: bool,
    ) -> Result<(Number, Number), CalcError> {
        if periods.is_zero() || periods.negative {
            return Err(CalcError::Code(5));
        }
        let count = Number::from_decimal(&periods);
        let whole = Number::from_decimal(&periods.integer_part());
        let part = Number::from_decimal(&periods.fractional_part());
        let compound_odd = !part.is_zero() && compound;

        // The amount at the end, and what grows from the start. An odd first period at
        // simple interest splits the present value in two, one part growing a period longer.
        let mut at_end = future;
        let mut grown = present;
        let mut longer = Number::ZERO;
        let mut payment_grows = false;
        if compound_odd {
            if begin {
                payment_grows = true;
            } else {
                at_end = Number::add(future, payment);
            }
        } else {
            if !part.is_zero() {
                longer = Number::multiply(part, present);
                grown = Number::add(present, longer.negated());
            }
            if begin {
                grown = Number::add(grown, payment);
            } else {
                at_end = Number::add(future, payment);
            }
        }
        // Money has to go both ways. The original looks only at the signs.
        let at_start = if longer.is_zero() { grown } else { longer };
        if at_start.is_zero() || at_end.is_zero() {
            let other = if at_start.is_zero() { at_end } else { at_start };
            if other.is_zero() || payment.is_zero() || other.negative == payment.negative {
                return Err(CalcError::Code(5));
            }
        } else if at_start.negative == at_end.negative {
            return Err(CalcError::Code(5));
        }
        let end_with_payments = at_end.is_zero() || payment.is_zero() || at_end.negative == payment.negative;

        // The logarithm of one side over the other, signs aside.
        let log_ratio = |side: Number, other: Number| -> Result<Number, CalcError> {
            if side.is_zero() || other.is_zero() {
                return Err(CalcError::Code(5));
            }
            if !side.negative && other.negative {
                let quotient = fw(Number::divide(other.magnitude(), side.magnitude()))?;
                Ok(fw(firmware::natural_log(quotient))?.negated())
            } else {
                let quotient = fw(Number::divide(side.magnitude(), other.magnitude()))?;
                fw(firmware::natural_log(quotient))
            }
        };
        // How fast the growing amounts grow, as a share of the side they stand on.
        let share = |side: Number, first: Number, second: Number| -> Result<Number, CalcError> {
            if compound_odd {
                return fw(Number::divide(Number::multiply(count, first), side));
            }
            let plain = fw(Number::divide(Number::multiply(whole, first), side))?;
            if longer.is_zero() {
                return Ok(plain);
            }
            let extra = fw(Number::divide(Number::multiply(Number::add(whole, Number::ONE), second), side))?;
            Ok(Number::add(plain, extra))
        };

        let mut rate = Number::ZERO;
        for _ in 0..200 {
            let growth = Number::add(Number::ONE, rate);
            let mut power = Number::ONE;
            let mut odd_power = Number::ONE;
            // The payments' sum less one, and how fast that sum grows with the logarithm.
            let series: Number;
            let slope: Number;
            if rate.is_zero() {
                series = Number::add(whole, Number::MINUS_ONE);
                slope = fw(Number::divide(Number::multiply(whole, series), Number::TWO))?;
            } else {
                if growth.is_zero() || growth.negative {
                    return Err(CalcError::Code(5));
                }
                let log = fw(firmware::natural_log_one_plus(rate))?;
                let compounded = fw(firmware::exponential_of_product_and_minus_one(log, whole))?;
                power = compounded.0;
                let sum = fw(Number::divide(compounded.1, rate))?;
                series = Number::add(sum, Number::MINUS_ONE);
                let first = Number::multiply(Number::add(whole, Number::MINUS_ONE), sum);
                let second = fw(Number::divide(Number::add(sum, whole.negated()), rate))?;
                slope = Number::add(first, second.negated());
                if compound_odd {
                    odd_power = fw(firmware::exponential_of_product(log, part))?;
                }
            }
            let paid = Number::multiply(payment, series);
            // The odd period's growth is applied before the whole periods'.
            let first = Number::multiply(
                if compound_odd {
                    Number::multiply(grown, odd_power)
                } else {
                    grown
                },
                power,
            );
            let second = if longer.is_zero() {
                Number::ZERO
            } else {
                Number::multiply(Number::multiply(longer, power), growth)
            };
            let last_payment = if payment_grows {
                Number::multiply(payment, power)
            } else {
                Number::ZERO
            };

            let step: Number;
            if end_with_payments {
                let paying = Number::add(Number::add(at_end, paid), last_payment);
                let growing = Number::add(first, second);
                if paying.is_zero() || growing.is_zero() {
                    return Err(CalcError::Code(5));
                }
                let mut weight = share(growing, first, second)?;
                if payment_grows {
                    let adjustment = fw(Number::divide(Number::multiply(whole, last_payment), paying))?;
                    weight = Number::add(weight, adjustment.negated());
                }
                let slope_adjustment = fw(Number::divide(Number::multiply(payment, slope), paying))?;
                weight = Number::add(weight, slope_adjustment.negated());
                if weight.is_zero() {
                    return Err(CalcError::Code(5));
                }
                step = Number::multiply(log_ratio(paying, growing)?, fw(Number::divide(Number::ONE, weight))?);
            } else {
                let paying = Number::add(Number::add(Number::add(paid, first), second), last_payment);
                if paying.is_zero() {
                    return Err(CalcError::Code(5));
                }
                let mut weight = share(paying, first, second)?;
                if payment_grows {
                    let adjustment = fw(Number::divide(Number::multiply(whole, last_payment), paying))?;
                    weight = Number::add(weight, adjustment);
                }
                let slope_adjustment = fw(Number::divide(Number::multiply(payment, slope), paying))?;
                weight = Number::add(slope_adjustment, weight);
                if weight.is_zero() {
                    return Err(CalcError::Code(5));
                }
                step = Number::multiply(
                    log_ratio(paying, at_end)?.negated(),
                    fw(Number::divide(Number::ONE, weight))?,
                );
            }
            // Two sides that agree in every digit end the search where it stands.
            if step.is_zero() {
                return Ok((rate, rate));
            }
            let change = Number::multiply(growth, fw(firmware::exponential_and_minus_one(step))?.1);
            let next = Number::add(rate, change);
            // The search ends when the rate, in its ten digits, has moved by less than 1e-8.
            let before = Number::new(rate.negative, rate.mantissa / 1000 * 1000, rate.exponent);
            let moved = Number::add(next.rounded_to_ten(), before.negated());
            let last = rate;
            rate = next;
            // A rate that has fallen to minus one hundred per cent is the answer.
            if Number::add(Number::ONE, rate).is_zero() {
                return Ok((rate, last));
            }
            if moved.is_zero() || moved.exponent < -8 {
                return Ok((rate, last));
            }
        }
        Err(CalcError::Code(5))
    }

    // MARK: - Cash flows

    /// The number in n as the index of a cash flow.
    pub fn flow_index(&self) -> Result<usize, CalcError> {
        Ok(self.flow_index_allow(0)? as usize)
    }

    /// The number in n as the index of a cash flow, allowing a lowest index below zero.
    pub fn flow_index_allow(&self, lowest: i64) -> Result<i64, CalcError> {
        match self.financial[0].integer_value() {
            Some(index)
                if self.financial[0].is_integer()
                    && index >= lowest
                    && index <= self.register_count() as i64
                    && index <= 20 =>
            {
                Ok(index)
            }
            _ => Err(CalcError::Code(6)),
        }
    }

    /// CF0 to CF19 are R0 to R.9, and the one after the last register there is, is FV.
    pub fn flow(&self, index: usize) -> Result<DecimalFloat, CalcError> {
        if index > self.register_count() {
            return Err(CalcError::Code(6));
        }
        Ok(if index < self.register_count() {
            self.registers[index]
        } else {
            self.financial[4]
        })
    }

    pub fn set_flow(&mut self, index: usize, value: DecimalFloat) -> Result<(), CalcError> {
        if index > self.register_count() {
            return Err(CalcError::Code(6));
        }
        if index < self.register_count() {
            self.registers[index] = value;
        } else {
            self.financial[4] = value;
        }
        Ok(())
    }

    /// NPV, in the original's own thirteen-digit steps. It works back from the last
    /// flow, dividing by one plus the rate for each period, takes a repeated flow as an
    /// annuity, and carries the division one period past the first flow before
    /// multiplying it back.
    pub fn net_present_value(&self) -> Result<DecimalFloat, CalcError> {
        let last = self.flow_index()?;
        let hundred = Number::from_decimal(&DecimalFloat::from(100));
        let rate = fw(Number::divide(Number::from_decimal(&self.financial[1]), hundred))?;
        let growth = Number::add(Number::ONE, rate);
        if growth.is_zero() || growth.negative {
            return Err(CalcError::Code(5));
        }
        let mut value = Number::ZERO;
        for index in (0..=last).rev() {
            let amount = Number::from_decimal(&self.flow(index)?);
            let count: i64 = if index == 0 {
                1
            } else {
                self.flow_counts[index].integer_magnitude().unwrap_or(1)
            };
            if count == 1 {
                value = fw(Number::divide(Number::add(value, amount), growth))?;
            } else if rate.is_zero() {
                value = Number::add(
                    Number::multiply(amount, Number::from_decimal(&DecimalFloat::from(count))),
                    value,
                );
            } else if count > 1 {
                let log = fw(firmware::natural_log(growth))?;
                let discount = fw(firmware::exponential_of_product_and_minus_one(
                    log,
                    Number::from_decimal(&DecimalFloat::from(count)).negated(),
                ))?;
                let annuity = fw(Number::divide(discount.1.negated(), rate))?;
                value = Number::add(
                    Number::multiply(amount, annuity),
                    Number::multiply(value, discount.0),
                );
            }
        }
        Ok(firmware::real_result(Number::multiply(value, growth).rounded_to_ten()).value)
    }

    /// IRR. The original looks at the flows before it starts: with no change of sign
    /// among them there is no rate to find, and it gives up if their running total
    /// changes sign more than once. Its search then starts from a guess made from the
    /// totals either side of the running total's low point.
    pub fn rate_of_return(&self) -> Result<DecimalFloat, CalcError> {
        let last = self.flow_index()?;
        let mut amounts: Vec<Dd> = vec![];
        for index in 0..=last {
            let amount = self.flow(index)?.dd();
            let count: i64 = if index == 0 {
                1
            } else {
                self.flow_counts[index].integer_magnitude().unwrap_or(1)
            };
            amounts.extend(std::iter::repeat(amount).take(count as usize));
        }
        let changes = |values: &[Dd]| -> usize {
            let signs: Vec<bool> = values
                .iter()
                .filter(|v| !v.is_zero())
                .map(|v| v.is_negative())
                .collect();
            signs.windows(2).filter(|w| w[0] != w[1]).count()
        };
        let mut totals: Vec<Dd> = vec![];
        let mut total = Dd::ZERO;
        for amount in &amounts {
            total = total + *amount;
            totals.push(total);
        }
        // With nothing but zeros the answer is zero, and it takes the place of X as well.
        if amounts.iter().all(|a| a.is_zero()) {
            return Err(CalcError::NothingToSearch);
        }
        let flow_changes = changes(&amounts);
        if flow_changes == 0 {
            return Err(CalcError::Code(7));
        }
        let total_changes = changes(&totals);
        if total_changes >= 2 {
            return Err(CalcError::Code(3));
        }
        // A running total that never changes sign leaves only a rate below zero to
        // find, and the total run from the last flow backwards is judged the same way.
        if total_changes == 0 {
            let mut backwards: Vec<Dd> = vec![];
            let mut sum = Dd::ZERO;
            for amount in amounts.iter().rev() {
                sum = sum + *amount;
                backwards.push(sum);
            }
            let backward_changes = changes(&backwards);
            if backward_changes == 0 {
                return Err(CalcError::Code(7));
            }
            if backward_changes >= 2 {
                return Err(CalcError::Code(3));
            }
        }

        // The low point of the running total divides what is put in from what comes back.
        let starts_negative = amounts.iter().find(|a| !a.is_zero()).unwrap().is_negative();
        let mut low = 0;
        for (index, value) in totals.iter().enumerate() {
            let lower = if starts_negative {
                *value < totals[low]
            } else {
                totals[low] < *value
            };
            if lower {
                low = index;
            }
        }

        // From here on the work is in the original's thirteen digits.
        let number = |value: i64| Number::from_decimal(&DecimalFloat::from(value));
        // One plus the rate is kept to twelve digits between passes.
        let kept = |value: Number| Number::new(value.negative, value.mantissa / 10 * 10, value.exponent);

        // The first guess: the money back over the money put in, spread over the time
        // between the middle of one and the middle of the other.
        let mut growth = Number::ONE;
        let mut put = Number::ZERO;
        let mut back = Number::ZERO;
        let mut put_time = Number::ZERO;
        let mut back_time = Number::ZERO;
        let mut time: i64 = 0;
        for index in 0..=last {
            let amount = Number::from_decimal(&self.flow(index)?);
            let count: i64 = if index == 0 {
                1
            } else {
                self.flow_counts[index].integer_magnitude().unwrap_or(1)
            };
            for _ in 0..count {
                let weighted = Number::multiply(number(time), amount);
                if (time as usize) <= low {
                    put = Number::add(put, amount);
                    put_time = Number::add(put_time, weighted);
                } else {
                    back = Number::add(back, amount);
                    back_time = Number::add(back_time, weighted);
                }
                time += 1;
            }
        }
        if !put.is_zero() && !back.is_zero() && put.negative != back.negative {
            let back_over_back = fw(Number::divide(back_time, back))?;
            let put_over_put = fw(Number::divide(put_time, put))?.rounded_to_ten().negated();
            let span = Number::add(back_over_back, put_over_put);
            if !span.is_zero() {
                let ratio = fw(Number::divide(back.magnitude(), put.magnitude()))?;
                let log = fw(firmware::natural_log(ratio))?;
                let power = Number::multiply(log, fw(Number::divide(Number::ONE, span))?);
                growth = Number::add(Number::ONE, fw(firmware::exponential_and_minus_one(power))?.1);
            }
        }
        growth = kept(growth);

        // Newton's method on the flows' value at the time the money starts to come back.
        let turn = number((low + 1) as i64);
        // Where the search had got to when it could go no further.
        let failure = |growth: Number| -> CalcError {
            let rate = Number::multiply(
                Number::add(growth, Number::MINUS_ONE),
                number(100),
            )
            .rounded_to_ten();
            CalcError::Search(firmware::real_result(rate).value)
        };
        for _ in 0..100 {
            if growth.is_zero() || growth.negative {
                return Err(failure(growth));
            }
            let rate = Number::add(growth, Number::MINUS_ONE);
            // The value of the flows and its slope, worked back from the last flow.
            let mut value = Number::ZERO;
            let mut slope = Number::ZERO;
            for index in (0..=last).rev() {
                let amount = Number::from_decimal(&self.flow(index)?);
                let count: i64 = if index == 0 {
                    1
                } else {
                    self.flow_counts[index].integer_magnitude().unwrap_or(1)
                };
                if count == 1 {
                    slope = fw(Number::divide(Number::add(slope, value), growth))?;
                    value = fw(Number::divide(Number::add(value, amount), growth))?;
                } else if rate.is_zero() {
                    slope = Number::add(
                        Number::add(slope, Number::multiply(number(count), value)),
                        Number::multiply(amount, number(count * (count - 1) / 2)),
                    );
                    value = Number::add(value, Number::multiply(amount, number(count)));
                } else if count > 1 {
                    let log = fw(firmware::natural_log(growth))?;
                    let discount = fw(firmware::exponential_of_product_and_minus_one(
                        log,
                        number(count).negated(),
                    ))?;
                    let annuity = fw(Number::divide(discount.1.negated(), rate))?;
                    let next = Number::add(
                        Number::multiply(amount, annuity),
                        Number::multiply(value, discount.0),
                    );
                    // The new value goes into the count's product as its ten stored digits.
                    let carried = Number::add(
                        Number::multiply(number(count), next.rounded_to_ten()),
                        Number::multiply(slope, discount.0),
                    );
                    let shortfall = fw(Number::divide(Number::add(number(count), annuity.negated()), rate))?;
                    slope = Number::add(carried, Number::multiply(amount, shortfall).negated());
                    value = next;
                }
            }
            let mut next = growth;
            let mut settled = true;
            if !value.is_zero() {
                let mut divisor = fw(Number::divide(slope, value))?;
                divisor = Number::add(divisor, turn.negated());
                if divisor.is_zero() {
                    return Err(failure(growth));
                }
                // A step down never takes away more than two thirds.
                let limit = Number::new(true, 1_500_000_000_000, 0);
                if divisor.negative
                    && (divisor.exponent < 0 || (divisor.exponent == 0 && divisor.mantissa < limit.mantissa))
                {
                    divisor = limit;
                }
                let step = fw(Number::divide(growth, divisor))?;
                next = Number::add(growth, step);
                // The search ends with a step too small to show in ten digits.
                settled = step.is_zero() || step.exponent - growth.exponent < -10;
            }
            if settled {
                let rate = Number::multiply(
                    Number::add(next, Number::MINUS_ONE),
                    number(100),
                )
                .rounded_to_ten();
                return Ok(firmware::real_result(rate).value);
            }
            growth = kept(next);
        }
        Err(failure(growth))
    }

    // MARK: - Amortization and simple interest

    /// AMORT: the interest and the principal paid over the number of payments in X.
    pub fn amortize(&mut self) -> Result<(), CalcError> {
        let payments = match self.x.integer_part().integer_magnitude() {
            Some(payments) if !self.x.negative && payments >= 1 => payments,
            _ => return Err(CalcError::Code(5)),
        };
        let rate = DecimalFloat::divide(self.financial[1], DecimalFloat::from(100))
            .map(|(value, _)| value)
            .unwrap_or(DecimalFloat::ZERO);
        // The payment is taken as the display shows it.
        let payment = self.rounded_for_display(self.financial[3]);
        let mut remaining = self.financial[2];
        let mut interest_paid = DecimalFloat::ZERO;
        let mut principal_paid = DecimalFloat::ZERO;
        for index in 0..payments {
            // With payments at the beginning, the first one of all carries no interest.
            let free = self.begin && index == 0 && self.financial[0].is_zero();
            // The interest on the balance is rounded as the display shows it.
            let interest = if free {
                DecimalFloat::ZERO
            } else {
                self.rounded_for_display(DecimalFloat::multiply(remaining, rate).0)
            };
            let principal = DecimalFloat::add(payment, interest).0;
            remaining = self.rounded_for_display(DecimalFloat::add(remaining, principal).0);
            // The interest is totalled as an amount, and shown with the payment's sign.
            interest_paid = DecimalFloat::add(interest_paid, interest.magnitude()).0;
            principal_paid = DecimalFloat::add(principal_paid, principal).0;
        }
        if payment.negative {
            interest_paid = interest_paid.negated();
        }
        self.financial[0] = DecimalFloat::add(self.financial[0], DecimalFloat::from(payments)).0;
        self.financial[2] = remaining;
        // The number of payments and what was in Y move up to make room.
        self.t = self.y;
        self.z = self.x;
        self.x = interest_paid;
        self.y = principal_paid;
        Ok(())
    }

    /// INT: simple interest on PV over n days at i a year, on a 360-day year in X and a
    /// 365-day year in Z, with the principal in Y.
    pub fn simple_interest(&mut self) -> Result<(), CalcError> {
        let product = (self.dd(0) * self.dd(2) * self.dd(1) / Dd::new(100.0)).negated();
        self.push(self.rounded(product / Dd::new(365.0)));
        self.push(self.financial[2].negated());
        self.push(self.rounded(product / Dd::new(360.0)));
        Ok(())
    }

    // MARK: - The calendar

    /// A date keyed as M.DDYYYY, or as D.MMYYYY with D.MY lit.
    fn calendar_day(&self, value: DecimalFloat) -> Result<CalendarDay, CalcError> {
        if value.negative || value.is_zero() || value.exponent < 0 || value.exponent > 1 {
            return Err(CalcError::Code(8));
        }
        let divisor = DecimalFloat::pow10(3 - value.exponent) as u64;
        let scaled = (value.mantissa / divisor) as i64;
        let first = scaled / 1_000_000;
        let second = scaled / 10_000 % 100;
        let year = (scaled % 10_000) as i32;
        let (month, day) = if self.day_month_year {
            (second as i32, first as i32)
        } else {
            (first as i32, second as i32)
        };
        if month < 1 || month > 12 || day < 1 || day > CalendarDay::days_in(month, year) {
            return Err(CalcError::Code(8));
        }
        let result = CalendarDay { year, month, day };
        if result.number() < first_day() || result.number() > last_day() {
            return Err(CalcError::Code(8));
        }
        Ok(result)
    }

    /// DATE: the date so many days from the one in Y, shown with its day of the week.
    pub fn add_days(&mut self) -> Result<(), CalcError> {
        let start = self.calendar_day(self.y)?;
        let days = match self.x.integer_part().integer_value() {
            Some(days) => days,
            None => return Err(CalcError::Code(8)),
        };
        let number = start.number() as i64 + days;
        if number < first_day() as i64 || number > last_day() as i64 {
            return Err(CalcError::Code(8));
        }
        let day = CalendarDay::from_number(number as i32);
        let (first, second) = if self.day_month_year {
            (day.day, day.month)
        } else {
            (day.month, day.day)
        };
        let coefficient = (first as u128) * 1_000_000 + (second as u128) * 10_000 + day.year as u128;
        self.binary(DecimalFloat::make(false, coefficient, -6).0);
        self.shown_date = Some(ShownDate {
            first,
            second,
            year: day.year,
            weekday: day.weekday(),
        });
        Ok(())
    }

    /// ΔDYS: the days from the date in Y to the date in X, and in Y the same on a 30-day month.
    pub fn days_between(&mut self) -> Result<(), CalcError> {
        let from = self.calendar_day(self.y)?;
        let to = self.calendar_day(self.x)?;
        let from_day = if from.day == 31 { 30 } else { from.day };
        let to_day = if to.day == 31 && from.day >= 30 { 30 } else { to.day };
        let thirty = 360 * (to.year - from.year) + 30 * (to.month - from.month) + (to_day - from_day);
        self.last_x = self.x;
        self.x = DecimalFloat::from((to.number() - from.number()) as i64);
        self.y = DecimalFloat::from(thirty as i64);
        Ok(())
    }

    // MARK: - Bonds

    /// PRICE and YTM for a bond with a coupon every six months, bought on the date in Y
    /// and maturing on the date in X. PMT is the coupon rate; i is the yield, or PV the price.
    pub fn bond(&mut self, finds_yield: bool) -> Result<(), CalcError> {
        let settlement = self.calendar_day(self.y)?;
        let maturity = self.calendar_day(self.x)?;
        if settlement.number() >= maturity.number() {
            return Err(CalcError::Code(8));
        }
        // Coupons fall every six months back from maturity.
        let mut coupons = 1i32;
        let mut next = maturity;
        let mut previous = maturity.adding_months(-6);
        while previous.number() > settlement.number() {
            next = previous;
            coupons += 1;
            previous = maturity.adding_months(-6 * coupons);
        }
        let period = Dd::new((next.number() - previous.number()) as f64);
        let to_maturity = Dd::new((maturity.number() - settlement.number()) as f64);

        let number = |value: i64| Number::from_decimal(&DecimalFloat::from(value));
        let fin_i = self.financial[1];
        let fin_pmt = self.financial[3];
        // The price is worked out in the original's own thirteen-digit steps.
        let exact_price = |found: Option<Number>| -> Result<(DecimalFloat, Number, DecimalFloat), CalcError> {
            let elapsed = fw(Number::divide(
                number((next.number() - previous.number() - (next.number() - settlement.number())) as i64),
                number((next.number() - previous.number()) as i64),
            ))?
            .rounded_to_ten();
            let periods = Number::add(number(coupons as i64), elapsed.negated())
                .rounded_to_ten()
                .decimal_float();
            let whole = Number::from_decimal(&periods.integer_part());
            let part = Number::from_decimal(&periods.fractional_part());
            // After a search for the yield, the rate found is used with all its digits.
            let rate = match found {
                Some(rate) => rate,
                None => fw(Number::divide(
                    Number::from_decimal(&fin_i),
                    number(200),
                ))?
                .rounded_to_ten(),
            };
            let coupon = fw(Number::divide(Number::from_decimal(&fin_pmt), number(2)))?;
            let growth = Number::add(Number::ONE, rate);
            if growth.is_zero() || growth.negative {
                return Err(CalcError::Code(5));
            }
            let log = fw(firmware::natural_log_one_plus(rate))?;
            let discount = fw(firmware::exponential_of_product_and_minus_one(log, whole.negated()))?;
            // The coupons after the next one, as an annuity, then the next one with them.
            let annuity = if rate.is_zero() {
                whole
            } else {
                fw(Number::divide(discount.1.negated(), rate))?
            };
            let coupon_sum = Number::multiply(coupon, Number::multiply(annuity, growth));
            let redemption = Number::multiply(Number::add(number(100), coupon), discount.0);
            let at_next_coupon = Number::add(redemption, coupon_sum);
            // Brought back to the settlement date, and rounded to ten digits there.
            // A lone period to run earns simple interest.
            let odd = if period < to_maturity {
                fw(firmware::exponential_of_product(log, part))?
            } else {
                Number::add(Number::ONE, Number::multiply(part, rate))
            };
            let today = fw(Number::divide(at_next_coupon, odd))?.rounded_to_ten();
            // On a coupon date no interest has accrued, and the coupon paid that day is not the buyer's.
            let interest = if part.is_zero() {
                Number::ZERO
            } else {
                Number::multiply(coupon, Number::add(Number::ONE, part.negated()))
            };
            let value = Number::add(today, (if part.is_zero() { coupon } else { interest }).negated());
            Ok((firmware::real_result(value).value, interest, periods.fractional_part()))
        };

        if !finds_yield {
            let price = exact_price(None)?;
            self.financial[2] = price.0;
            self.financial[0] = price.2;
            self.t = self.y;
            self.z = self.x;
            self.y = firmware::real_result(price.1).value;
            self.x = price.0;
            return Ok(());
        }

        // The yield comes from the same search as the i key.
        let price = Number::from_decimal(&self.financial[2]);
        if price.is_zero() || price.negative {
            return Err(CalcError::Code(5));
        }
        let days = next.number() - previous.number();
        // The part of the period gone by is rounded to ten digits, and the accrued
        // interest and the periods still to run are both reckoned from that.
        let elapsed = fw(Number::divide(
            number((days - (next.number() - settlement.number())) as i64),
            number(days as i64),
        ))?
        .rounded_to_ten();
        let periods = Number::add(number(coupons as i64), elapsed.negated())
            .rounded_to_ten()
            .decimal_float();
        let coupon = fw(Number::divide(Number::from_decimal(&fin_pmt), number(2)))?;
        let paid = Number::add(price, Number::multiply(coupon, elapsed)).rounded_to_ten();
        let on_coupon_date = periods.fractional_part().is_zero();
        let future = if on_coupon_date {
            number(100)
        } else {
            Number::add(number(100), coupon)
        };
        let search = self.rate_search(
            periods,
            paid.negated(),
            coupon,
            future,
            !on_coupon_date,
            period < to_maturity,
        )?;
        let rate = search.0;
        let yield_value = firmware::real_result(
            Number::multiply(
                Number::multiply(rate, number(100)).rounded_to_ten(),
                Number::TWO,
            ),
        )
        .value;
        self.financial[1] = yield_value;
        self.financial[0] = periods.fractional_part();
        // The price is then worked out again from the yield found, and left in PV.
        if period < to_maturity {
            self.financial[2] = exact_price(Some(rate))?.0;
        }
        self.push(yield_value);
        Ok(())
    }

    // MARK: - Depreciation

    /// SL, SOYD and DB: the depreciation for the year in X, and in Y what is left to
    /// depreciate. n is the life, PV the cost, FV the salvage value and i the DB factor.
    pub fn depreciation(&mut self, method: Fn) -> Result<(), CalcError> {
        let life = self.dd(0);
        let cost = self.dd(2);
        let salvage = self.dd(4);
        let factor = self.dd(1);
        let year = match self.x.integer_magnitude() {
            Some(year)
                if !life.is_negative()
                    && !life.is_zero()
                    && !self.x.negative
                    && !self.x.is_zero()
                    && self.x.is_integer()
                    && year <= 100_000 =>
            {
                year
            }
            _ => return Err(CalcError::Code(5)),
        };
        let whole = life.truncated();
        let part = life - whole;
        let years_sum = (whole + Dd::ONE) * (whole + Dd::new(2.0) * part) / Dd::new(2.0);

        // What is left to depreciate after so many years.
        let remaining = |years: i64| -> Dd {
            let elapsed = Dd::new(years as f64);
            // Declining balance has nothing to take when the asset is already worth less
            // than its salvage value.
            if method == Fn::DecliningBalance && cost < salvage {
                return Dd::ZERO;
            }
            if years <= 0 {
                return cost - salvage;
            }
            // The last year takes whatever is left, and later years have nothing.
            if elapsed >= life {
                return Dd::ZERO;
            }
            match method {
                Fn::StraightLine => (cost - salvage) * (Dd::ONE - elapsed / life),
                Fn::SumOfYears => {
                    let taken = elapsed * (Dd::new(2.0) * life - elapsed + Dd::ONE) / Dd::new(2.0);
                    (cost - salvage) * (Dd::ONE - taken / years_sum)
                }
                _ => {
                    let mut book = cost;
                    let keep = Dd::ONE - factor / (Dd::new(100.0) * life);
                    for _ in 0..years {
                        book = book * keep;
                    }
                    // The book value never goes below the salvage value.
                    if book < salvage {
                        Dd::ZERO
                    } else {
                        book - salvage
                    }
                }
            }
        };

        // Each year's amount is the difference of two values rounded as the display shows them.
        let before = self.rounded_for_display(self.rounded(remaining(year - 1)));
        let after = self.rounded_for_display(self.rounded(remaining(year)));
        self.t = self.y;
        self.z = self.x;
        self.y = after;
        self.x = DecimalFloat::subtract(before, after).0;
        Ok(())
    }
}