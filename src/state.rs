use leptos::prelude::*;

use crate::components::toast::Toasts;
use crate::models::app_settings::AppSettings;
use crate::tauri;

/// Global app state, provided at root.
#[derive(Clone, Copy)]
pub struct AppState {
    /// `None` = unknown yet. `Some(false)` = no DB connected.
    pub db_connected: RwSignal<Option<bool>>,
    pub settings: RwSignal<Option<AppSettings>>,
    /// Bump to force settings/report-date consumers to refetch.
    pub refresh: RwSignal<u32>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            db_connected: RwSignal::new(None),
            settings: RwSignal::new(None),
            refresh: RwSignal::new(0),
        }
    }

    pub fn use_ctx() -> Self {
        expect_context::<Self>()
    }

    /// Reload settings; flips `db_connected` by result.
    pub fn reload(self) {
        let toasts = expect_context::<Toasts>();
        leptos::task::spawn_local_scoped(async move {
            match tauri::call::<_, AppSettings>("get_app_settings_by_id", &tauri::id_arg(1)).await {
                Ok(s) => {
                    self.db_connected.set(Some(true));
                    self.settings.set(Some(s));
                }
                Err(e) if e == tauri::NO_DB => {
                    self.db_connected.set(Some(false));
                    self.settings.set(None);
                }
                Err(e) => {
                    self.db_connected.set(Some(true));
                    toasts.error(e);
                }
            }
            self.refresh.update(|n| *n += 1);
        });
    }
}

/// Handle backend error. NO_DB → mark disconnected, else toast.
pub fn handle_err(e: String) {
    if e == tauri::NO_DB {
        AppState::use_ctx().db_connected.set(Some(false));
    } else {
        expect_context::<Toasts>().error(e);
    }
}
