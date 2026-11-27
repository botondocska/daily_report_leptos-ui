use leptos::prelude::*;

/// Labeled text input bound to a String signal. Label linked via id.
#[component]
pub fn TextField(
    #[prop(into)] label: String,
    value: RwSignal<String>,
    #[prop(default = "text")] kind: &'static str,
    #[prop(optional)] required: bool,
) -> impl IntoView {
    let id = format!("f-{}", label.to_lowercase().replace(' ', "-"));
    let for_id = id.clone();
    view! {
        <label class="form-control w-full" for=for_id>
            <span class="label-text mb-1">{label}</span>
            <input id=id class="input input-bordered w-full" type=kind required=required
                prop:value=move || value.get()
                on:input=move |e| value.set(event_target_value(&e)) />
        </label>
    }
}

/// Number input bound to f64 signal.
#[component]
pub fn NumberField(
    #[prop(into)] label: String,
    value: RwSignal<f64>,
    #[prop(default = "any")] step: &'static str,
) -> impl IntoView {
    let id = format!("f-{}", label.to_lowercase().replace(' ', "-"));
    let for_id = id.clone();
    view! {
        <label class="form-control w-full" for=for_id>
            <span class="label-text mb-1">{label}</span>
            <input id=id class="input input-bordered w-full" type="number" step=step
                prop:value=move || value.get().to_string()
                on:input=move |e| {
                    if let Ok(v) = event_target_value(&e).parse::<f64>() {
                        value.set(v);
                    }
                } />
        </label>
    }
}

/// Select bound to String signal.
#[component]
pub fn SelectField(
    #[prop(into)] label: String,
    value: RwSignal<String>,
    #[prop(into)] options: Signal<Vec<String>>,
) -> impl IntoView {
    let id = format!("f-{}", label.to_lowercase().replace(' ', "-"));
    let for_id = id.clone();
    view! {
        <label class="form-control w-full" for=for_id>
            <span class="label-text mb-1">{label}</span>
            <select id=id class="select select-bordered w-full"
                prop:value=move || value.get()
                on:change=move |e| value.set(event_target_value(&e))>
                <For each=move || options.get() key=|o| o.clone() let:o>
                    <option value=o.clone()>{o.clone()}</option>
                </For>
            </select>
        </label>
    }
}

/// Checkbox bound to bool signal.
#[component]
pub fn CheckField(#[prop(into)] label: String, value: RwSignal<bool>) -> impl IntoView {
    view! {
        <label class="label cursor-pointer justify-start gap-3">
            <input type="checkbox" class="checkbox"
                prop:checked=move || value.get()
                on:change=move |e| value.set(event_target_checked(&e)) />
            <span class="label-text">{label}</span>
        </label>
    }
}
