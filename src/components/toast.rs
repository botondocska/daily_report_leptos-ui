use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Info,
    Success,
    Error,
}

#[derive(Clone)]
struct Toast {
    id: u32,
    kind: Kind,
    msg: String,
}

/// Toast context. `expect_context::<Toasts>()`.
#[derive(Clone, Copy)]
pub struct Toasts {
    list: RwSignal<Vec<Toast>>,
    next: RwSignal<u32>,
}

impl Toasts {
    pub fn new() -> Self {
        Self { list: RwSignal::new(vec![]), next: RwSignal::new(0) }
    }
    fn push(&self, kind: Kind, msg: String) {
        let id = self.next.get_untracked();
        self.next.set(id + 1);
        self.list.update(|l| l.push(Toast { id, kind, msg }));
        let list = self.list;
        set_timeout(
            move || list.update(|l| l.retain(|t| t.id != id)),
            std::time::Duration::from_secs(5),
        );
    }
    pub fn info(&self, m: impl Into<String>) { self.push(Kind::Info, m.into()) }
    pub fn success(&self, m: impl Into<String>) { self.push(Kind::Success, m.into()) }
    pub fn error(&self, m: impl Into<String>) { self.push(Kind::Error, m.into()) }
}

#[component]
pub fn ToastHost() -> impl IntoView {
    let t = expect_context::<Toasts>();
    view! {
        <div class="toast toast-end z-50" role="status" aria-live="polite">
            <For each=move || t.list.get() key=|x| x.id let:x>
                <div class=match x.kind {
                    Kind::Info => "alert alert-info",
                    Kind::Success => "alert alert-success",
                    Kind::Error => "alert alert-error",
                }>
                    <span>{x.msg.clone()}</span>
                </div>
            </For>
        </div>
    }
}
