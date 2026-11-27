use leptos::prelude::*;

pub const GRID: &str = "grid grid-cols-1 md:grid-cols-2 gap-3";

/// Lens onto one value. Copy.
pub struct Bind<V: Send + Sync + 'static> {
    pub val: Signal<V>,
    pub set: Callback<V>,
}
impl<V: Send + Sync + 'static> Clone for Bind<V> {
    fn clone(&self) -> Self { *self }
}
impl<V: Send + Sync + 'static> Copy for Bind<V> {}
impl<V: Clone + Send + Sync + 'static> Bind<V> {
    pub fn from_signal(s: RwSignal<V>) -> Self {
        Self { val: s.into(), set: Callback::new(move |v| s.set(v)) }
    }
}

/// `bind!(draft_signal, field)` -> Bind<FieldType>
#[macro_export]
macro_rules! bind {
    ($d:expr, $f:ident) => {{
        let d = $d;
        $crate::components::field::Bind {
            val: ::leptos::prelude::Signal::derive(move || {
                ::leptos::prelude::With::with(&d, |x| x.$f.clone())
            }),
            set: ::leptos::prelude::Callback::new(move |v| {
                ::leptos::prelude::Update::update(&d, |x| x.$f = v)
            }),
        }
    }};
}

/// Load string list from backend command.
pub fn use_list(cmd: &'static str) -> Signal<Vec<String>> {
    let s = RwSignal::new(Vec::<String>::new());
    leptos::task::spawn_local_scoped(async move {
        match crate::tauri::call0::<Vec<String>>(cmd).await {
            Ok(v) => s.set(v),
            Err(e) => crate::state::handle_err(e),
        }
    });
    s.into()
}

#[component]
pub fn TextField(
    #[prop(into)] label: String,
    value: Bind<String>,
    #[prop(default = "text")] kind: &'static str,
    #[prop(optional)] required: bool,
) -> impl IntoView {
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-sm">{label}</span>
            <input class="input w-full" type=kind required=required
                prop:value=move || value.val.get()
                on:input=move |e| value.set.run(event_target_value(&e)) />
        </label>
    }
}

#[component]
pub fn OptTextField(#[prop(into)] label: String, value: Bind<Option<String>>) -> impl IntoView {
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-sm">{label}</span>
            <input class="input w-full" type="text"
                prop:value=move || value.val.get().unwrap_or_default()
                on:input=move |e| {
                    let v = event_target_value(&e);
                    value.set.run(if v.is_empty() { None } else { Some(v) });
                } />
        </label>
    }
}

#[component]
pub fn DateField(#[prop(into)] label: String, value: Bind<String>) -> impl IntoView {
    let shown = move || value.val.get().chars().take(10).collect::<String>();
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-sm">{label}</span>
            <input class="input w-full" type="date" required=true
                prop:value=shown
                on:input=move |e| value.set.run(event_target_value(&e)) />
        </label>
    }
}

#[component]
pub fn TimeField(#[prop(into)] label: String, value: Bind<Option<String>>) -> impl IntoView {
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-sm">{label}</span>
            <input class="input w-full" type="time" step="1"
                prop:value=move || value.val.get().unwrap_or_default()
                on:input=move |e| {
                    let mut v = event_target_value(&e);
                    if v.len() == 5 { v.push_str(":00"); }
                    value.set.run(if v.is_empty() { None } else { Some(v) });
                } />
        </label>
    }
}

/// Initial value set once (no re-sync while typing "1.").
#[component]
pub fn NumField(#[prop(into)] label: String, value: Bind<f64>) -> impl IntoView {
    let init = value.val.get_untracked().to_string();
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-sm">{label}</span>
            <input class="input w-full" type="number" step="any" required=true value=init
                on:input=move |e| {
                    if let Ok(v) = event_target_value(&e).parse::<f64>() { value.set.run(v); }
                } />
        </label>
    }
}

#[component]
pub fn IntField(#[prop(into)] label: String, value: Bind<i64>) -> impl IntoView {
    let init = value.val.get_untracked().to_string();
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-sm">{label}</span>
            <input class="input w-full" type="number" step="1" required=true value=init
                on:input=move |e| {
                    if let Ok(v) = event_target_value(&e).parse::<i64>() { value.set.run(v); }
                } />
        </label>
    }
}

#[component]
pub fn SelectField(
    #[prop(into)] label: String,
    value: Bind<String>,
    #[prop(into)] options: Signal<Vec<String>>,
) -> impl IntoView {
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-sm">{label}</span>
            <select class="select w-full" required=true
                on:change=move |e| value.set.run(event_target_value(&e))>
                <option value="" selected=move || value.val.get().is_empty()>"—"</option>
                {move || options.get().into_iter().map(|o| {
                    let o2 = o.clone();
                    let o3 = o.clone();
                    view! { <option value=o3 selected=move || value.val.get() == o2>{o}</option> }
                }).collect_view()}
            </select>
        </label>
    }
}

/// Read-only labeled value.
#[component]
pub fn RoField(#[prop(into)] label: String, #[prop(into)] value: Signal<String>) -> impl IntoView {
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-sm">{label}</span>
            <input class="input w-full" readonly=true prop:value=move || value.get() />
        </label>
    }
}