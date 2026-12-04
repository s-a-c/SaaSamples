use laravel::foundation::ApplicationBuilder;
use laravel::Application;

/// The tenant binary of the design: it links every crate, so it sees every migration.
pub fn configure() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(s339_platform::PlatformProvider);
        providers.add(s339_app_demo::DemoProvider);
    })
}
