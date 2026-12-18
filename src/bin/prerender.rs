use leptos::config::get_configuration;
use leptos_axum::generate_route_list_with_ssg;

use web::app::shell;

#[tokio::main]
async fn main() {
    let conf = get_configuration(Some("Cargo.toml")).expect("Failed to load Leptos configuration");

    let leptos_options = conf.leptos_options;

    let app_fn = {
        let options = leptos_options.clone();
        move || shell(options.clone())
    };

    let (_routes, generator) = generate_route_list_with_ssg(app_fn);

    generator.generate(&leptos_options).await;
}
