use malachite::{
    Natural, Rational,
    base::num::basic::traits::{One, Zero},
};

use crate::distribution::Distribution;

pub fn had_drawn(pulls: usize, dist: &Distribution) -> Distribution {
    if pulls == 0 {
        return dist.clone();
    }
    
    let mut numerators = dist
        .get_numerators()
        .iter()
        .skip(pulls)
        .cloned()
        .collect::<Vec<_>>();

    // Preserve index 0 for 0th pull, which is always 0
    numerators[0] = Natural::ZERO;

    Distribution::normalized_from_naturals(numerators)
}

pub fn dist_from(probs: Vec<Rational>) -> Distribution {
    Distribution::from_rationals(dist_probs_from(probs))
}

pub fn dist_probs_from(mut probs: Vec<Rational>) -> Vec<Rational> {
    let mut remains = Rational::ONE;
    

    for pull in 0..probs.len() {
        let one_minus_p = Rational::ONE - &probs[pull];
        probs[pull] *= &remains;
        remains *= one_minus_p;
    }

    probs
}