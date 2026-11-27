use leptos::prelude::*;

#[component]
pub fn PageHeader(#[prop(into)] title: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <div class="flex items-center justify-between mb-4">
            <h1 class="text-2xl font-semibold">{title}</h1>
            <div class="flex gap-2">{children.map(|c| c())}</div>
        </div>
    }
}
