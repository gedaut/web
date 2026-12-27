use leptos::prelude::*;

use crate::components::home::Home;

pub fn home(_body: &'static str) -> AnyView {
    view! { <Home/> }.into_any()
}
