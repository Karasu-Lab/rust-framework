#[cfg_attr(
    all(feature = "file-logging", not(target_arch = "wasm32")),
    path = "sink/appender.rs"
)]
#[cfg_attr(
    any(not(feature = "file-logging"), target_arch = "wasm32"),
    path = "sink/headless.rs"
)]
mod implementation;

pub(super) use implementation::*;
