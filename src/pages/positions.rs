use leptos::prelude::*;

use crate::bind;
use crate::components::field::*;
use crate::models::entities::*;

#[component]
fn SecurityForm(draft: RwSignal<DataSecurity>) -> impl IntoView {
    let txn = use_list("get_security_transaction_type_values");
    let dom = use_list("get_is_domestic_values");
    let isos = use_list("get_currency_isos");
    let stype = use_list("get_security_security_type_values");
    let issuer = use_list("get_security_issuer_values");
    let mat = use_list("get_security_maturity_type_values");
    view! {
        <div class=GRID>
            <DateField label="Értéknap" value=bind!(draft, value_date) />
            <SelectField label="Tranzakció típus" value=bind!(draft, transaction_type) options=txn />
            <SelectField label="Külföldi/Belföldi" value=bind!(draft, is_domestic) options=dom />
            <SelectField label="Deviza azonosító" value=bind!(draft, currency_iso) options=isos />
            <SelectField label="Értékpapír típus" value=bind!(draft, security_type) options=stype />
            <SelectField label="Kibocsátó" value=bind!(draft, issuer) options=issuer />
            <SelectField label="Lejárat típusa" value=bind!(draft, maturity_type) options=mat />
            <NumField label="Összeg" value=bind!(draft, amount) />
            <OptTextField label="Referenciaszám" value=bind!(draft, ref_num) />
            <DateField label="Lejárat" value=bind!(draft, maturity_date) />
        </div>
    }
}

crate::crud_page! {
    name: SecuritiesPage,
    model: DataSecurity,
    title: "Értékpapírok",
    entity: "Értékpapír",
    file: "securities.csv",
    cmds: ("get_data_securities", "insert_data_security", "update_data_security", "delete_data_security",
           "import_data_securities_from_csv", "export_data_securities_to_csv"),
    form: |d| view! { <SecurityForm draft=d /> }.into_any(),
}

#[component]
fn StockForm(draft: RwSignal<DataStock>) -> impl IntoView {
    let dom = use_list("get_is_domestic_values");
    let isos = use_list("get_currency_isos");
    let titles = use_list("get_stock_stock_title_values");
    view! {
        <div class=GRID>
            <DateField label="Értéknap" value=bind!(draft, value_date) />
            <NumField label="Összeg" value=bind!(draft, amount) />
            <SelectField label="Külföldi/Belföldi" value=bind!(draft, is_domestic) options=dom />
            <SelectField label="Deviza" value=bind!(draft, currency_iso) options=isos />
            <SelectField label="Állomány típus" value=bind!(draft, stock_title) options=titles />
        </div>
    }
}

crate::crud_page! {
    name: StocksPage,
    model: DataStock,
    title: "Állományi adatok",
    entity: "Állományi adat",
    file: "stocks.csv",
    cmds: ("get_data_stocks", "insert_data_stock", "update_data_stock", "delete_data_stock",
           "import_data_stocks_from_csv", "export_data_stocks_to_csv"),
    form: |d| view! { <StockForm draft=d /> }.into_any(),
}