use api_types::requests::{RulesBody, SelectorBody, StationRequest};
use domain::station::StationRules;

fn rules() -> RulesBody {
    serde_json::from_str(
        r#"{"playFrom":[{"kind":"artist","value":"R.E.M."},{"kind":"playlist","value":"p1"}],
            "firstYear":1990,"lastYear":1999,"genres":["Rock"],
            "neverPlay":[{"kind":"genre","value":"Score"}],
            "artistRestMinutes":60,"songRestMinutes":1440,"chartPeak":40,"chartFrom":"1998-06","chartTo":"1998-08"}"#,
    )
    .unwrap()
}

#[test]
fn rules_survive_a_round_trip() {
    let parsed = StationRules::try_from(rules()).unwrap();
    assert_eq!(RulesBody::from(&parsed), rules());
}

#[test]
fn an_open_ended_year_range_stays_open_ended() {
    for (first_year, last_year) in [(Some(1990), None), (None, Some(1999)), (None, None)] {
        let open = RulesBody {
            first_year,
            last_year,
            ..rules()
        };
        let parsed = StationRules::try_from(open.clone()).unwrap();
        assert_eq!(RulesBody::from(&parsed), open);
    }
}

#[test]
fn nonsense_is_refused() {
    let backwards = RulesBody {
        first_year: Some(2000),
        ..rules()
    };
    assert!(StationRules::try_from(backwards).is_err());
    let endless = RulesBody {
        song_rest_minutes: u32::MAX,
        ..rules()
    };
    assert!(StationRules::try_from(endless).is_err());
    let undecided = RulesBody {
        chart_peak: None,
        ..rules()
    };
    assert!(StationRules::try_from(undecided).is_err());
    let genre_source = RulesBody {
        play_from: vec![SelectorBody::Genre("Rock".into())],
        ..rules()
    };
    assert!(StationRules::try_from(genre_source).is_err());
    let nameless = StationRequest {
        name: " ".into(),
        colour: "red".into(),
        rules: rules(),
    };
    assert!(nameless.into_draft().is_err());
}
