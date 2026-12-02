use std::sync::Arc;

use super::Application;
use crate::runtime::Runtime;
use laravel_core::runtime::workers::{Invocation, scope};

impl Application {
    pub(crate) async fn run_command(
        &self,
        _: std::ffi::OsString,
        _: Vec<std::ffi::OsString>,
        console: &mut crate::console::Console,
    ) -> u8 {
        console.error("console commands aren't supported on Workers");
        1
    }

    #[doc(hidden)]
    pub fn __of_command() -> Self {
        panic!("console commands aren't supported on Workers")
    }

    /// Handle one Workers fetch invocation through the standard HTTP kernel.
    /// Bindings and background work belong to this invocation, even when requests overlap.
    ///
    /// # Errors
    /// Returns an error when booting fails or the application didn't select Workers.
    pub async fn fetch(
        &self,
        request: worker::HttpRequest,
        env: worker::Env,
        context: worker::Context,
    ) -> worker::Result<http::Response<axum::body::Body>> {
        if self.runtime != Runtime::Workers {
            return Err(worker::Error::RustError(
                "select runtime::Workers before handling fetch".into(),
            ));
        }
        scope(Arc::new(Invocation { env, context }), async {
            self.boot()
                .await
                .map_err(|error| worker::Error::RustError(error.to_string()))?;
            self.check_auth_pages()
                .map_err(|error| worker::Error::RustError(error.to_string()))?;
            let request = request.map(axum::body::Body::new);
            let response = tower::ServiceExt::oneshot(self.router.clone(), request).await;
            Ok(response.unwrap_or_else(|never| match never {}))
        })
        .await
    }
}
