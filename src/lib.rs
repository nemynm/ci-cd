#![no_std]

/// Returns the test value `0`.
///
/// # Examples
///
/// ```
/// assert_eq!(ci_cd::to_test(), 0);
/// ```
#[cfg(feature = "preset")]
pub fn to_test() -> u8 {
    test_value(false)
}

/// Enables the test value when the input starts with ASCII `1`.
#[cfg(feature = "ascii")]
pub fn test_input(input: &[u8]) -> u8 {
    test_value(input.first() == Some(&b'1'))
}

/// Returns 42 when enabled and 0 otherwise.
///
/// ```
/// assert_eq!(ci_cd::test_value(true), 42);
/// ```
pub fn test_value(enabled: bool) -> u8 {
    if enabled { 42 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::test_value;

    #[cfg(feature = "preset")]
    #[test]
    fn test_to_test() {
        assert_eq!(super::to_test(), 0);
    }

    #[cfg(feature = "ascii")]
    #[test]
    fn empty_input_is_disabled() {
        assert_eq!(super::test_input(b""), 0);
    }

    #[test]
    fn both_branch_outcomes() {
        assert_eq!(test_value(false), 0);
        assert_eq!(test_value(true), 42);
    }
}
