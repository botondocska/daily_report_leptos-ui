use leptos::prelude::*;

use crate::components::page_header::PageHeader;

/// Stand-in until real page ported.
#[component]
pub fn Todo(#[prop(into)] title: String) -> impl IntoView {
    view! {
        <PageHeader title=title></PageHeader>
        <p class="opacity-60">"Not ported yet."</p>
    }
}
