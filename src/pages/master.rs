use leptos::prelude::*;

use crate::bind;
use crate::components::field::*;
use crate::models::currency::Currency;
use crate::models::entities::*;

#[component]
fn CurrencyForm(draft: RwSignal<Currency>) -> impl IntoView {
    let mnb = use_list("get_mnb_standard_values");
    view! {
        <div class=GRID>
            <TextField label="Deviza azonosító" value=bind!(draft, iso) required=true />
            <TextField label="Megnevezés" value=bind!(draft, description) required=true />
            <NumField label="Jegyzési egység" value=bind!(draft, unit) />
            <NumField label="Napijelentés egység" value=bind!(draft, npj_unit) />
            <SelectField label="MNB Standard" value=bind!(draft, mnb_standard) options=mnb />
            <TextField label="Banki deviza kód" value=bind!(draft, download_key) required=true />
            <NumField label="Banki deviza egység" value=bind!(draft, download_unit) />
        </div>
    }
}

crate::crud_page! {
    name: CurrenciesPage,
    model: Currency,
    title: "Devizák",
    entity: "Deviza",
    file: "currencies.csv",
    cmds: ("get_currencies", "insert_currency", "update_currency", "delete_currency",
           "import_currencies_from_csv", "export_currencies_to_csv"),
    form: |d| view! { <CurrencyForm draft=d /> }.into_any(),
}

#[component]
fn RateForm(draft: RwSignal<Rate>) -> impl IntoView {
    let isos = use_list("get_currency_isos");
    view! {
        <div class=GRID>
            <SelectField label="Deviza azonosító" value=bind!(draft, currency_iso) options=isos />
            <NumField label="Forint árfolyam" value=bind!(draft, exchange_rate) />
            <IntField label="Banki egység" value=bind!(draft, unit) />
            <IntField label="Napijelentés egység" value=bind!(draft, npj_unit) />
        </div>
    }
}

crate::crud_page! {
    name: RatesPage,
    model: Rate,
    title: "Deviza árfolyamok",
    entity: "Árfolyam",
    file: "rates.csv",
    cmds: ("get_rates", "insert_rate", "update_rate", "delete_rate",
           "import_rates_from_csv", "export_rates_to_csv"),
    form: |d| view! { <RateForm draft=d /> }.into_any(),
}

#[component]
fn PartnerForm(draft: RwSignal<Partner>) -> impl IntoView {
    let isos = use_list("get_currency_isos");
    let b2b = use_list("get_bank_to_bank_values");
    let dom = use_list("get_is_domestic_values");
    view! {
        <div class=GRID>
            <TextField label="Partner azonosító" value=bind!(draft, partner_id) required=true />
            <TextField label="Partnernév" value=bind!(draft, partner_name) required=true />
            <SelectField label="Bankközi/Egyéb" value=bind!(draft, bank_to_bank) options=b2b />
            <SelectField label="Belföldi/Külföldi" value=bind!(draft, is_domestic) options=dom />
            <IntField label="Giro" value=bind!(draft, giro) />
            <SelectField label="Deviza azonosító" value=bind!(draft, currency_iso) options=isos />
            <TextField label="Swift" value=bind!(draft, swift) required=true />
            <TextField label="Telefonszám" value=bind!(draft, telephone_number) required=true />
            <TextField label="Város" value=bind!(draft, city) required=true />
            <TextField label="Irányítószám" value=bind!(draft, postal_code) required=true />
            <TextField label="Cím" value=bind!(draft, address) required=true />
            <TextField label="Elérhetőség" value=bind!(draft, contact) required=true />
        </div>
    }
}

crate::crud_page! {
    name: PartnersPage,
    model: Partner,
    title: "Partnerek",
    entity: "Partner",
    file: "partners.csv",
    cmds: ("get_partners", "insert_partner", "update_partner", "delete_partner",
           "import_partners_from_csv", "export_partners_to_csv"),
    form: |d| view! { <PartnerForm draft=d /> }.into_any(),
}