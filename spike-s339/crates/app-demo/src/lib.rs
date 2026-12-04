//! S-339: an Application crate of design Stage 6, with one schema, `demo`, and one migration
//! that ends with the schema guard. Spike code only.

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub struct DemoProvider;

impl ServiceProvider for DemoProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations()
            .add(laravel::db::migrations!("database/migrations"));
    }
}
