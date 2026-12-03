//! S-340: an Application crate that registers its own routes and ships its own page.
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::inertia::{self, Page, props};

pub struct DemoAppProvider;

impl ServiceProvider for DemoAppProvider {
    fn register(&self, app: &mut Registrar) {
        app.routing().web(|route| {
            route.get("/demo/ping", ping);
            route.get("/demo", show);
        });
    }
}

async fn ping() -> &'static str {
    "pong from crates/demo-app"
}

async fn show() -> Page {
    inertia::render("Demo", props! { from => "crates/demo-app" })
}
