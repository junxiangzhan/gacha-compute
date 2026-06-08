use serde::{Deserialize, Serialize};
use tsify::Tsify;

use malachite::{
    Rational,
    base::{
        num::conversion::traits::RoundingInto, 
        rounding_modes::RoundingMode
    },
};

use wasm_bindgen::prelude::wasm_bindgen;

mod commutative;
mod distribution;
mod games;

use distribution::Distribution;

#[derive(Tsify, Serialize, Deserialize)]
#[tsify(into_wasm_abi, from_wasm_abi)]
pub struct ComputeResult {
    #[serde(rename = "distribution")]
    pub distribution: Vec<f64>,
    #[serde(rename = "cumulativeDistribution")]
    pub cumulative_distribution: Vec<f64>,
    #[serde(rename = "thresholdIndexes")]
    pub threshold_indexes: Vec<usize>,
    #[serde(rename = "expectedValue")]
    pub expected_value: f64,
    #[serde(rename = "variance")]
    pub variance: f64,
}

#[derive(Tsify, Clone, Copy)]
#[tsify(into_wasm_abi, from_wasm_abi, type = "[number, number]")]
#[serde(rename = "Threshold")]
pub struct Threshold {
    pub numerator: u64,
    pub denominator: u64,
}

impl Threshold {
    pub const fn const_from(numerator: u64, denominator: u64) -> Self {
        Self {
            numerator,
            denominator,
        }
    }
}

impl Serialize for Threshold {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        (self.numerator, self.denominator).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Threshold {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let (numerator, denominator) = <(u64, u64)>::deserialize(deserializer)?;
        Ok(Self {
            numerator,
            denominator,
        })
    }
}

impl Into<Rational> for &Threshold {
    fn into(self) -> Rational {
        Rational::const_from_unsigneds(self.numerator, self.denominator)
    }
}

pub type WutheringWavesGachaInfo = games::wuthering_waves::GachaInfo;
pub type HonkaiStarRailGachaInfo = games::honkai_star_rail::GachaInfo;
pub type ArknightsEndfieldGachaInfo = games::arknights_endfield::GachaInfo;

#[wasm_bindgen(js_name = "computeWutheringWaves")]
pub fn compute_wuthering_waves(
    info: WutheringWavesGachaInfo,
    thresholds: Vec<Threshold>,
) -> ComputeResult {
    let dist = games::wuthering_waves::compute(info);
    get_result(dist, thresholds)
}

#[wasm_bindgen(js_name = "computeHonkaiStarRail")]
pub fn compute_honkai_star_rail(
    info: HonkaiStarRailGachaInfo,
    thresholds: Vec<Threshold>,
) -> ComputeResult {
    let dist = games::honkai_star_rail::compute(info);
    get_result(dist, thresholds)
}

#[wasm_bindgen(js_name = "computeArknightsEndfield")]
pub fn compute_arknights_endfield(
    info: ArknightsEndfieldGachaInfo,
    thresholds: Vec<Threshold>,
) -> ComputeResult {
    let dist = games::arknights_endfield::compute(info);
    get_result(dist, thresholds)
}

fn get_result(dist: Distribution, thresholds: Vec<Threshold>) -> ComputeResult {
    let cumulative_dist = dist.cumulatived();

    let distribution = dist.rounding_nearest_into();
    let cumulative_distribution = cumulative_dist.rounding_nearest_into();

    let mut cumulative_dist_iter = cumulative_dist
        .get_rationals()
        .into_iter()
        .enumerate()
        .peekable();
    let mut threshold_indexes = Vec::with_capacity(thresholds.len());

    let thresholds: Vec<Rational> = thresholds.iter().map(|t| t.into()).collect();

    for threshold in thresholds {
        while let Some((index, value)) = cumulative_dist_iter.peek() {
            if *value >= threshold {
                threshold_indexes.push(*index);
                break;
            }

            cumulative_dist_iter.next();
        }
    }

    let expected_value: f64 = dist.expected_value().rounding_into(RoundingMode::Nearest).0;
    let variance: f64 = dist.variance().rounding_into(RoundingMode::Nearest).0;

    ComputeResult {
        distribution,
        cumulative_distribution,
        threshold_indexes,
        expected_value,
        variance,
    }
}
