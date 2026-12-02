#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    runtime_app::app::configure().runtime(laravel::runtime::Native).run()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
