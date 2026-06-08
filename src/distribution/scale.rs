use std::ops::{Div, DivAssign, Mul, MulAssign};

use malachite::{
    Natural, Rational,
    base::num::{
        arithmetic::traits::Gcd,
        basic::traits::{One, Zero},
    },
};

use super::Distribution;

impl MulAssign<&Natural> for Distribution {
    fn mul_assign(&mut self, rhs: &Natural) {
        let gcd = rhs.gcd(&self.denominator);
        let reduced_rhs = rhs / &gcd;

        self.denominator /= &gcd;

        if reduced_rhs != Natural::ONE {
            for numerator in self.numerators.iter_mut() {
                *numerator *= &reduced_rhs;
            }
        }
    }
}

impl MulAssign<Natural> for Distribution {
    fn mul_assign(&mut self, rhs: Natural) {
        *self *= &rhs;
    }
}

impl Mul<&Natural> for &Distribution {
    type Output = Distribution;

    fn mul(self, rhs: &Natural) -> Distribution {
        let mut dist = self.clone();
        dist *= rhs;
        dist
    }
}

impl Mul<&Natural> for Distribution {
    type Output = Distribution;

    fn mul(mut self, rhs: &Natural) -> Distribution {
        self *= rhs;
        self
    }
}

impl Mul<Natural> for &Distribution {
    type Output = Distribution;

    fn mul(self, rhs: Natural) -> Distribution {
        self * &rhs
    }
}

impl Mul<Natural> for Distribution {
    type Output = Distribution;

    fn mul(self, rhs: Natural) -> Distribution {
        self * &rhs
    }
}

impl DivAssign<&Natural> for Distribution {
    fn div_assign(&mut self, rhs: &Natural) {
        assert!(*rhs != Natural::ZERO, "Cannot divide by zero");

        self.denominator *= rhs;
        self.reduce();
    }
}

impl DivAssign<Natural> for Distribution {
    fn div_assign(&mut self, rhs: Natural) {
        *self /= &rhs;
    }
}

impl Div<&Natural> for &Distribution {
    type Output = Distribution;

    fn div(self, rhs: &Natural) -> Distribution {
        let mut dist = self.clone();
        dist /= rhs;
        dist
    }
}

impl Div<&Natural> for Distribution {
    type Output = Distribution;

    fn div(mut self, rhs: &Natural) -> Distribution {
        self /= rhs;
        self
    }
}

impl Div<Natural> for &Distribution {
    type Output = Distribution;

    fn div(self, rhs: Natural) -> Distribution {
        self / &rhs
    }
}

impl Div<Natural> for Distribution {
    type Output = Distribution;

    fn div(self, rhs: Natural) -> Distribution {
        self / &rhs
    }
}

impl MulAssign<&Rational> for Distribution {
    fn mul_assign(&mut self, rhs: &Rational) {
        *self *= rhs.numerator_ref();
        *self /= rhs.denominator_ref();
    }
}

impl MulAssign<Rational> for Distribution {
    fn mul_assign(&mut self, rhs: Rational) {
        *self *= &rhs;
    }
}

impl Mul<&Rational> for &Distribution {
    type Output = Distribution;

    fn mul(self, rhs: &Rational) -> Distribution {
        let mut dist = self.clone();
        dist *= rhs;
        dist
    }
}

impl Mul<&Rational> for Distribution {
    type Output = Distribution;

    fn mul(mut self, rhs: &Rational) -> Distribution {
        self *= rhs;
        self
    }
}

impl Mul<Rational> for &Distribution {
    type Output = Distribution;

    fn mul(self, rhs: Rational) -> Distribution {
        self * &rhs
    }
}

impl Mul<Rational> for Distribution {
    type Output = Distribution;

    fn mul(self, rhs: Rational) -> Distribution {
        self * &rhs
    }
}

impl DivAssign<&Rational> for Distribution {
    fn div_assign(&mut self, rhs: &Rational) {
        assert!(*rhs != Rational::ZERO, "Cannot divide by zero");

        *self *= rhs.denominator_ref();
        *self /= rhs.numerator_ref();
    }
}

impl DivAssign<Rational> for Distribution {
    fn div_assign(&mut self, rhs: Rational) {
        *self /= &rhs;
    }
}

impl Div<&Rational> for &Distribution {
    type Output = Distribution;

    fn div(self, rhs: &Rational) -> Distribution {
        let mut dist = self.clone();
        dist /= rhs;
        dist
    }
}

impl Div<&Rational> for Distribution {
    type Output = Distribution;

    fn div(mut self, rhs: &Rational) -> Distribution {
        self /= rhs;
        self
    }
}

impl Div<Rational> for &Distribution {
    type Output = Distribution;

    fn div(self, rhs: Rational) -> Distribution {
        self / &rhs
    }
}

impl Div<Rational> for Distribution {
    type Output = Distribution;

    fn div(self, rhs: Rational) -> Distribution {
        self / &rhs
    }
}
