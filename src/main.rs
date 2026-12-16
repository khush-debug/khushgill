#[cfg(feature = "csr")]
fn main() {
    leptos::mount::mount_to_body(portfolio_rust::app::App);
}

#[cfg(all(feature = "hydrate", not(feature = "csr")))]
fn main() {
    portfolio_rust::hydrate();
}

#[cfg(all(not(feature = "csr"), not(feature = "hydrate")))]
fn main() {}
