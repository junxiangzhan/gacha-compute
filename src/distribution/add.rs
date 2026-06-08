use std::ops::{Add, AddAssign};

use super::Distribution;

impl AddAssign<&Distribution> for Distribution {
    fn add_assign(&mut self, rhs: &Distribution) {
        let lhs_len = self.len();
        let rhs_len = rhs.len();

        let ref mut numerators = self.numerators;
        numerators.reserve(rhs_len.saturating_sub(lhs_len));

        for (lhs_num, rhs_num) in numerators.iter_mut().zip(rhs.numerators.iter()) {
            *lhs_num *= &rhs.denominator;
            *lhs_num += rhs_num * &self.denominator;
        }

        if lhs_len > rhs_len {
            for lhs_num in numerators.iter_mut().skip(rhs_len) {
                *lhs_num *= &rhs.denominator;
            }
        } else if rhs_len > lhs_len {
            for rhs_num in rhs.numerators.iter().skip(lhs_len) {
                numerators.push(rhs_num * &self.denominator);
            }
        }

        self.denominator *= &rhs.denominator;
        self.reduce();
    }
}

impl AddAssign for Distribution {
    fn add_assign(&mut self, rhs: Self) {
        *self += &rhs;
    }
}

impl Add for &Distribution {
    type Output = Distribution;

    fn add(mut self,  mut rhs: Self) -> Distribution {
        if self.len() < rhs.len() {
            (self, rhs) = (rhs, self);
        }
        
        let mut result = self.clone();
        result += rhs;
        result
    }
}

impl Add<&Distribution> for Distribution {
    type Output = Distribution;

    fn add(mut self, rhs: &Distribution) -> Distribution {
        self += rhs;
        self
    }
}

impl Add<Distribution> for &Distribution {
    type Output = Distribution;

    fn add(self, rhs: Distribution) -> Distribution {
        rhs + self
    }
}

impl Add for Distribution {
    type Output = Distribution;

    fn add(self, rhs: Self) -> Distribution {
        if self.len() >= rhs.len() {
            self + &rhs
        } else {
            rhs + &self
        }
    }
}
