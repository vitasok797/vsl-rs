pub mod prelude {
    pub use super::*;
}

pub use anyhow::Context;
pub use anyhow::anyhow as any_err;
pub use anyhow::bail as return_err;
pub use anyhow::ensure as assert_err;
pub use thiserror::Error;

pub type AnyError = anyhow::Error;
pub type AnyResult<T> = std::result::Result<T, AnyError>;

pub trait ResultContextExt<T, E> {
    fn context_err<F, E2>(self, op: F) -> Result<T, E2>
    where
        F: FnOnce(AnyError) -> E2,
        E: Into<AnyError>;
}

impl<T, E> ResultContextExt<T, E> for Result<T, E> {
    fn context_err<F, E2>(self, op: F) -> Result<T, E2>
    where
        F: FnOnce(AnyError) -> E2,
        E: Into<AnyError>,
    {
        self.map_err(|e| op(e.into()))
    }
}
