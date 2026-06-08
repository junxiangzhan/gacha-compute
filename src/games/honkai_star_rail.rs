use std::sync::OnceLock;

use malachite::{Natural, Rational};

use serde::{Deserialize, Serialize};
use tsify::Tsify;

use super::utils::{dist_from, had_drawn};

use crate::commutative::{operate_all, power_decompose};
use crate::distribution::Distribution;

#[derive(Tsify, Serialize, Deserialize)]
#[tsify(into_wasm_abi, from_wasm_abi)]
#[serde(rename = "HonkaiStarRailGachaInfo")]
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
    #[serde(rename = "isWeaponGuaranteed")]
    pub is_weapon_guaranteed: bool,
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

        match (info.weapon_pity_count, info.is_weapon_guaranteed) {
            (0, false) => normal_weapon_dist_count += 1,
            (0, true) => convolve_list.push(weapon_guaranteed_dist()),
            (pity, false) => convolve_list.push(weapon_dist_with_pulls(pity)),
            (pity, true) => convolve_list.push(weapon_guaranteed_dist_with_pulls(pity)),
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

static CHARACTER_GUARANTEED_DIST: OnceLock<Distribution> = OnceLock::new();

fn character_guaranteed_dist() -> Distribution {
    if let Some(dist) = CHARACTER_GUARANTEED_DIST.get() {
        return dist.clone();
    }

    let mut rationals = Vec::with_capacity(91);

    for pull in 0..91 {
        let numerator = match pull {
            0 => 0,
            1..=73 => 6,
            74..=89 => 6 + 60 * (pull - 73),
            90 => 1000,
            _ => unreachable!(),
        };

        rationals.push(Rational::const_from_unsigneds(numerator, 1000u64));
    }

    let dist = dist_from(rationals);
    CHARACTER_GUARANTEED_DIST.set(dist.clone()).ok();
    dist
}

fn character_guaranteed_dist_with_pulls(pulls: usize) -> Distribution {
    had_drawn(pulls, &character_guaranteed_dist())
}

static CHARACTER_DIST_CELL: OnceLock<Distribution> = OnceLock::new();

fn character_dist() -> Distribution {
    if let Some(dist) = CHARACTER_DIST_CELL.get() {
        return dist.clone();
    }

    let win = character_guaranteed_dist();
    let lose = &win * &win;

    let dist =
        (win * Natural::const_from(9) + lose * Natural::const_from(7)) / Natural::const_from(16);
    CHARACTER_DIST_CELL.set(dist.clone()).ok();
    dist
}

fn character_dist_with_pulls(pulls: usize) -> Distribution {
    let win = had_drawn(pulls, &character_guaranteed_dist());
    let lose = character_guaranteed_dist() * &win;

    (win * Natural::const_from(9) + lose * Natural::const_from(7)) / Natural::const_from(16)
}

static WEAPON_GUARANTEED_DIST_CELL: OnceLock<Distribution> = OnceLock::new();

fn weapon_guaranteed_dist() -> Distribution {
    if let Some(dist) = WEAPON_GUARANTEED_DIST_CELL.get() {
        return dist.clone();
    }

    let mut rationals = Vec::with_capacity(81);

    for pull in 0..81 {
        let numerator = match pull {
            0 => 0,
            1..=65 => 8,
            66..=79 => 8 + 70 * (pull - 65),
            80 => 1000,
            _ => unreachable!(),
        };

        rationals.push(Rational::const_from_unsigneds(numerator, 1000u64));
    }

    let dist = dist_from(rationals);
    WEAPON_GUARANTEED_DIST_CELL.set(dist.clone()).ok();
    dist
}

fn weapon_guaranteed_dist_with_pulls(pulls: usize) -> Distribution {
    had_drawn(pulls, &weapon_guaranteed_dist())
}

static WEAPON_DIST_CELL: OnceLock<Distribution> = OnceLock::new();

fn weapon_dist() -> Distribution {
    if let Some(dist) = WEAPON_DIST_CELL.get() {
        return dist.clone();
    }

    let win = weapon_guaranteed_dist();
    let lose = &win * &win;

    let dist =
        (win * Natural::const_from(25) + lose * Natural::const_from(7)) / Natural::const_from(32);
    WEAPON_DIST_CELL.set(dist.clone()).ok();
    dist
}

fn weapon_dist_with_pulls(pulls: usize) -> Distribution {
    let win = had_drawn(pulls, &weapon_guaranteed_dist());
    let lose = weapon_guaranteed_dist() * &win;

    (win * Natural::const_from(25) + lose * Natural::const_from(7)) / Natural::const_from(32)
}
