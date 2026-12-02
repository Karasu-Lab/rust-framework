use laravel::container::Inject;
use laravel::event::Event;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Json, Request, client};
use laravel::routing::Router;
use laravel::time::ToSpan;
use laravel::validation::{Valid, Validate};
use laravel::{Application, context, event, inertia};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug)]
pub struct Greeting(pub &'static str);

#[derive(Debug, Deserialize, Serialize, Validate)]
#[validate(anyone)]
pub struct Input {
    #[validate(required, min_length(2))]
    name: String,
}

struct HandleInertia;
impl inertia::Middleware for HandleInertia {
    fn version(&self) -> Option<String> {
        Some("runtime-test".into())
    }
}

struct Mark;
impl laravel::http::Middleware for Mark {
    async fn handle(&self, request: Request, next: laravel::http::Next) -> laravel::Result<laravel::http::Response> {
        Ok(next.run(request).await.with_header("x-runtime-middleware", "yes"))
    }
}

struct Recorded {
    id: String,
    background: bool,
}

async fn record(event: Event<Recorded>) -> laravel::Result<()> {
    if event.background {
        laravel::task::sleep(40.milliseconds()).await;
    }
    let id = context::get::<String>("request-id").unwrap_or_default();
    let url = format!("{}/record", laravel::config().inertia.ssr_url);
    client::post(url)
        .json(json!({ "event": event.id, "context": id, "background": event.background }))
        .ensure_successful()
        .await?;
    Ok(())
}

async fn echo(greeting: Inject<Greeting>, Valid(input): Valid<Input>) -> Json<serde_json::Value> {
    Json(json!({ "greeting": greeting.0, "name": input.name }))
}

async fn outgoing() -> laravel::Result<Json<serde_json::Value>> {
    let url = format!("{}/echo", laravel::config().inertia.ssr_url);
    let response = client::post(url)
        .json(json!({ "sent": true }))
        .ensure_successful()
        .await?;
    Ok(Json(response.json()?))
}

async fn events(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let id = request.header("x-test-id").unwrap_or("missing").to_owned();
    context::add("request-id", &id);
    event::dispatch(Recorded {
        id: id.clone(),
        background: false,
    })
    .await?;
    event::dispatch_background(Recorded {
        id: id.clone(),
        background: true,
    })?;
    Ok(Json(json!({ "id": id })))
}

fn routes(route: &mut Router) {
    route.get("/view", || async { laravel::view::view("package::greeting", ()) });
    route.post("/echo", echo);
    route.get("/outgoing", outgoing);
    route.get("/events", events);
    route.get("/error", || async {
        Err::<(), _>(laravel::abort_with(422, "expected failure"))
    });
    route.get("/state", || async {
        let before = context::get::<String>("request-id");
        context::add("request-id", "local");
        laravel::task::sleep(5.milliseconds()).await;
        Json(json!({ "before": before, "after": context::get::<String>("request-id") }))
    });
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_envs([
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "cookie"),
            ("QUEUE_CONNECTION", "sync"),
            ("WORKFLOW_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
        ])
        .with_services(|services| {
            services.instance(Greeting("hello"));
        })
        .with_events(|events, _| {
            events.listen(record);
        })
        .with_views(|views, _| {
            views
                .directory(laravel::embed!("resources/views"))
                .namespace("package", laravel::embed!("resources/package"))
                .vite_manifest(include_str!("../resources/manifest.json"));
        })
        .with_middleware(|middleware, _| {
            middleware.append(Mark);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertia));
            });
        })
        .with_routing(|routing, _| {
            routing.api(routes);
            routing.web(|route: &mut Router| {
                route.get("/page", || async {
                    inertia::render("Home", inertia::props! { message => "hello" })
                });
            });
        })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use laravel::testing::MakesHttpRequests;

    #[test]
    fn workers_requires_a_wasm_build() {
        let error = configure().runtime(laravel::runtime::Workers).try_create().unwrap_err();
        assert!(error.to_string().contains("runtime doesn't match the build target"));
    }

    #[tokio::test]
    async fn native_routes_validation_injection_and_inertia() {
        let app = configure().replace_env(laravel::config::Env::default()).create();
        app.post("/api/echo")
            .json(json!({"name":"Ada"}))
            .await
            .assert_ok()
            .assert_json_path("greeting", "hello");
        app.post("/api/echo").json(json!({"name":"A"})).await.assert_status(422);
        app.get("/api/error")
            .header("accept", "application/json")
            .await
            .assert_status(422);
        app.get("/page").await.assert_ok().assert_see("app-test.js");
        app.get("/api/view").await.assert_ok().assert_see("Embedded override");
        app.get("/page")
            .header("x-inertia", "true")
            .header("x-inertia-version", "runtime-test")
            .await
            .assert_ok()
            .assert_json_path("component", "Home");
        app.get("/api/state")
            .await
            .assert_ok()
            .assert_json_path("before", serde_json::Value::Null);
        app.get("/api/state")
            .await
            .assert_ok()
            .assert_json_path("before", serde_json::Value::Null);
    }
}
