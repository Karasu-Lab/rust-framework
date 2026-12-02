pub mod app;

#[cfg(target_arch = "wasm32")]
#[worker::event(fetch)]
async fn fetch(
    request: worker::HttpRequest,
    env: worker::Env,
    context: worker::Context,
) -> worker::Result<laravel::axum::http::Response<laravel::axum::body::Body>> {
    static PANIC_HOOK: std::sync::Once = std::sync::Once::new();
    PANIC_HOOK.call_once(|| std::panic::set_hook(Box::new(|info| worker::console_error!("{info}"))));
    static APP: std::sync::OnceLock<laravel::Application> = std::sync::OnceLock::new();
    let app = APP.get_or_init(|| {
        app::configure()
            .runtime(laravel::runtime::Workers)
            .replace_env(laravel::config::Env::from_workers(&env))
            .create()
    });
    app.fetch(request, env, context).await
}
