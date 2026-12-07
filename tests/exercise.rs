use pest_control::{Context, scorer};

#[test]
fn applies_all_context_combinations_to_one_scorer() {
    let calculate = scorer("ant, wasp, bee").unwrap();

    for (area, is_holiday, expected) in [
        ("ZAF", false, 3),
        ("USA", false, 6),
        ("ZAF", true, 6),
        ("USA", true, 12),
    ] {
        assert_eq!(calculate(&Context { area, is_holiday }), expected);
    }
}

#[test]
fn rejects_invalid_input_before_returning_a_scorer() {
    for input in ["ant, moth", "ant,", ""] {
        assert!(scorer(input).is_err(), "{input:?}");
    }
}
