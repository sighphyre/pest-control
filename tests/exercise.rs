use pest_control::parse;

#[test]
fn recognizes_ant() {
    assert!(parse("ant").is_ok());
}

#[test]
fn rejects_other_input() {
    for input in ["fireant", "ants", "bees", "", "ant ", "Ant"] {
        assert!(parse(input).is_err(), "{input:?}");
    }
}
