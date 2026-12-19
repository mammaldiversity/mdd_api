use mdd_api::{
    helper::country_code::{CountryRegionCode, get_country_code, is_known_country_region},
    mdd::{country::CountryStats, species::SpeciesData},
};

#[test]
fn outlying_regions_round_trip_and_remain_distinct() {
    let codes = CountryRegionCode::new();
    let units = [
        ("SBA", "Akrotiri and Dhekelia"),
        ("AD", "Andorra"),
        ("GI", "Gibraltar"),
        ("GG", "Guernsey"),
        ("IM", "Isle of Man"),
        ("JE", "Jersey"),
        ("MC", "Monaco"),
        ("SM", "San Marino"),
        ("VA", "Vatican City"),
        ("ACI", "Ashmore and Cartier Islands"),
        ("UM-81", "Baker Island"),
        ("IO", "Chagos Archipelago"),
        ("CP", "Clipperton Island"),
        ("CSI", "Coral Sea Islands"),
        ("HM", "Heard Island and McDonald Islands"),
        ("UM-84", "Howland Island"),
        ("NO-22", "Jan Mayen"),
        ("UM-86", "Jarvis Island"),
        ("UM-67", "Johnston Atoll"),
        ("UM-89", "Kingman Reef"),
        ("UM-71", "Midway Atoll"),
        ("UM-76", "Navassa Island"),
        ("UM-95", "Palmyra Atoll"),
        ("PM", "Saint Pierre and Miquelon"),
        ("NO-21", "Svalbard"),
        ("TA", "Tristan da Cunha"),
        ("UM-79", "Wake Island"),
    ];
    for (code, name) in units {
        assert!(is_known_country_region(name));
        assert_eq!(get_country_code(name), code);
        assert_eq!(codes.get_code(name).unwrap(), code);
        assert_eq!(codes.get_region(code).unwrap(), name);
    }
    assert_eq!(get_country_code("Holy See"), "VA");
    assert_eq!(get_country_code("British Indian Ocean Territory"), "IO");
    assert_eq!(
        get_country_code("United States Minor Outlying Islands"),
        "UM"
    );
    assert_eq!(get_country_code("Svalbard and Jan Mayen"), "SJ");
    assert_eq!(codes.get_region("SH").unwrap(), "Saint Helena");
    assert_eq!(codes.get_region("AC").unwrap(), "Ascension");
}

#[test]
fn stats_include_only_listed_regions_and_preserve_predictions() {
    let mut stats = CountryStats::new();
    stats.parse_country_data(&[SpeciesData {
        id: 1,
        country_distribution: "Navassa Island|Jan Mayen?|Tristan da Cunha|Coral Sea Islands".into(),
        ..Default::default()
    }]);
    assert_eq!(stats.total_countries, 4);
    for code in ["UM-76", "CSI", "TA"] {
        assert_eq!(stats.get_species_list_by_country(code), ["1"]);
    }
    assert_eq!(stats.get_species_list_by_country("NO-22"), ["1?"]);
    for code in ["US", "UM", "NO", "SJ", "SH", "AU", "UM-79"] {
        assert!(!stats.country_data.contains_key(code));
    }
}
