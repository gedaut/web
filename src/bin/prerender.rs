use leptos::config::get_configuration;
use leptos::prelude::*;
use leptos_axum::generate_route_list_with_ssg;

use web::{
    app::{NotFound, shell},
    site,
};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let conf = get_configuration(Some("Cargo.toml")).expect("Failed to load Leptos configuration");
    let leptos_options = conf.leptos_options;

    let app_fn = {
        let options = leptos_options.clone();
        move || shell(options.clone())
    };

    let (_routes, generator) = generate_route_list_with_ssg(app_fn);
    generator.generate(&leptos_options).await;

    let root = std::path::Path::new(&*leptos_options.site_root);
    let not_found = format!(
        "<!DOCTYPE html><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>404 | {}</title><link rel=\"stylesheet\" href=\"/pkg/web.css\">{}",
        site::SITE_NAME,
        view! { <NotFound/> }.to_html()
    );
    std::fs::write(root.join("404.html"), not_found)?;
    std::fs::write(root.join("sitemap.xml"), site::sitemap())?;
    std::fs::write(root.join("robots.txt"), site::robots())
}
