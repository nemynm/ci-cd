#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
libfuzzer_sys::fuzz_target!(|data: &[u8]| check(data));

fn check(data: &[u8]) {
    let enabled = data.starts_with(b"1");
    let expected = 42 * u8::from(enabled);
    assert_eq!(ci_cd::test_input(data), expected);
    assert_eq!(ci_cd::test_value(enabled), expected);
    assert_eq!(ci_cd::to_test(), 0);
}

#[test]
fn accepts_empty_input() {
    check(&[]);
}
