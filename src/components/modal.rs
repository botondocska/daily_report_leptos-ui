use leptos::prelude::*;

/// DaisyUI modal. Controlled by `open`. Esc / backdrop closes.
#[component]
pub fn Modal(
    open: RwSignal<bool>,
    #[prop(into)] title: String,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <Show when=move || open.get()>
            <div class="modal modal-open" role="dialog" aria-modal="true"
                on:keydown=move |e| if e.key() == "Escape" { open.set(false) }>
                <div class="modal-box max-w-3xl">
                    <button class="btn btn-sm btn-circle btn-ghost absolute right-2 top-2"
                        aria-label="Close" on:click=move |_| open.set(false)>"✕"</button>
                    <h3 class="font-bold text-lg mb-4">{title.clone()}</h3>
                    {children()}
                </div>
                <div class="modal-backdrop" on:click=move |_| open.set(false)></div>
            </div>
        </Show>
    }
}
