use pest_control::score;

#[test]
fn scores_each_insect() {
    for (insect, points) in [("ant", 1), ("cockroach", 2), ("wasp", 3), ("bee", -1)] {
        assert_eq!(score(insect), Ok(points));
    }
}

#[test]
fn sums_the_entire_list() {
    assert_eq!(score("ant,cockroach,wasp,bee"), Ok(5));
    assert_eq!(score("  bee , ant 	"), Ok(0));
    assert_eq!(score("bee,bee"), Ok(-2));
}

#[test]
fn rejects_invalid_lists() {
    for input in [
        "ant, moth",
        "ant, bees",
        "ant,",
        ",bee",
        "ant,,bee",
        "ant bee",
        "",
    ] {
        assert!(score(input).is_err(), "{input:?}");
    }
}
