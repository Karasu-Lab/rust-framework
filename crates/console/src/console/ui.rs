#[cfg_attr(
    all(feature = "interactive", not(target_arch = "wasm32")),
    path = "ui/interactive.rs"
)]
#[cfg_attr(any(not(feature = "interactive"), target_arch = "wasm32"), path = "ui/headless.rs")]
mod implementation;

pub use implementation::*;
