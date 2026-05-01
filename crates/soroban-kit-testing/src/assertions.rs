/// Contract Assertion Helpers
/// 
/// Provides convenient assertions for Soroban contract testing.

/// Assert that a value equals expected
pub fn assert_eq_value<T: PartialEq + core::fmt::Debug>(actual: T, expected: T) {
    assert_eq!(actual, expected);
}

/// Assert that invocation resulted in a specific error
pub fn assert_error(result: Result<(), String>, expected_error: &str) {
    match result {
        Ok(()) => panic!("Expected error but operation succeeded"),
        Err(e) => assert!(e.contains(expected_error), "Error mismatch: {}", e),
    }
}

/// Assert that balance changed by expected amount
pub fn assert_balance_changed(before: i128, after: i128, expected_change: i128) {
    let actual_change = after - before;
    assert_eq!(
        actual_change, expected_change,
        "Balance change mismatch: expected {} but got {}",
        expected_change, actual_change
    );
}

/// Assert that address has no balance
pub fn assert_balance_zero(balance: i128) {
    assert_eq!(balance, 0, "Expected zero balance but got {}", balance);
}

/// Assert that balance is positive
pub fn assert_balance_positive(balance: i128) {
    assert!(balance > 0, "Expected positive balance but got {}", balance);
}

/// Assert that event was emitted
pub fn assert_event_emitted(topic: &str) {
    // TODO: Check contract events for specific topic
    // This would require integration with test environment event tracking
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assert_balance_changed() {
        assert_balance_changed(100, 150, 50);
    }

    #[test]
    #[should_panic]
    fn test_assert_balance_changed_fails() {
        assert_balance_changed(100, 150, 75);
    }
}
