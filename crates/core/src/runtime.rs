//! Platform services used by the application and its request context.

use std::future::Future;
use std::time::Duration;

pub use web_time::Instant;

pub fn system_time() -> std::time::SystemTime {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
    }
    #[cfg(target_arch = "wasm32")]
    {
        std::time::UNIX_EPOCH + Duration::from_millis(worker::js_sys::Date::now() as u64)
    }
}

/// The runtime used by an application's entrypoint.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Runtime {
    /// A native process with a TCP server and Tokio executor.
    #[default]
    Native,
    /// A Cloudflare Workers fetch invocation.
    Workers,
}

/// Select the native runtime explicitly. It is also the default.
#[derive(Debug, Clone, Copy, Default)]
pub struct Native;

/// Select Cloudflare Workers. Pass each invocation's bindings and context to `Application::fetch`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Workers;

impl From<Native> for Runtime {
    fn from(_: Native) -> Self {
        Self::Native
    }
}

impl From<Workers> for Runtime {
    fn from(_: Workers) -> Self {
        Self::Workers
    }
}

/// Sleep using the platform's timer.
pub fn sleep(duration: Duration) -> impl Future<Output = ()> + Send + Sync {
    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::time::sleep(duration)
    }
    #[cfg(target_arch = "wasm32")]
    {
        worker::send::SendFuture::new(worker::Delay::from(duration))
    }
}

/// Run a future using the platform's deadline timer.
pub fn timeout<F: Future>(duration: Duration, future: F) -> impl Future<Output = Result<F::Output, Elapsed>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let future = tokio::time::timeout(duration, future);
        async move { future.await.map_err(|_| Elapsed) }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let timer = sleep(duration);
        async move {
            tokio::pin!(future);
            tokio::pin!(timer);
            match futures_util::future::select(future, timer).await {
                futures_util::future::Either::Left((value, _)) => Ok(value),
                futures_util::future::Either::Right(_) => Err(Elapsed),
            }
        }
    }
}

#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("the operation exceeded its deadline")]
pub struct Elapsed;

/// Spawn framework work that must finish independently of the caller waiting for it.
pub fn spawn<F>(future: F) -> futures_util::future::BoxFuture<'static, crate::Result<F::Output>>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    use futures_util::FutureExt as _;
    #[cfg(not(target_arch = "wasm32"))]
    {
        let task = tokio::spawn(future);
        async move { task.await.map_err(Into::into) }.boxed()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let Some(invocation) = workers::current() else {
            return async {
                Err(crate::error::fail(
                    "spawning framework work requires an active Workers fetch context",
                ))
            }
            .boxed();
        };
        let (send, receive) = tokio::sync::oneshot::channel();
        invocation
            .context
            .wait_until(workers::scope(invocation.clone(), async move {
                let result = future.await;
                let _ = send.send(result);
            }));
        async move {
            receive
                .await
                .map_err(|_| crate::error::fail("the Workers task ended before it returned a value"))
        }
        .boxed()
    }
}

#[cfg(target_arch = "wasm32")]
pub mod workers {
    use super::*;
    use std::sync::Arc;

    /// Owned by one fetch invocation; never installed in a process-wide global.
    #[derive(Debug)]
    pub struct Invocation {
        pub env: worker::Env,
        pub context: worker::Context,
    }

    tokio::task_local! {
        static CURRENT: Arc<Invocation>;
    }

    pub fn current() -> Option<Arc<Invocation>> {
        CURRENT.try_with(Arc::clone).ok()
    }

    pub async fn scope<F: Future>(invocation: Arc<Invocation>, future: F) -> F::Output {
        CURRENT.scope(invocation, future).await
    }

    pub async fn scope_optional<F: Future>(invocation: Option<Arc<Invocation>>, future: F) -> F::Output {
        match invocation {
            Some(invocation) => scope(invocation, future).await,
            None => future.await,
        }
    }

    pub fn sync_scope_optional<R>(invocation: Option<Arc<Invocation>>, callback: impl FnOnce() -> R) -> R {
        match invocation {
            Some(invocation) => CURRENT.sync_scope(invocation, callback),
            None => callback(),
        }
    }
}
