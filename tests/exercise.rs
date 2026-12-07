use pest_control::catch;

#[test]
fn catches_an_ant() {
    assert_eq!(catch("ant"), Ok(true));
}

#[test]
fn leaves_a_bee() {
    assert_eq!(catch("bee"), Ok(false));
}

#[test]
fn reports_invalid_input() {
    for input in ["ants", "fireant", "bees", "wasp", ""] {
        assert!(catch(input).is_err(), "{input:?}");
    }
}
