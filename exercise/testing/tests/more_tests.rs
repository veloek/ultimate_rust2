use testing::{sploosh, splish};

// Test that `sploosh(splish(-1, 0), splish(1, 1), splish(3, 2))` returns the value `4`

#[test]
fn outside_test() {
    assert_eq!(sploosh(splish(-1, 0), splish(1, 1), splish(3, 2)), 4);
}
