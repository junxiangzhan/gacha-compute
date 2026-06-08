use std::sync::{Mutex, OnceLock};

use malachite::{
    Natural, Rational,
    base::num::{
        arithmetic::traits::Lcm,
        basic::traits::{One, OneHalf, Two, Zero},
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
    let mut distributions = Vec::with_capacity(character_target_count);
    distributions.push(first_character_dist);

    let mut target_character_dist = target_character_dist;

    for i in 0..character_target_count - 1 {
        let target_size = first_character_dist_size - 240 * i;
        let mut last_character_dist = distributions[i].clone();

        target_character_dist.resize(target_size);
        last_character_dist.resize(target_size);

        let mut next_dist = &target_character_dist * &last_character_dist;
        next_dist.resize(target_size);

        distributions.push(next_dist);
    }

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

    if dist_len != 0 && dist_len + 20 >= size {
        target_character_dist_slow(&mut dist, size);
    } else {
        target_character_dist_fast(&mut dist, size);
    }

    let mut dist = dist.slice(0..size);
    dist.reduce();

    dist
}

fn target_character_dist_slow(dist: &mut Distribution, size: usize) {
    // around 3.6s for size = 1200

    // let mut dist = Vec::with_capacity(size);
    // dist.push(Rational::ZERO);

    let mut raitonals = dist.get_rationals();
    if raitonals.is_empty() {
        raitonals.push(Rational::ZERO);
    }

    let first_character_dist_probs = character_dist().get_rationals();

    for pull in dist.len()-1..size {
        let mut sum = if pull < first_character_dist_probs.len() {
            first_character_dist_probs[pull].clone()
        } else {
            Rational::ZERO
        };

        for rest_pull in 0..pull.min(first_character_dist_probs.len()) {
            // sum += &first_character_dist_probs[rest_pull] * &dist[pull - rest_pull];
            sum += &first_character_dist_probs[rest_pull] * &raitonals[pull - rest_pull];
        }

        raitonals.push(sum * Rational::ONE_HALF);
    }

    *dist = Distribution::from_rationals(raitonals);
}

fn target_character_dist_fast(dist: &mut Distribution, size: usize) {
    // around 1.2s for size = 1200

    // result = (p / 2) / (1 - p / 2)
    let h = character_dist() / Natural::TWO;

    let q_inv = dist;
    q_inv.set_numerator_at(0, q_inv.get_denominator().clone());

    let mut current_size = q_inv.len();

    while current_size < size {
        let next_size = (current_size * 2).min(size);

        // q_inv := q_inv * (2 - q * q_inv)
        //        = q_inv + q_inv * (1 - q * q_inv)

        // 1 - q * q_inv = 1 - (1 - h) * q_inv
        //               = (h * q_inv) + 1 - q_inv

        let h_q_inv = &h * &*q_inv;
        
        let one_minus_q_q_inv_range = current_size..next_size.min(h_q_inv.len());
        let one_minus_q_q_inv = h_q_inv.into_slice(one_minus_q_q_inv_range);

        let mut q_inv_increase = &*q_inv * &one_minus_q_q_inv;
        q_inv_increase.resize(current_size);

        q_inv.extend(q_inv_increase);

        current_size = next_size;
    }

    // result = q_inv - 1
    // let dist = q_inv;
    let dist = q_inv;

    dist.set_numerator_at(0, Natural::ZERO);
    dist.reduce();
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
