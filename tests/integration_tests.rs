#[cfg(feature = "preset")]
#[test]
fn test_to_test() {
    assert_eq!(ci_cd::to_test(), 0);
}

#[cfg(feature = "ascii")]
#[test]
fn only_the_first_byte_selects_the_value() {
    assert_eq!(ci_cd::test_input(b"10"), 42);
    assert_eq!(ci_cd::test_input(b"01"), 0);
}

#[test]
fn test_value_branches() {
    assert_eq!(ci_cd::test_value(false), 0);
    assert_eq!(ci_cd::test_value(true), 42);
}
