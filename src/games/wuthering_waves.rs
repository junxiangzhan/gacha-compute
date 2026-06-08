use std::sync::OnceLock;

use malachite::{Natural, Rational};

use serde::{Deserialize, Serialize};
use tsify::Tsify;

use super::utils::{dist_from, had_drawn};

use crate::commutative::{operate_all, power_decompose};
use crate::distribution::Distribution;

#[derive(Tsify, Serialize, Deserialize)]
#[tsify(into_wasm_abi, from_wasm_abi)]
#[serde(rename = "WutheringWavesGachaInfo")]
pub struct GachaInfo {
    #[serde(rename = "characterTargetCount")]
    pub character_target_count: usize,
    #[serde(rename = "characterPityCount")]
    pub character_pity_count: usize,
    #[serde(rename = "isCharacterGuaranteed")]
    pub is_character_guaranteed: bool,

    #[serde(rename = "weaponTargetCount")]
    pub weapon_target_count: usize,
    #[serde(rename = "weaponPityCount")]
    pub weapon_pity_count: usize,
}

pub fn compute(info: GachaInfo) -> Distribution {
    let operate = |a: Distribution, b: Distribution| a * b;
    let cost_evaluate = |dist: &Distribution| dist.len();

    let mut convolve_list: Vec<Distribution> = Vec::new();

    if info.character_target_count > 0 {
        let mut normal_character_dist = info.character_target_count - 1;

        match (info.character_pity_count, info.is_character_guaranteed) {
            (0, false) => normal_character_dist += 1,
            (0, true) => convolve_list.push(character_guaranteed_dist()),
            (pity, false) => convolve_list.push(character_dist_with_pulls(pity)),
            (pity, true) => convolve_list.push(character_guaranteed_dist_with_pulls(pity)),
        };

        if normal_character_dist > 0 {
            convolve_list.extend(power_decompose(
                character_dist(),
                normal_character_dist,
                operate,
            ));
        }
    }

    if info.weapon_target_count > 0 {
        let mut normal_weapon_dist_count = info.weapon_target_count - 1;

        match info.weapon_pity_count {
            0 => normal_weapon_dist_count += 1,
            pity => convolve_list.push(weapon_dist_with_pulls(pity)),
        };

        if normal_weapon_dist_count > 0 {
            convolve_list.extend(power_decompose(
                weapon_dist(),
                normal_weapon_dist_count,
                operate,
            ));
        }
    }

    if convolve_list.is_empty() {
        return Distribution::one();
    }

    operate_all(convolve_list, operate, cost_evaluate)
}

static FIVE_STAR_DISTRIBUTION: OnceLock<Distribution> = OnceLock::new();

fn five_star_distribution() -> Distribution {
    if let Some(dist) = FIVE_STAR_DISTRIBUTION.get() {
        return dist.clone();
    }

    let mut rationals = Vec::with_capacity(80);

    for pull in 0..80 {
        let numerator = match pull {
            0 => 0,
            1..=65 => 8,
            66..=70 => 8 + 40 * (pull - 65),
            71..=75 => 208 + 80 * (pull - 70),
            76..=78 => 608 + 100 * (pull - 75),
            79 => 1000,
            _ => unreachable!(),
        };

        rationals.push(Rational::const_from_unsigneds(numerator, 1000u64));
    }

    let dist = dist_from(rationals);
    FIVE_STAR_DISTRIBUTION.set(dist.clone()).ok();
    dist
}

fn character_guaranteed_dist() -> Distribution {
    five_star_distribution()
}

fn character_guaranteed_dist_with_pulls(pulls: usize) -> Distribution {
    had_drawn(pulls, &five_star_distribution())
}

static CHARACTER_DIST: OnceLock<Distribution> = OnceLock::new();

fn character_dist() -> Distribution {
    if let Some(dist) = CHARACTER_DIST.get() {
        return dist.clone();
    }

    let win = five_star_distribution();
    let lose = &win * &win;

    let dist = (win + lose) / Natural::const_from(2);
    CHARACTER_DIST.set(dist.clone()).ok();
    dist
}

fn character_dist_with_pulls(pulls: usize) -> Distribution {
    let win = had_drawn(pulls, &five_star_distribution());
    let lose = five_star_distribution() * &win;

    (win + lose) / Natural::const_from(2)
}

fn weapon_dist() -> Distribution {
    five_star_distribution()
}

fn weapon_dist_with_pulls(pulls: usize) -> Distribution {
    had_drawn(pulls, &five_star_distribution())
}
