use leptos::prelude::*;

use crate::components::field::RoField;
use crate::models::{currency::Currency, entities::Rate};
use crate::tauri;

fn to_usd(amount: f64, iso: &str, cur: &[Currency], rates: &[Rate]) -> Result<f64, String> {
    if iso == "USD" {
        return Ok(amount);
    }
    let c = cur.iter().find(|c| c.iso == iso).ok_or(format!("Nem található deviza: {iso}"))?;
    let r = rates.iter().find(|r| r.currency_iso == iso)
        .ok_or(format!("Nem található árfolyam a következő devizához: {iso}"))?;
    let u = rates.iter().find(|r| r.currency_iso == "USD")
        .ok_or("Nem található USD árfolyam az adatbázisban".to_string())?;
    let huf = amount * c.npj_unit * r.exchange_rate / r.unit as f64;
    Ok(huf / (u.exchange_rate / u.unit as f64))
}

fn to_huf(amount: f64, iso: &str, rates: &[Rate]) -> f64 {
    rates.iter().find(|r| r.currency_iso == iso)
        .map(|r| amount * r.npj_unit as f64 * r.exchange_rate / r.unit as f64 / 1_000_000.0)
        .unwrap_or(0.0)
}

/// Shows USD equivalents + rate difference.
#[component]
pub fn FxCalc(
    buy_amount: Signal<f64>,
    buy_iso: Signal<String>,
    sell_amount: Signal<f64>,
    sell_iso: Signal<String>,
) -> impl IntoView {
    let currencies = RwSignal::new(Vec::<Currency>::new());
    let rates = RwSignal::new(Vec::<Rate>::new());
    leptos::task::spawn_local_scoped(async move {
        if let Ok(c) = tauri::call0::<Vec<Currency>>("get_currencies").await { currencies.set(c); }
        if let Ok(r) = tauri::call0::<Vec<Rate>>("get_rates").await { rates.set(r); }
    });

    let calc = move || -> Option<Result<(f64, f64, f64), String>> {
        let (ba, sa) = (buy_amount.get(), sell_amount.get());
        let (bi, si) = (buy_iso.get(), sell_iso.get());
        if ba == 0.0 || sa == 0.0 || bi.is_empty() || si.is_empty() {
            return None;
        }
        Some(currencies.with(|c| {
            rates.with(|r| -> Result<(f64, f64, f64), String> {
                let b = to_usd(ba, &bi, c, r)?;
                let s = to_usd(sa, &si, c, r)?;
                let bh = to_huf(ba, &bi, r);
                let sh = to_huf(sa, &si, r);
                if bh == 0.0 { return Err(format!("Nem található árfolyam a következő devizához: {bi}")); }
                if sh == 0.0 { return Err(format!("Nem található árfolyam a következő devizához: {si}")); }
                Ok((b, s, (bh - sh).abs() / ((bh + sh) / 2.0)))
            })
        }))
    };
    let dash = || "—".to_string();
    let b = Signal::derive(move || match calc() { Some(Ok((b, _, _))) => format!("{b:.2}"), _ => dash() });
    let s = Signal::derive(move || match calc() { Some(Ok((_, s, _))) => format!("{s:.2}"), _ => dash() });
    let r = Signal::derive(move || match calc() { Some(Ok((_, _, r))) => format!("{r:.4}"), _ => dash() });

    view! {
        <div class="col-span-full grid grid-cols-3 gap-3">
            {move || match calc() {
                Some(Err(e)) => Some(view! { <div class="alert alert-error col-span-3">{e}</div> }),
                _ => None,
            }}
            <RoField label="Vett ($-ban)" value=b />
            <RoField label="Eladott ($-ban)" value=s />
            <RoField label="Árfolyam" value=r />
        </div>
    }
}