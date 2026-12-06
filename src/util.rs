use std::ffi::OsStr;
use std::fmt::{Display, Write};
use std::path::Path;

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

/// Formats `count` and `total_count` separated by `"/"`, or returns
/// just `total_count` if they are equal.
pub fn format_out_of<C, T>(count: C, total_count: T) -> String
where
    C: Display + PrimInt,
    T: Display + PrimInt,
{
    format_out_of_with_sep(count, total_count, "/")
}

/// Formats `count` and `total_count` separated by `separator`, or returns
/// just `total_count` if they are equal.
pub fn format_out_of_with_sep<C, T>(count: C, total_count: T, separator: &str) -> String
where
    C: Display + PrimInt,
    T: Display + PrimInt,
{
    if is_integral_eq(count, total_count) {
        return total_count.to_string();
    }

    let mut res = String::with_capacity(40 + separator.len());
    write!(&mut res, "{count}{separator}{total_count}").expect("formatting into a String failed");
    res
}

pub trait PathExt {
    /// Returns whether any candidate matches the final extension returned by [`Path::extension`].
    ///
    /// Candidates omit the leading dot. The comparison ignores ASCII letter case only.
    /// For example, `archive.tar.gz` matches `gz`. A trailing dot gives an empty
    /// extension, so `name.` matches `""`. A path without an extension returns `false`.
    fn is_ext_match<I, S>(&self, extensions: I) -> bool
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>;
}

impl PathExt for Path {
    fn is_ext_match<I, S>(&self, extensions: I) -> bool
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.extension().is_some_and(|ext| {
            extensions
                .into_iter()
                .any(|candidate| ext.eq_ignore_ascii_case(candidate.as_ref()))
        })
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

    #[test]
    fn test_format_out_of() {
        // Equal values are formatted once
        assert_eq!(format_out_of(0, 0), "0");
        assert_eq!(format_out_of(3, 3), "3");
        assert_eq!(format_out_of(42i16, 42u64), "42");
        assert_eq!(format_out_of(u128::MAX, u128::MAX), u128::MAX.to_string());

        // Different values and mixed integer types
        assert_eq!(format_out_of(3, 4), "3/4");
        assert_eq!(format_out_of(3i16, 4u64), "3/4");
        assert_eq!(format_out_of(-5i32, 10usize), "-5/10");

        // Custom separators
        assert_eq!(format_out_of_with_sep(10, 20, " of "), "10 of 20");
        assert_eq!(format_out_of_with_sep(20, 20, " of "), "20");
        assert_eq!(format_out_of_with_sep(1, 2, ""), "12");
        assert_eq!(
            format_out_of_with_sep(i128::MIN, u128::MAX, " of "),
            format!("{} of {}", i128::MIN, u128::MAX)
        );
    }

    mod path_ext {
        use super::*;

        #[test]
        fn is_ext_match() {
            let path1 = std::path::PathBuf::from("image.png");
            let path2 = Path::new("image.jpg");
            let path3 = Path::new("file.pdf");

            let extensions = ["png", "jpg"];
            assert!(path1.is_ext_match(extensions));
            assert!(path2.is_ext_match(extensions.iter()));
            assert!(!path3.is_ext_match(extensions.into_iter()));

            let extensions = vec!["png".to_owned(), "jpg".to_owned()];
            assert!(path1.is_ext_match(&extensions));
            assert!(path2.is_ext_match(&extensions));
            assert!(!path3.is_ext_match(extensions));
        }

        #[test]
        fn is_ext_match_icase() {
            let path = Path::new("IMAGE.JPG");
            assert!(path.is_ext_match(["png", "jpg", "jpeg"]));
        }

        #[test]
        fn is_ext_match_preserves_non_ascii_case() {
            let path = Path::new("file.Я");
            assert!(path.is_ext_match(["Я"]));
            assert!(!path.is_ext_match(["я"]));
        }

        #[test]
        fn is_ext_match_final_extension() {
            let path = Path::new("archive.tar.gz");
            assert!(path.is_ext_match(["gz"]));
            assert!(!path.is_ext_match(["tar.gz", ".gz"]));
        }

        #[test]
        fn is_ext_match_empty_extension() {
            assert!(Path::new("name.").is_ext_match([""]));
            assert!(!Path::new("name").is_ext_match([""]));
        }

        #[test]
        fn is_ext_match_no_extension() {
            let path = Path::new("README");
            assert!(!path.is_ext_match(["md", "txt"]));

            let path = Path::new(".gitignore");
            assert!(!path.is_ext_match(["gitignore"]));
        }

        #[test]
        fn is_ext_match_empty_extensions_list() {
            let path = Path::new("file.txt");
            let empty_list: [&str; 0] = [];
            assert!(!path.is_ext_match(empty_list));
        }
    }
}
