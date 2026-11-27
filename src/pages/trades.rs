use leptos::prelude::*;

use crate::bind;
use crate::components::{field::*, fx_calc::FxCalc};
use crate::models::entities::*;

/// Fields common to spot/forward/swap.
macro_rules! spot_fields {
    ($d:ident) => {{
        let isos = use_list("get_currency_isos");
        let partners = use_list("get_partner_ids");
        let txn = use_list("get_transaction_type_values");
        let spot = use_list("get_spot_type_values");
        let margin = use_list("get_margin_account_values");
        let dom = use_list("get_is_domestic_values");
        let b2b = use_list("get_bank_to_bank_values");
        let techn = use_list("get_techn_flag_values");
        let compound = use_list("get_transaction_compound_values");
        view! {
            <OptTextField label="Referenciaszám" value=bind!($d, ref_num) />
            <TimeField label="Időpecsét" value=bind!($d, time_stamp) />
            <DateField label="Értéknap" value=bind!($d, value_date) />
            <SelectField label="Partner azonosító" value=bind!($d, partner_id) options=partners />
            <SelectField label="Tranzakció típus" value=bind!($d, transaction_type) options=txn />
            <SelectField label="Spot" value=bind!($d, spot_type) options=spot />
            <SelectField label="Letéti számla" value=bind!($d, margin_account) options=margin />
            <SelectField label="Külföldi/belföldi" value=bind!($d, is_domestic) options=dom />
            <SelectField label="Bankközi/Egyéb" value=bind!($d, bank_to_bank) options=b2b />
            <SelectField label="Vett deviza" value=bind!($d, bought_currency_iso) options=isos />
            <SelectField label="Eladott deviza" value=bind!($d, sold_currency_iso) options=isos />
            <NumField label="Vett összeg" value=bind!($d, buy_amount) />
            <NumField label="Eladott összeg" value=bind!($d, sell_amount) />
            <FxCalc
                buy_amount=Signal::derive(move || $d.with(|x| x.buy_amount))
                buy_iso=Signal::derive(move || $d.with(|x| x.bought_currency_iso.clone()))
                sell_amount=Signal::derive(move || $d.with(|x| x.sell_amount))
                sell_iso=Signal::derive(move || $d.with(|x| x.sold_currency_iso.clone())) />
            <SelectField label="Teljesítés" value=bind!($d, techn_flag) options=techn />
            <SelectField label="Tranzakció összevont" value=bind!($d, transaction_compound) options=compound />
        }
    }};
}

// ───── spot ─────
#[component]
fn SpotForm(draft: RwSignal<DataSpot>) -> impl IntoView {
    view! { <div class=GRID>{spot_fields!(draft)}</div> }
}

crate::crud_page! {
    name: SpotsPage,
    model: DataSpot,
    title: "Azonnali ügyletek",
    entity: "Azonnali ügylet",
    file: "spots.csv",
    cmds: ("get_data_spots", "insert_data_spot", "update_data_spot", "delete_data_spot",
           "import_data_spots_from_csv", "export_data_spots_to_csv"),
    form: |d| view! { <SpotForm draft=d /> }.into_any(),
}

// ───── forward ─────
#[component]
fn ForwardForm(draft: RwSignal<DataForward>) -> impl IntoView {
    let event = use_list("get_forward_event_type_values");
    let maturity = use_list("get_forward_maturity_type_values");
    let otc = use_list("get_otc_values");
    view! {
        <div class=GRID>
            {spot_fields!(draft)}
            <NumField label="Opciós díj" value=bind!(draft, option_fee) />
            <SelectField label="Üzlet típus" value=bind!(draft, event_type) options=event />
            <SelectField label="Lejárat típusa" value=bind!(draft, maturity_type) options=maturity />
            <SelectField label="Tőzsdei ügylet" value=bind!(draft, otc) options=otc />
        </div>
    }
}

crate::crud_page! {
    name: ForwardsPage,
    model: DataForward,
    title: "Határidős ügyletek",
    entity: "Határidős ügylet",
    file: "forwards.csv",
    cmds: ("get_data_forwards", "insert_data_forward", "update_data_forward", "delete_data_forward",
           "import_data_forwards_from_csv", "export_data_forwards_to_csv"),
    form: |d| view! { <ForwardForm draft=d /> }.into_any(),
}

// ───── swap ─────
#[component]
fn SwapForm(draft: RwSignal<DataSwap>) -> impl IntoView {
    let sws = use_list("get_swap_sws_type_values");
    let swt = use_list("get_swap_swt_type_values");
    let otc = use_list("get_otc_values");
    view! {
        <div class=GRID>
            {spot_fields!(draft)}
            <DateField label="Lejárat" value=bind!(draft, maturity_date) />
            <SelectField label="SWS típus" value=bind!(draft, sws_type) options=sws />
            <SelectField label="SWT típus" value=bind!(draft, swt_type) options=swt />
            <SelectField label="OTC" value=bind!(draft, otc) options=otc />
            <NumField label="Vett (határidős)" value=bind!(draft, buy_sw) />
            <NumField label="Eladott (határidős)" value=bind!(draft, sell_sw) />
            <FxCalc
                buy_amount=Signal::derive(move || draft.with(|x| x.buy_sw))
                buy_iso=Signal::derive(move || draft.with(|x| x.bought_currency_iso.clone()))
                sell_amount=Signal::derive(move || draft.with(|x| x.sell_sw))
                sell_iso=Signal::derive(move || draft.with(|x| x.sold_currency_iso.clone())) />
        </div>
    }
}

crate::crud_page! {
    name: SwapsPage,
    model: DataSwap,
    title: "Swap ügyletek",
    entity: "Swap ügylet",
    file: "swaps.csv",
    cmds: ("get_data_swaps", "insert_data_swap", "update_data_swap", "delete_data_swap",
           "import_data_swaps_from_csv", "export_data_swaps_to_csv"),
    form: |d| view! { <SwapForm draft=d /> }.into_any(),
}