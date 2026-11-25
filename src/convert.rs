pub mod checked {
    use num_traits::{NumCast, Zero};

    /// Converts a value of type `T` to `Self` if its numeric value can be
    /// represented exactly.
    ///
    /// [`checked_from`](Self::checked_from) returns `Some` with the exact result
    /// or `None` if the conversion would lose precision or exceed the target
    /// type's range.
    ///
    /// Floating-point inputs must be finite whole numbers to convert to integers.
    /// Both `0.0` and `-0.0` convert to integer zero.
    pub trait CheckedFrom<T>: Sized {
        fn checked_from(val: T) -> Option<Self>;
    }

    macro_rules! impl_int_checked_from_float {
        ($source:ty => $($target:ty),*) => {$(
            impl CheckedFrom<$source> for $target {
                #[inline]
                fn checked_from(val: $source) -> Option<Self> {
                    #[allow(clippy::float_cmp)]
                    if val.fract() == <$source>::zero() {
                        <$target as NumCast>::from(val)
                    } else {
                        None
                    }
                }
            }
        )*}
    }

    macro_rules! impl_float_checked_from_int {
        ($source:ty => $($target:ty),*) => {$(
            impl CheckedFrom<$source> for $target {
                #[inline]
                fn checked_from(val: $source) -> Option<Self> {
                    let res = <$target as NumCast>::from(val)?;
                    if <$source as NumCast>::from(res) == Some(val) {
                        Some(res)
                    } else {
                        None
                    }
                }
            }
        )*}
    }

    impl_int_checked_from_float!(f32 => i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
    impl_int_checked_from_float!(f64 => i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

    impl_float_checked_from_int!(i8 => f32, f64);
    impl_float_checked_from_int!(i16 => f32, f64);
    impl_float_checked_from_int!(i32 => f32, f64);
    impl_float_checked_from_int!(i64 => f32, f64);
    impl_float_checked_from_int!(i128 => f32, f64);
    impl_float_checked_from_int!(isize => f32, f64);
    impl_float_checked_from_int!(u8 => f32, f64);
    impl_float_checked_from_int!(u16 => f32, f64);
    impl_float_checked_from_int!(u32 => f32, f64);
    impl_float_checked_from_int!(u64 => f32, f64);
    impl_float_checked_from_int!(u128 => f32, f64);
    impl_float_checked_from_int!(usize => f32, f64);

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        #[allow(
            clippy::as_conversions,
            clippy::cast_precision_loss,
            clippy::unreadable_literal
        )]
        fn int_checked_from_float() {
            assert_eq!(usize::checked_from(0.0f64), Some(0usize));
            assert_eq!(i32::checked_from(-2.0f32), Some(-2i32));

            assert_eq!(i64::checked_from(i64::MIN as f64), Some(i64::MIN));

            let invalid_values_for_i64 = [
                0.5,
                f64::EPSILON,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
                // Out-of-bounds values for i64
                9223372036854775808.0, // 2^63 (saturating cast trap; exceeds i64::MAX by 1)
                -9223372036854777856.0, // Next representable f64 below i64::MIN
            ];
            for val in invalid_values_for_i64 {
                assert_eq!(i64::checked_from(val), None);
            }

            assert_eq!(i8::checked_from(127.0f32), Some(i8::MAX));
            assert_eq!(i8::checked_from(128.0f32), None);

            assert_eq!(u32::checked_from(-1.0f64), None);
            assert_eq!(u32::checked_from(-0.5f64), None);
        }

        #[test]
        #[allow(
            clippy::as_conversions,
            clippy::cast_precision_loss,
            clippy::unreadable_literal
        )]
        fn float_checked_from_int() {
            const MAX_F64_INT_MANTISSA: i64 = 9007199254740992; // 2^53

            assert_eq!(f64::checked_from(0usize), Some(0.0f64));
            assert_eq!(f32::checked_from(-2i32), Some(-2.0f32));

            // Valid exact integers at the 53-bit significand limit (±2^53)
            assert_eq!(
                f64::checked_from(MAX_F64_INT_MANTISSA),
                Some(MAX_F64_INT_MANTISSA as f64)
            );
            assert_eq!(
                f64::checked_from(-MAX_F64_INT_MANTISSA),
                Some(-MAX_F64_INT_MANTISSA as f64)
            );

            // The next exactly representable integer above 2^53
            assert_eq!(
                f64::checked_from(MAX_F64_INT_MANTISSA + 2),
                Some((MAX_F64_INT_MANTISSA + 2) as f64)
            );
            assert_eq!(f64::checked_from(i64::MIN), Some(i64::MIN as f64));

            let invalid_values_for_f64 = [
                // First integers beyond the 53-bit significand precision limit (±2^53)
                MAX_F64_INT_MANTISSA + 1,
                -MAX_F64_INT_MANTISSA - 1,
                // Rounds up to 2^63, which a saturating cast would map back to i64::MAX
                i64::MAX,
            ];
            for val in invalid_values_for_f64 {
                assert_eq!(f64::checked_from(val), None);
            }

            assert_eq!(f64::checked_from(u64::MAX), None);
        }

        #[test]
        fn i32_to_f32_at_precision_boundary() {
            const F32_PRECISION_BOUNDARY: i32 = 1 << 24;

            assert_eq!(
                f32::checked_from(F32_PRECISION_BOUNDARY),
                Some(16_777_216.0)
            );
            assert_eq!(f32::checked_from(F32_PRECISION_BOUNDARY + 1), None);
            assert_eq!(
                f32::checked_from(F32_PRECISION_BOUNDARY + 2),
                Some(16_777_218.0)
            );
        }

        #[test]
        fn f32_u128_at_finite_limit() {
            // The integer value of f32::MAX is 2^128 - 2^104
            const F32_MAX_AS_U128: u128 = ((1u128 << 24) - 1) << 104;

            assert_eq!(u128::checked_from(f32::MAX), Some(F32_MAX_AS_U128));
            assert_eq!(f32::checked_from(F32_MAX_AS_U128), Some(f32::MAX));
            assert_eq!(f32::checked_from(u128::MAX), None);
        }
    }
}
