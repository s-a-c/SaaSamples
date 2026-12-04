//! S-339: the platform crate of design Stages 2 to 5, cut down to what the nine claims read.
//! Spike code only. None of it enters the design's crates.

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the platform migrations, as design "Registration from a crate" has an Application
/// crate do.
pub struct PlatformProvider;

impl ServiceProvider for PlatformProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations()
            .add(laravel::db::migrations!("database/migrations"));
    }
}
