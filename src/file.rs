use std::ffi::OsStr;
use std::path::Path;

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
