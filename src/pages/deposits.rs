use leptos::prelude::*;

use crate::bind;
use crate::components::field::*;
use crate::models::entities::*;

#[component]
fn InterBankForm(draft: RwSignal<DataInterBank>) -> impl IntoView {
    let txn = use_list("get_deposit_transaction_type_values");
    let mat = use_list("get_deposit_maturity_type_values");
    let isos = use_list("get_currency_isos");
    let partners = use_list("get_partner_ids");
    let dom = use_list("get_is_domestic_values");
    view! {
        <div class=GRID>
            <DateField label="Értéknap" value=bind!(draft, value_date) />
            <TextField label="Referenciaszám" value=bind!(draft, ref_num) required=true />
            <SelectField label="Tranzakció típus" value=bind!(draft, transaction_type) options=txn />
            <SelectField label="Deviza" value=bind!(draft, currency_iso) options=isos />
            <NumField label="Összeg" value=bind!(draft, amount) />
            <DateField label="Lejárat" value=bind!(draft, maturity_date) />
            <SelectField label="Lejárat típus" value=bind!(draft, maturity_type) options=mat />
            <SelectField label="Partner azonosító" value=bind!(draft, partner_id) options=partners />
            <SelectField label="Külföldi/Belföldi" value=bind!(draft, is_domestic) options=dom />
        </div>
    }
}

crate::crud_page! {
    name: InterBankPage,
    model: DataInterBank,
    title: "Bankközi felvétek és kihelyezések",
    entity: "Bankközi felvétel/kihelyezés",
    file: "data_inter_bank_b_and_p.csv",
    cmds: ("get_data_inter_bank_b_and_ps", "insert_data_inter_bank_b_and_p",
           "update_data_inter_bank_b_and_p", "delete_data_inter_bank_b_and_p",
           "import_data_inter_bank_b_and_ps_from_csv", "export_data_inter_bank_b_and_ps_to_csv"),
    form: |d| view! { <InterBankForm draft=d /> }.into_any(),
}

#[component]
fn OtherBankForm(draft: RwSignal<DataOtherBank>) -> impl IntoView {
    let b2b = use_list("get_bank_to_bank_values");
    let txn = use_list("get_deposit_transaction_type_values");
    let mat = use_list("get_deposit_maturity_type_values");
    let isos = use_list("get_currency_isos");
    let partners = use_list("get_partner_ids");
    let dom = use_list("get_is_domestic_values");
    view! {
        <div class=GRID>
            <DateField label="Értéknap" value=bind!(draft, value_date) />
            <SelectField label="Bankközi/Egyéb" value=bind!(draft, bank_to_bank) options=b2b />
            <TextField label="Referenciaszám" value=bind!(draft, ref_num) required=true />
            <SelectField label="Tranzakció típus" value=bind!(draft, transaction_type) options=txn />
            <SelectField label="Deviza" value=bind!(draft, currency_iso) options=isos />
            <NumField label="Összeg" value=bind!(draft, amount) />
            <DateField label="Lejárat" value=bind!(draft, maturity_date) />
            <SelectField label="Lejárat típus" value=bind!(draft, maturity_type) options=mat />
            <SelectField label="Partner azonosító" value=bind!(draft, partner_id) options=partners />
            <SelectField label="Külföldi/Belföldi" value=bind!(draft, is_domestic) options=dom />
        </div>
    }
}

crate::crud_page! {
    name: OtherBankPage,
    model: DataOtherBank,
    title: "Egyéb felvétek és kihelyezések",
    entity: "Egyéb felvétel/kihelyezés",
    file: "data_other_bank_b_and_p.csv",
    cmds: ("get_data_other_bank_b_and_ps", "insert_data_other_bank_b_and_p",
           "update_data_other_bank_b_and_p", "delete_data_other_bank_b_and_p",
           "import_data_other_bank_b_and_ps_from_csv", "export_data_other_bank_b_and_ps_to_csv"),
    form: |d| view! { <OtherBankForm draft=d /> }.into_any(),
}