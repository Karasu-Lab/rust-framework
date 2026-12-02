# Native and Cloudflare Workers

The application definition is shared between entrypoints. Routes, middleware, service injection,
validation, events, views, and Inertia use their usual APIs. Choose the runtime on the builder;
omitting it keeps the native default. Build each entrypoint for its own target.

```rust,ignore
fn main() -> std::process::ExitCode {
    app::configure().runtime(laravel::runtime::Native).run()
}
```

For Workers, build a `cdylib` for `wasm32-unknown-unknown`. The framework re-exports its SDK at
`laravel::runtime::worker`; a direct `worker` dependency with its `http` feature also works.

```rust,ignore
use laravel::{config::Env, runtime::{Workers, worker}};

#[worker::event(fetch)]
async fn fetch(
    request: worker::HttpRequest,
    env: worker::Env,
    context: worker::Context,
) -> worker::Result<laravel::axum::http::Response<laravel::axum::body::Body>> {
    app::configure()
        .runtime(Workers)
        .replace_env(Env::from_workers(&env))
        .create()
        .fetch(request, env, context)
        .await
}
```

An application may also be cached within an isolate, as the test application does. Pass the
current `Env` and `Context` on every call to `fetch`. Request state and response bodies retain
their own execution context. Background events and `task::background` register their work with
that invocation's `waitUntil`, including when multiple requests overlap. Background work is
ephemeral; it is not a persistent queue.

The HTTP client selects native connections or Workers fetch automatically. It keeps its hooks,
fakes, response decoding, retries, streaming, and deadlines. Local file uploads through the client
fail explicitly on Workers. Native-only reqwest transport settings remain native-only.

Keep the normal `inertia` and `minijinja` features enabled. Embed the application's templates and
Vite manifest in the shared definition:

```rust,ignore
builder.with_views(|views, _| {
    views.directory(laravel::embed!("resources/views"))
        .vite_manifest(include_str!("../public/build/manifest.json"));
})
```

Build the frontend before compiling Rust. Serve the built assets through Workers static assets
or your asset host. The embedded manifest supplies Vite tags and Inertia's asset version without
runtime filesystem access. Packages can continue embedding namespaced templates normally.

Set `INERTIA_SSR=true` and `INERTIA_SSR_URL` to the external renderer's base URL. The Gateway posts
the normal Inertia page to `/render` and reads its `head` and `body`. Unreachable renderers, error
statuses, invalid JSON, and `null` responses fall back to client rendering. The native default
retains its existing Vite hot-file and local SSR bundle behavior.

Workers reads configuration bindings with `Env::from_workers`; it does not read `.env` or the
process environment. Explicit bindings override its defaults: cookie sessions, memory cache,
memory feature/workflow stores, synchronous jobs, and log mail delivery. Configure `APP_KEY` and
`APP_URL` for the deployment. The memory stores live only within an isolate.

TCP serving, operating-system commands, disk-backed uploads and sessions, local disks, and
Laravel Cloud Object Storage are unavailable on Workers. Database drivers, persistent queues,
Cron, and WebSockets are outside this runtime implementation. Use native builds for those
features. Native terminal and rotating-log dependencies are isolated from Workers builds.

The executable example and integration checks are in `tests/runtime-app`. From the repository root:

```sh
cargo test -p runtime-app --lib
cargo install worker-build --version 0.9.0 --locked --root target/worker-tools --target-dir target/worker-tools-build
npm ci --prefix tests/runtime-app
```

Then, from `tests/runtime-app`:

```sh
../../target/worker-tools/bin/worker-build --dev --no-opt
npm test
```

The integration check starts Native, Wrangler, and a local HTTP/SSR renderer. It uses a shared
Workers application, overlaps requests, and checks that each background event registers with the
correct invocation's `Context` and retains its own request values.
