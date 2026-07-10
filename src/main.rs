fn main() {
    let thresholds = vec![
        gacha::Threshold::const_from(25, 100),
        gacha::Threshold::const_from(50, 100),
        gacha::Threshold::const_from(75, 100),
        gacha::Threshold::const_from(80, 100),
        gacha::Threshold::const_from(90, 100),
        gacha::Threshold::const_from(95, 100),
        gacha::Threshold::const_from(99, 100),
        gacha::Threshold::const_from(100, 100),
    ];
    
    // let info = gacha::ArknightsEndfieldGachaInfo {
    //     character_target_count: 5,
    //     pity_count_current_pool: 0,
    //     pity_count_last_character: 0,
    // }; 

    // compute_arknights_endfield(info, thresholds.clone()); // warm up to 960 pulls (1024)
    
    let info = gacha::ArknightsEndfieldGachaInfo {
        character_target_count: 6,
        pity_count_current_pool: 0,
        pity_count_last_character: 0,
    };

    let result = gacha::compute_arknights_endfield(info, thresholds); // use 1200 pulls, under 1.25 * 1024

    // let info = gacha::WutheringWavesGachaInfo {
    //     character_target_count: 5,
    //     character_pity_count: 0,
    //     is_character_guaranteed: false,
    //     weapon_target_count: 5,
    //     weapon_pity_count: 0
    // };

    // let result = gacha::compute_wuthering_waves(info, thresholds);

    let cumulative_dist = result.cumulative_distribution;
    let threshold_indexes = result.threshold_indexes;

    for index in threshold_indexes {
        println!("Threshold reached at index: {:4}, cumulative probability: {:6.2}%", index, cumulative_dist[index] * 100.0);
    }

    print!("Expected number of pulls: {:.2}", result.expected_value);

    // for (pmf, cdf) in result.distribution.iter().zip(cumulative_dist.iter()) {
    //     println!("{:6.4}%\t{:6.4}%", pmf * 100.0, cdf * 100.0);
    // }
}
