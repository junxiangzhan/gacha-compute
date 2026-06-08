use std::ops::{Bound, RangeBounds};

use malachite::{
    Natural, Rational,
    base::{
        num::{
            arithmetic::traits::{GcdAssign, Lcm, Pow},
            basic::traits::{One, Zero},
            conversion::traits::{RoundingFrom, RoundingInto},
            logic::traits::{LowMask, SignificantBits},
        },
        rounding_modes::RoundingMode,
    },
};

mod add;
mod convolve;
mod scale;

#[derive(Debug, Clone)]
pub struct Distribution {
    numerators: Vec<Natural>,
    denominator: Natural,
}

impl Distribution {
    pub fn from_rationals(rationals: Vec<Rational>) -> Self {
        let size = rationals.len();

        if size == 0 {
            return Self::zero();
        }

        let denominator = rationals
            .iter()
            .fold(Natural::ONE, |acc, r| acc.lcm(r.denominator_ref()));

        let numerators = rationals
            .into_iter()
            .map(|r| r.to_numerator_and_denominator())
            .map(|(n, d)| n * &denominator / d)
            .collect::<Vec<Natural>>();

        Self {
            numerators,
            denominator,
        }
    }

    pub fn reduced_from_naturals_and_denominator(
        numerators: Vec<Natural>,
        denominator: Natural,
    ) -> Self {
        let mut dist = Self {
            numerators,
            denominator,
        };

        dist.reduce();
        dist
    }

    pub fn normalized_from_naturals(numerators: Vec<Natural>) -> Self {
        let mut dist = Self {
            numerators,
            denominator: Natural::ONE,
        };

        dist.normalize();
        dist
    }

    pub fn zero() -> Self {
        Self {
            numerators: Vec::new(),
            denominator: Natural::ONE,
        }
    }

    pub fn one() -> Self {
        Self {
            numerators: vec![Natural::ONE],
            denominator: Natural::ONE,
        }
    }
}

impl Distribution {
    pub fn len(&self) -> usize {
        self.numerators.len()
    }

    pub fn is_empty(&self) -> bool {
        self.numerators.is_empty()
    }

    pub fn resize(&mut self, size: usize) {
        self.numerators.resize(size, Natural::ZERO);
    }

    pub fn is_zero(&self) -> bool {
        self.numerators.is_empty()
    }

    pub fn is_one(&self) -> bool {
        self.len() == 1 && self.numerators[0] == Natural::ONE
    }

    pub fn slice<R: RangeBounds<usize>>(&self, range: R) -> Self {
        let start = match range.start_bound() {
            Bound::Included(&s) => s,
            Bound::Excluded(&s) => s + 1,
            Bound::Unbounded => 0,
        };

        let end = match range.end_bound() {
            Bound::Included(&e) => e + 1,
            Bound::Excluded(&e) => e,
            Bound::Unbounded => self.len(),
        };

        let numerators = self.numerators[start..end].to_vec();

        Self {
            numerators,
            denominator: self.denominator.clone(),
        }
    }

    pub fn into_slice<R: RangeBounds<usize>>(mut self, range: R) -> Self {
        let start = match range.start_bound() {
            Bound::Included(&s) => s,
            Bound::Excluded(&s) => s + 1,
            Bound::Unbounded => 0,
        };

        let end = match range.end_bound() {
            Bound::Included(&e) => e + 1,
            Bound::Excluded(&e) => e,
            Bound::Unbounded => self.len(),
        };

        self.numerators = self.numerators[start..end].to_vec();
        self
    }

    pub fn extend(&mut self, rhs: Self) {
        let lhs_len = self.len();
        let rhs_len = rhs.len();

        if rhs_len == 0 {
            return;
        }

        if lhs_len == 0 {
            self.numerators = rhs.numerators;
            self.denominator = rhs.denominator;
            return;
        }

        if self.denominator == rhs.denominator {
            self.numerators.extend(rhs.numerators);
            return;
        } else {
            let new_denominator = (&self.denominator).lcm(&rhs.denominator);
            let lhs_multiplier = &new_denominator / &self.denominator;
            let rhs_multiplier = &new_denominator / &rhs.denominator;

            self.numerators
                .iter_mut()
                .for_each(|num| *num *= &lhs_multiplier);
            self.numerators
                .extend(rhs.numerators.into_iter().map(|num| num * &rhs_multiplier));

            self.denominator = new_denominator;
            self.reduce();
        }
    }
}

impl Distribution {
    pub fn get_numerator_at(&self, index: usize) -> Option<&Natural> {
        self.numerators.get(index)
    }

    pub fn set_numerator_at(&mut self, index: usize, value: Natural) {
        if self.numerators.len() <= index {
            self.numerators.resize(index + 1, Natural::ZERO);
        }

        self.numerators[index] = value;
    }

    pub fn to_numerators(self) -> Vec<Natural> {
        self.numerators
    }

    pub fn get_numerators(&self) -> &[Natural] {
        &self.numerators
    }

    pub fn get_denominator(&self) -> &Natural {
        &self.denominator
    }

