use mdd_api::{
    helper::country_code::{CountryRegionCode, get_country_code},
    mdd::{country::CountryStats, species::SpeciesData, usa::UsaStats},
};

#[test]
fn canonical_names_round_trip() {
    let registry = CountryRegionCode::new();
    for code in registry.region_to_code.values() {
        let name = registry.get_region(code).unwrap();
        assert_eq!(registry.get_code(name), Some(code));
    }
    for (alias, code, name) in [
        ("Galapagos", "EC-GAL", "Galápagos Islands"),
        ("Reunion", "RE", "Réunion"),
        ("Cocos (Keeling) Islands", "COC", "Cocos Islands"),
        ("Wallis & Futuna", "WF", "Wallis and Futuna"),
        ("United States of America", "US", "United States"),
        (
            "South Georgia & the South Sandwich Islands",
            "GS",
            "South Georgia and the South Sandwich Islands",
        ),
    ] {
        assert_eq!(get_country_code(alias), code);
        assert_eq!(registry.get_region(code).unwrap(), name);
    }
    assert_eq!(registry.get_region("CC"), registry.get_region("COC"));
    assert_eq!(registry.get_region("REU"), registry.get_region("RE"));
    assert_eq!(get_country_code("Georgia"), "GE");
    assert_eq!(get_country_code("Hawaii"), "US");
    assert_eq!(get_country_code("District of Columbia"), "US");
    assert_eq!(get_country_code("Puerto Rico"), "PR");
}

#[test]
fn aggregate_each_species_once_per_region() {
    let mut stats = CountryStats::new();
    stats.parse_country_data(&[SpeciesData {
        id: 7,
        country_distribution: "India|Andaman and Nicobar Islands|Galapagos?|Galápagos Islands|Reunion|Réunion?|Cocos Islands?".into(),
        ..Default::default()
    }]);
    assert_eq!(stats.total_countries, 5);
    for code in ["IN", "IN-ANI", "EC-GAL", "RE"] {
        assert_eq!(stats.get_species_list_by_country(code), ["7"]);
        assert_eq!(stats.country_data[code].total_living_species, 1);
    }
    assert_eq!(stats.country_data["RE"].name, "Réunion");
    assert_eq!(stats.get_species_list_by_country("CC"), ["7?"]);
    assert_eq!(stats.species_ids("COC").collect::<Vec<_>>(), [7]);
}

#[test]
fn state_lists_include_extinct_and_predicted_records() {
    let species = SpeciesData {
        id: 11,
        extinct: 1,
        country_distribution: "United States?".into(),
        subregion_distribution: "USA(AK?)".into(),
        ..Default::default()
    };
    let mut stats = CountryStats::new();
    stats.parse_country_data(std::slice::from_ref(&species));
    assert_eq!(stats.species_ids("US").collect::<Vec<_>>(), [11]);
    let mut usa = UsaStats::new();
    usa.from_country_data(&[&species]);
    assert_eq!(usa.state_data["AK"].total_extinct_species, 1);
    assert_eq!(usa.state_data["AK"].species_list, ["11?"]);
}
