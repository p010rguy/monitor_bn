pub type DynError = Box<dyn std::error::Error + Send + Sync>;
pub type DynResult<T> = Result<T, DynError>;

pub mod api;
pub mod monitor;
pub mod telegram;