    pub fn set_denominator(&mut self, value: Natural) {
        self.denominator = value;
    }

    pub fn to_denominator(self) -> Natural {
        self.denominator
    }

    pub fn to_numerators_and_denominator(self) -> (Vec<Natural>, Natural) {
        (self.numerators, self.denominator)
    }

    pub fn expand_denominator_with(&mut self, target: &Natural) -> Natural {
        if &self.denominator == target {
            return Natural::ONE;
        }

        let denominator = (&target).lcm(&self.denominator);
        let multiplier = &denominator / &self.denominator;

        if denominator == self.denominator {
            return target / &self.denominator;
        }

        self.numerators
            .iter_mut()
            .for_each(|num| *num *= &multiplier);
        self.denominator = denominator.clone();

        if &denominator == target {
            Natural::ONE
        } else {
            denominator / target
        }
    }

    pub fn get_rational_at(&self, index: usize) -> Option<Rational> {
        self.get_numerator_at(index)
            .map(|num| Rational::from_naturals(num.clone(), self.denominator.clone()))
    }

    pub fn set_rational_at(&mut self, index: usize, value: Rational) {
        let (numerator_value, denominator_value) = value.to_numerator_and_denominator();
        let denominator_new = (&denominator_value).lcm(&self.denominator);

        let multiplier_self = &denominator_new / &self.denominator;
        let multiplier_value = &denominator_new / denominator_value;

        if multiplier_self != Natural::ONE {
            self.numerators[index] = Natural::ZERO;

            self.numerators
                .iter_mut()
                .for_each(|num| *num *= &multiplier_self);
            self.denominator = denominator_new;
        }

        if index >= self.len() {
            self.numerators.resize(index + 1, Natural::ZERO);
        }

        self.numerators[index] = numerator_value * multiplier_value;
    }

    pub fn get_rationals(&self) -> Vec<Rational> {
        self.numerators
            .iter()
            .map(|num| Rational::from_naturals(num.clone(), self.denominator.clone()))
            .collect()
    }

    pub fn rounding_into_nearest_at<T: RoundingFrom<Rational>>(&self, index: usize) -> Option<T> {
        self.get_rational_at(index)
            .map(|r| (r.rounding_into(RoundingMode::Nearest) as (T, _)).0)
    }

    pub fn rounding_nearest_into<T: RoundingFrom<Rational>>(&self) -> Vec<T> {
        self.get_rationals()
            .into_iter()
            .map(|r| (r.rounding_into(RoundingMode::Nearest) as (T, _)).0)
            .collect()
    }
}

impl Distribution {
    pub fn reduce(&mut self) {
        let mut divisor = self.denominator.clone();

        self.numerators
            .iter()
            .for_each(|num| divisor.gcd_assign(num));

        if divisor != Natural::ONE {
            self.numerators.iter_mut().for_each(|num| *num /= &divisor);
            self.denominator /= divisor;
        }
    }

    pub fn normalize(&mut self) {
        let denominator = self
            .numerators
            .iter()
            .fold(Natural::ZERO, |acc, num| acc + num);

        self.denominator = if denominator == Natural::ZERO {
            Natural::ONE
        } else {
            denominator
        };
    }

    pub fn moment<T: Fn(Rational) -> Rational>(&self, func: T) -> Rational {
        self.get_rationals()
            .iter()
            .enumerate()
            .map(|(x, r)| func(Rational::const_from_unsigned(x as u64) * r))
            .fold(Rational::ZERO, |acc, val| acc + val)
    }

    pub fn expected_value(&self) -> Rational {
        self.moment(|x| x)
    }

    pub fn variance(&self) -> Rational {
        let expected_value = self.expected_value();
        self.moment(|x| (x - &expected_value).pow(2u64))
    }

    pub fn cumulatived(&self) -> Self {
        let mut cumulative_numerators = Vec::with_capacity(self.len());
        let mut running_sum = Natural::ZERO;

        for numerator in self.numerators.iter() {
            running_sum += numerator;
            cumulative_numerators.push(running_sum.clone());
        }

        Self {
            numerators: cumulative_numerators,
            denominator: self.denominator.clone(),
        }
    }
}

impl Distribution {
    fn get_max_significant_bits(&self) -> u64 {
        self.numerators
            .iter()
            .map(|n| n.significant_bits())
            .max()
            .unwrap_or(0)
    }

    fn get_packed_numerators(&self, offset: u64) -> Natural {
        let mut result = Natural::ZERO;

        for numerator in self.numerators.iter().rev() {
            result <<= offset;
            result |= numerator;
        }

        result
    }

    fn from_packed_numerators(numerators: Natural, offset: u64, denominator: Natural) -> Self {
        let capacity = (numerators.significant_bits() + offset - 1) / offset;
        let mut numerator_vec = Vec::with_capacity(capacity as usize);

        let mut remaining = numerators;
        let mask = Natural::low_mask(offset);

        for _ in 0..capacity {
            numerator_vec.push(&remaining & &mask);
            remaining >>= offset;
        }

        let mut dist = Self {
            numerators: numerator_vec,
            denominator,
        };

        dist.reduce();
        dist
    }
}
