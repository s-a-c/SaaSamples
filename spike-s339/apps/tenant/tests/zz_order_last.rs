//! Claim 9: a file whose name sorts last, to see where `cargo test` runs it.

fn record(test: &str) {
    app::order::record(test);
}

#[laravel::test]
fn last_marker() {
    record("zz::last_marker");
}
