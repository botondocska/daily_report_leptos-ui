use leptos::prelude::*;

use super::modal::Modal;

/// Confirm dialog. `on_yes` runs then closes.
#[component]
pub fn Confirm(
    open: RwSignal<bool>,
    #[prop(into)] title: String,
    #[prop(into)] message: String,
    on_yes: Callback<()>,
) -> impl IntoView {
    let message = StoredValue::new(message);
    view! {
        <Modal open=open title=title>
            <p class="mb-6">{move || message.get_value()}</p>
            <div class="flex justify-end gap-2">
                <button class="btn" on:click=move |_| open.set(false)>"Cancel"</button>
                <button class="btn btn-error" on:click=move |_| { on_yes.run(()); open.set(false); }>
                    "Delete"
                </button>
            </div>
        </Modal>
    }
}
