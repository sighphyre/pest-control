use pest_control::scorer;

#[test]
fn returns_a_reusable_scorer() {
    let input = String::from("ant, wasp, bee");
    let calculate = scorer(&input).unwrap();
    drop(input);

    assert_eq!(calculate(), 3);
    assert_eq!(calculate(), 3);
}

#[test]
fn preserves_negative_scores() {
    assert_eq!(scorer("bee, bee").unwrap()(), -2);
}

#[test]
fn rejects_invalid_input_before_returning_a_scorer() {
    for input in ["ant, moth", "ant,", ""] {
        assert!(scorer(input).is_err(), "{input:?}");
    }
}
