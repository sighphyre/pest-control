use pest_control::{Context, scorer};

const NEUTRAL: Context<'static> = Context {
    area: "ZAF",
    is_holiday: false,
};

#[test]
fn multiplication_binds_more_tightly_than_addition() {
    let calculate = scorer("ant + cockroach * wasp").unwrap();
    assert_eq!(calculate(&NEUTRAL), 7);
}

#[test]
fn parentheses_override_precedence_and_can_nest() {
    let grouped = scorer("(ant + cockroach) * wasp").unwrap();
    let nested = scorer("((ant+cockroach)*wasp)+bee").unwrap();
    assert_eq!(grouped(&NEUTRAL), 9);
    assert_eq!(nested(&NEUTRAL), 8);
}

#[test]
fn applies_context_multipliers_once_to_each_final_score() {
    let plain = scorer("ant + cockroach * wasp").unwrap();
    let grouped = scorer("(ant + cockroach) * wasp").unwrap();

    for (area, is_holiday, expected_plain, expected_grouped) in [
        ("ZAF", false, 7, 9),
        ("USA", false, 14, 18),
        ("ZAF", true, 14, 18),
        ("USA", true, 28, 36),
    ] {
        let context = Context { area, is_holiday };
        assert_eq!(plain(&context), expected_plain);
        assert_eq!(grouped(&context), expected_grouped);
    }
}

#[test]
fn accepts_a_single_insect() {
    assert_eq!(scorer("bee").unwrap()(&NEUTRAL), -1);
}

#[test]
fn rejects_invalid_expressions_before_returning_a_scorer() {
    for input in [
        "ant +",
        "* ant",
        "ant ** bee",
        "(ant + bee",
        "ant + bee)",
        "()",
        "ant + moth",
        "ants + bee",
        "ant, bee + wasp",
        "",
    ] {
        assert!(scorer(input).is_err(), "{input:?}");
    }
}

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
