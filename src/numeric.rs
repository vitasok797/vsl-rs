use num_traits::PrimInt;

/// Compares two primitive integers of potentially different types for mathematical equality.
pub fn is_integral_eq<I1, I2>(i1: I1, i2: I2) -> bool
where
    I1: PrimInt,
    I2: PrimInt,
{
    match (i1.to_i128(), i2.to_i128()) {
        (Some(lhs), Some(rhs)) => lhs == rhs,
        // Values above i128::MAX can still be compared as u128.
        (None, None) => {
            matches!((i1.to_u128(), i2.to_u128()), (Some(lhs), Some(rhs)) if lhs == rhs)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_integral_eq() {
        // Same types
        assert!(is_integral_eq(0, 0));
        assert!(is_integral_eq(-42, -42));
        assert!(!is_integral_eq(10, 20));

        // Mixed signed and unsigned types
        assert!(is_integral_eq(0u8, 0i64));
        assert!(is_integral_eq(42u16, 42usize));
        assert!(!is_integral_eq(-1i32, 1u32));
        assert!(!is_integral_eq(-1i8, u8::MAX));

        // 64-bit boundary values
        assert!(is_integral_eq(i64::MIN, i64::MIN));
        assert!(is_integral_eq(u64::MAX, u64::MAX));
        assert!(!is_integral_eq(i64::MIN, u64::MAX));

        // 128-bit boundary values
        let above_signed_max = 1u128 << 127;
        assert!(is_integral_eq(i128::MIN, i128::MIN));
        assert!(is_integral_eq(i128::MAX, above_signed_max - 1));
        assert!(!is_integral_eq(i128::MAX, above_signed_max));
        assert!(!is_integral_eq(above_signed_max, i128::MIN));
        assert!(is_integral_eq(u128::MAX, u128::MAX));
        assert!(!is_integral_eq(u128::MAX, u128::MAX - 1));
    }
}
