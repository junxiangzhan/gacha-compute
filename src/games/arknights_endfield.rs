use std::sync::{Mutex, OnceLock};

use malachite::{
    Natural, Rational,
    base::num::{
        arithmetic::traits::Lcm,
        basic::traits::{One, OneHalf, Zero},
    },
};

use serde::{Deserialize, Serialize};
use tsify::Tsify;

use crate::distribution::Distribution;
use crate::games::utils::{dist_from, had_drawn};

#[derive(Tsify, Serialize, Deserialize)]
#[tsify(into_wasm_abi, from_wasm_abi)]
#[serde(rename = "ArknightsEndfieldGachaInfo")]
pub struct GachaInfo {
    #[serde(rename = "characterTargetCount")]
    pub character_target_count: usize,
    #[serde(rename = "pityCountCurrentPool")]
    pub pity_count_current_pool: usize,
    #[serde(rename = "pityCountLastCharacter")]
    pub pity_count_last_character: usize,
}

pub fn compute(info: GachaInfo) -> Distribution {
    let character_target_count = info.character_target_count;
    let pity_count_last_character = info.pity_count_last_character % 80;
    let pity_count_current_pool = info.pity_count_current_pool;

    if character_target_count == 0 {
        return Distribution::one();
    }

    // The maximum number of pulls needed to guarantee all target

    let max_pulls = if pity_count_current_pool < 120 {
        if character_target_count == 1 {
            120 - pity_count_current_pool
        } else {
            240 * (character_target_count - 1) - pity_count_current_pool
        }
    } else {
        240 * character_target_count - pity_count_current_pool % 240
    };

    let first_character_dist_size = max_pulls + 1;

    // Basic distribution

    let start = std::time::Instant::now();
    let target_character_dist = target_character_dist(first_character_dist_size);
    println!(
        "Target character distribution computed in {:.2?}",
        start.elapsed()
    );

    // Distribution for the first target character, considering pity and spark
    let first_character_dist_without_spark = if pity_count_last_character == 0 {
        target_character_dist.clone()
    } else {
        target_character_dist_with_pulls(pity_count_last_character, first_character_dist_size)
    };

    let first_character_dist =
        consider_spark(first_character_dist_without_spark, pity_count_current_pool);

    if character_target_count == 1 {
        if pity_count_current_pool < 120 {
            return first_character_dist;
        }

        let mut dist = first_character_dist;

        let last_pull = dist.len() - 1;
        dist.resize(240 - pity_count_current_pool);

        dist.set_numerator_at(
            last_pull,
            dist.get_denominator() - dist.get_numerators()[..last_pull].iter().sum::<Natural>(),
        );

        return dist;
    }

    // Distributions for subsequent target characters
    let mut distributions = multi_character_distributions(
        &first_character_dist,
        character_target_count,
        first_character_dist_size,
    );

    // Combine distributions for all target characters

    let common_denominator = distributions
        .iter()
        .map(|d| d.get_denominator().clone())
        .fold(Natural::ONE, |a, b| a.lcm(b));

    distributions.iter_mut().for_each(|d| {
        d.expand_denominator_with(&common_denominator);
    });

    let mut distributions_iter = distributions.into_iter().map(|d| d.to_numerators());
    let mut final_dist = distributions_iter.next().unwrap();
    final_dist.resize(first_character_dist_size, Natural::ZERO);

    let mut milestone_index = first_character_dist_size - 1;
    let sum = final_dist[..=milestone_index].iter().sum::<Natural>();

    final_dist[milestone_index] = &common_denominator - sum;

    for dist in distributions_iter {
        // Calculate the probability of reaching the milestone index for the current distribution

        let sum_1 = final_dist[..=milestone_index].iter().sum::<Natural>();
        let sum_2 = dist[..milestone_index].iter().sum::<Natural>();
        let milestone_prob = sum_1 - sum_2;

        final_dist.splice(..milestone_index, dist.into_iter().take(milestone_index));

        final_dist[milestone_index] = milestone_prob;

        if milestone_index >= 240 {
            milestone_index -= 240;
        }
    }

    println!("All distributions combined in {:.2?}", start.elapsed());
    // Output distribution
    Distribution::reduced_from_naturals_and_denominator(final_dist, common_denominator)
}

static CHARACTER_DIST_CELL: OnceLock<Distribution> = OnceLock::new();

fn character_dist() -> Distribution {
    if let Some(dist) = CHARACTER_DIST_CELL.get() {
        return dist.clone();
    }

    let mut rationals: Vec<Rational> = Vec::with_capacity(81);

    for pull in 0..81 {
        let numerator = match pull {
            0 => 0,
            1..=65 => 8,
            66..=79 => 8 + 50 * (pull - 65),
            80 => 1000,
            _ => unreachable!(),
        };

        rationals.push(Rational::const_from_unsigneds(numerator, 1000u64));
    }

    let dist = dist_from(rationals);
    CHARACTER_DIST_CELL.set(dist.clone()).ok();

    dist
}

