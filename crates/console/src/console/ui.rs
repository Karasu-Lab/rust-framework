#[cfg_attr(feature = "interactive", path = "ui/interactive.rs")]
#[cfg_attr(not(feature = "interactive"), path = "ui/headless.rs")]
mod implementation;

pub use implementation::*;
