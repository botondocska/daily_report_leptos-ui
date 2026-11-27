use leptos::prelude::*;

use crate::components::page_header::PageHeader;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <PageHeader title="Napijelentés"></PageHeader>
        <ul class="steps steps-vertical">
            <li class="step step-info">"Jelentésnap ellenőrzése"</li>
            <li class="step step-info">"Adat import"</li>
            <li class="step step-info">"Jelentés, Ellenőrzés"</li>
            <li class="step step-info">"Napzárás, következő jelentésnap rögzítése"</li>
        </ul>
    }
}