fn character_dist_probs_with_pulls(pulls: usize) -> Distribution {
    had_drawn(pulls, &character_dist())
}

static TARGET_CHARACTER_DIST_CELL: OnceLock<Mutex<Distribution>> = OnceLock::new();

fn target_character_dist(size: usize) -> Distribution {
    let mutex = TARGET_CHARACTER_DIST_CELL.get_or_init(|| Mutex::new(Distribution::zero()));
    let mut dist = mutex.lock().unwrap();
    let dist_len = dist.len();

    if dist_len >= size {
        return dist.slice(0..size);
    }

    let mut rationals = dist.get_rationals();
    if rationals.is_empty() {
        rationals.push(Rational::ZERO);
    }

    let first_character_dist_probs = character_dist().get_rationals();

    for pull in rationals.len()..size {
        let mut terms = Vec::with_capacity(81);
        if pull < first_character_dist_probs.len() {
            terms.push(first_character_dist_probs[pull].clone());
        }
        for rest_pull in 1..pull.min(first_character_dist_probs.len()) {
            terms.push(&first_character_dist_probs[rest_pull] * &rationals[pull - rest_pull]);
        }

        if terms.is_empty() {
            rationals.push(Rational::ZERO);
            continue;
        }

        let mut common_den = Natural::ONE;
        for term in &terms {
            common_den = common_den.lcm(term.denominator_ref().clone());
        }

        let mut sum_num = Natural::ZERO;
        for term in &terms {
            let factor = &common_den / term.denominator_ref();
            sum_num += term.numerator_ref() * factor;
        }

        let result_den = common_den * Natural::from(2u32);
        rationals.push(Rational::from_naturals(sum_num, result_den));
    }

    *dist = Distribution::from_rationals(rationals);

    let mut dist = dist.slice(0..size);
    dist.reduce();

    dist
}

fn target_character_dist_with_pulls(pulls: usize, size: usize) -> Distribution {
    let first_character = character_dist_probs_with_pulls(pulls);
    (&first_character * &target_character_dist(size) + &first_character) * Rational::ONE_HALF
}

fn consider_spark(distribution: Distribution, pulls: usize) -> Distribution {
    if pulls >= 120 {
        return distribution;
    }

    let spark_index = 120 - pulls;
    let mut dist = distribution.clone();
    dist.resize(spark_index + 1);
    dist.set_numerator_at(spark_index, Natural::ZERO);

    let numerator_sum: Natural = dist.get_numerators().iter().sum();
    dist.set_numerator_at(spark_index, dist.get_denominator() - numerator_sum);

    dist
}

fn multi_character_distributions(
    first_character_dist: &Distribution,
    character_target_count: usize,
    size: usize,
) -> Vec<Distribution> {
    let mut distributions = Vec::with_capacity(character_target_count);
    distributions.push(first_character_dist.clone());

    let p_dist = character_dist();
    let p_probs = p_dist.get_rationals();

    let mut dp_table: Vec<Vec<Rational>> = vec![vec![Rational::ZERO; size]; character_target_count];

    let first_rationals = first_character_dist.get_rationals();
    for (idx, val) in first_rationals.into_iter().enumerate() {
        if idx < size {
            dp_table[0][idx] = val;
        }
    }

    for k in 1..character_target_count {
        let target_size = size - 240 * (k - 1);

        for n in 1..target_size {
            let mut terms = Vec::with_capacity(160);
            for r in 1..n.min(p_probs.len()) {
                let p_r = &p_probs[r];
                let val_prev = &dp_table[k - 1][n - r];
                if val_prev != &Rational::ZERO {
                    terms.push(p_r * val_prev);
                }
                let val_curr = &dp_table[k][n - r];
                if val_curr != &Rational::ZERO {
                    terms.push(p_r * val_curr);
                }
            }

            if terms.is_empty() {
                dp_table[k][n] = Rational::ZERO;
                continue;
            }

            let mut common_den = Natural::ONE;
            for term in &terms {
                common_den = common_den.lcm(term.denominator_ref().clone());
            }

            let mut sum_num = Natural::ZERO;
            for term in &terms {
                let factor = &common_den / term.denominator_ref();
                sum_num += term.numerator_ref() * factor;
            }

            let result_den = common_den * Natural::from(2u32);
            dp_table[k][n] = Rational::from_naturals(sum_num, result_den);
        }

        let rationals = dp_table[k][0..target_size].to_vec();
        let mut d = Distribution::from_rationals(rationals);
        d.reduce();
        distributions.push(d);
    }

    distributions
}
