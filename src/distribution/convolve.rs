use std::ops::Mul;

use super::Distribution;

impl Mul for &Distribution {
    type Output = Distribution;

    fn mul(self, rhs: Self) -> Distribution {
        let len_lhs = self.len();
        let len_rhs = rhs.len();

        if len_lhs == 0 || len_rhs == 0 {
            return Distribution::one();
        }

        let offset = 1
            + self.get_max_significant_bits()
            + rhs.get_max_significant_bits()
            + std::cmp::min(len_lhs, len_rhs).ilog2() as u64;

        let numerators = self.get_packed_numerators(offset) * rhs.get_packed_numerators(offset);
        let denominator = &self.denominator * &rhs.denominator;

        Distribution::from_packed_numerators(numerators, offset, denominator)
    }
}

impl Mul for Distribution {
    type Output = Distribution;

    fn mul(self, rhs: Self) -> Distribution {
        &self * &rhs
    }
}

impl Mul<&Distribution> for Distribution {
    type Output = Distribution;

    fn mul(self, rhs: &Distribution) -> Distribution {
        &self * rhs
    }
}

impl Mul<Distribution> for &Distribution {
    type Output = Distribution;

    fn mul(self, rhs: Distribution) -> Distribution {
        self * &rhs
    }
}
