//! Select the execution platform at the application entrypoint.
//!
//! Native is the default. Workers applications select [`Workers`] and pass each fetch
//! invocation's `Env` and `Context` to `Application::fetch`.

pub use laravel_core::runtime::{Native, Runtime, Workers};

/// The Workers SDK used by the framework, available on wasm targets.
#[cfg(target_arch = "wasm32")]
pub use worker;
