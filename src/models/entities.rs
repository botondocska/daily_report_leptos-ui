use leptos_struct_table::*;
use serde::{Deserialize, Serialize};
use leptos::prelude::Get;

macro_rules! tm {
    ($($t:tt)*) => {
        #[derive(TableRow, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
        #[table(impl_vec_data_provider, sortable, classes_provider = "TailwindClassesPreset")]
        $($t)*
    };
}

tm! { pub struct Rate {
    #[table(skip)] pub id: i64,
    #[table(title = "Deviza azonosító")] pub currency_iso: String,
    #[table(title = "Forint árfolyam")] pub exchange_rate: f64,
    #[table(title = "Banki egység")] pub unit: i64,
    #[table(title = "Napijelentés egység")] pub npj_unit: i64,
} }

tm! { pub struct Partner {
    #[table(skip)] pub id: i64,
    #[table(title = "Partner azonosító")] pub partner_id: String,
    #[table(title = "Partner név")] pub partner_name: String,
    #[table(title = "Bank/Egyéb ügyfél")] pub bank_to_bank: String,
    #[table(title = "Külföldi/belföldi")] pub is_domestic: String,
    #[table(title = "Giro")] pub giro: i64,
    #[table(title = "Deviza")] pub currency_iso: String,
    #[table(title = "Swift kód")] pub swift: String,
    #[table(title = "Telefon")] pub telephone_number: String,
    #[table(title = "Város")] pub city: String,
    #[table(title = "Irányítószám")] pub postal_code: String,
    #[table(title = "Cím")] pub address: String,
    #[table(title = "Elérhetőség")] pub contact: String,
} }

tm! { pub struct DataSpot {
    #[table(skip)] pub id: i64,
    #[table(title = "Értéknap")] pub value_date: String,
    #[table(title = "Partner azonosító")] pub partner_id: String,
    #[table(title = "Vett deviza")] pub bought_currency_iso: String,
    #[table(title = "Vett összeg")] pub buy_amount: f64,
    #[table(title = "Eladott deviza")] pub sold_currency_iso: String,
    #[table(title = "Eladott összeg")] pub sell_amount: f64,
    #[table(title = "Külföld/Belföld")] pub is_domestic: String,
    #[table(title = "Bankközi/Egyéb")] pub bank_to_bank: String,
    #[table(title = "Referenciaszám")] pub ref_num: Option<String>,
    #[table(title = "Tranzakció típus")] pub transaction_type: String,
    #[table(title = "Spot típus")] pub spot_type: String,
    #[table(title = "Összetett tranzakció")] pub transaction_compound: String,
    #[table(title = "Technikai jelző")] pub techn_flag: String,
    #[table(title = "Letéti számla")] pub margin_account: String,
    #[table(title = "Időpecsét")] pub time_stamp: Option<String>,
} }

tm! { pub struct DataForward {
    #[table(skip)] pub id: i64,
    #[table(title = "Üzlettípus")] pub event_type: String,
    #[table(title = "Értéknap")] pub value_date: String,
    #[table(title = "Vett deviza")] pub bought_currency_iso: String,
    #[table(title = "Vett összeg")] pub buy_amount: f64,
    #[table(title = "Eladott deviza")] pub sold_currency_iso: String,
    #[table(title = "Eladott összeg")] pub sell_amount: f64,
    #[table(title = "Partner")] pub partner_id: String,
    #[table(title = "Külföld/Belföld")] pub is_domestic: String,
    #[table(title = "Bankközi/Egyéb")] pub bank_to_bank: String,
    #[table(title = "Referenciaszám")] pub ref_num: Option<String>,
    #[table(title = "OTC")] pub otc: String,
    #[table(title = "Lejárat típusa")] pub maturity_type: String,
    #[table(title = "Opciós díj")] pub option_fee: f64,
    #[table(title = "Tranzakció típus")] pub transaction_type: String,
    #[table(title = "Spot típus")] pub spot_type: String,
    #[table(title = "Összetett tranzakció")] pub transaction_compound: String,
    #[table(title = "Technikai jelző")] pub techn_flag: String,
    #[table(title = "Letéti számla")] pub margin_account: String,
    #[table(title = "Időpecsét")] pub time_stamp: Option<String>,
} }

tm! { pub struct DataSwap {
    #[table(skip)] pub id: i64,
    #[table(title = "Értéknap")] pub value_date: String,
    #[table(title = "Partner azonosító")] pub partner_id: String,
    #[table(title = "Vett deviza")] pub bought_currency_iso: String,
    #[table(title = "Vett összeg")] pub buy_amount: f64,
    #[table(title = "Eladott deviza")] pub sold_currency_iso: String,
    #[table(title = "Eladott összeg")] pub sell_amount: f64,
    #[table(title = "Külföld/Belföld")] pub is_domestic: String,
    #[table(title = "Bankközi/Egyéb")] pub bank_to_bank: String,
    #[table(title = "Referenciaszám")] pub ref_num: Option<String>,
    #[table(title = "Tranzakció típus")] pub transaction_type: String,
    #[table(title = "Spot típus")] pub spot_type: String,
    #[table(title = "Összetett tranzakció")] pub transaction_compound: String,
    #[table(title = "Technikai jelző")] pub techn_flag: String,
    #[table(title = "Letéti számla")] pub margin_account: String,
    #[table(title = "Időpecsét")] pub time_stamp: Option<String>,
    #[table(title = "Lejárat")] pub maturity_date: String,
    #[table(title = "SWS típus")] pub sws_type: String,
    #[table(title = "OTC")] pub otc: String,
    #[table(title = "Vett (határidős)")] pub buy_sw: f64,
    #[table(title = "Eladott (határidős)")] pub sell_sw: f64,
    #[table(title = "Lejárati típus")] pub swt_type: String,
} }

tm! { pub struct DataInterBank {
    #[table(skip)] pub id: i64,
    #[table(title = "Értéknap")] pub value_date: String,
    #[table(title = "Partner azonosító")] pub partner_id: String,
    #[table(title = "Referenciaszám")] pub ref_num: String,
    #[table(title = "Tranzakció típusa")] pub transaction_type: String,
    #[table(title = "Deviza")] pub currency_iso: String,
    #[table(title = "Összeg")] pub amount: f64,
    #[table(title = "Lejárat")] pub maturity_date: String,
    #[table(title = "Lejárat típusa")] pub maturity_type: String,
    #[table(title = "Külföldi/belföldi")] pub is_domestic: String,
} }

tm! { pub struct DataOtherBank {
    #[table(skip)] pub id: i64,
    #[table(title = "Bankközi/Egyéb")] pub bank_to_bank: String,
    #[table(title = "Értéknap")] pub value_date: String,
    #[table(title = "Partner azonosító")] pub partner_id: String,
    #[table(title = "Referenciaszám")] pub ref_num: String,
    #[table(title = "Tranzakció típusa")] pub transaction_type: String,
    #[table(title = "Deviza")] pub currency_iso: String,
    #[table(title = "Összeg")] pub amount: f64,
    #[table(title = "Lejárat")] pub maturity_date: String,
    #[table(title = "Lejárat típusa")] pub maturity_type: String,
    #[table(title = "Külföldi/belföldi")] pub is_domestic: String,
} }

tm! { pub struct DataSecurity {
    #[table(skip)] pub id: i64,
    #[table(title = "Értéknap")] pub value_date: String,
    #[table(title = "Tranzakció típus")] pub transaction_type: String,
    #[table(title = "Külföld/Belföld")] pub is_domestic: String,
    #[table(title = "Deviza azonosító")] pub currency_iso: String,
    #[table(title = "Értékpapír típus")] pub security_type: String,
    #[table(title = "Kibocsátó")] pub issuer: String,
    #[table(title = "Lejárat típus")] pub maturity_type: String,
    #[table(title = "Összeg")] pub amount: f64,
    #[table(title = "Lejárat")] pub maturity_date: String,
    #[table(title = "Referenciaszám")] pub ref_num: Option<String>,
} }

tm! { pub struct DataStock {
    #[table(skip)] pub id: i64,
    #[table(title = "Értéknap")] pub value_date: String,
    #[table(title = "Összeg")] pub amount: f64,
    #[table(title = "Külföld/Belföld")] pub is_domestic: String,
    #[table(title = "Deviza ISO")] pub currency_iso: String,
    #[table(title = "Állománytípus")] pub stock_title: String,
} }

tm! { pub struct Holiday {
    #[table(skip)] pub id: i64,
    #[table(title = "Deviza azonosító")] pub currency_iso: String,
    #[table(title = "Szabadnap")] pub holiday: String,
} }

tm! { pub struct DbPath {
    #[table(title = "Elérési út")] pub path: String,
} }

tm! { pub struct FxTransaction {
    #[table(title = "Jelentés nap")] pub report_date: String,
    #[table(title = "Értéknap")] pub value_date: String,
    #[table(title = "Partner azonosító")] pub partner_id: String,
    #[table(title = "Vett deviza")] pub bought_currency_iso: String,
    #[table(title = "Vett összeg")] pub buy_amount: f64,
    #[table(title = "Eladott deviza")] pub sold_currency_iso: String,
    #[table(title = "Eladott összeg")] pub sell_amount: f64,
    #[table(title = "Külföld/belföld")] pub is_domestic: String,
    #[table(title = "Bankközi/Egyéb")] pub bank_to_bank: String,
    #[table(title = "Referenciaszám")] pub ref_num: Option<String>,
    #[table(title = "Tranzakció típus")] pub transaction_type: String,
    #[table(title = "Spot típus")] pub spot_type: String,
    #[table(title = "Összetett tranzakció")] pub transaction_compound: String,
    #[table(title = "Technikai jelző")] pub techn_flag: String,
    #[table(title = "Letéti számla")] pub margin_account: String,
    #[table(title = "Időpecsét")] pub time_stamp: Option<String>,
    #[table(title = "Üzlettípus")] pub event_type: Option<String>,
    #[table(title = "Lejárat típusa")] pub maturity_type: Option<String>,
    #[table(title = "Opciós díj")] pub option_fee: Option<f64>,
    #[table(title = "Lejárat")] pub maturity_date: Option<String>,
    #[table(title = "SWS típus")] pub sws_type: Option<String>,
    #[table(title = "OTC")] pub otc: Option<String>,
    #[table(title = "Vett (határidős)")] pub buy_sw: Option<f64>,
    #[table(title = "Eladott (határidős)")] pub sell_sw: Option<f64>,
} }

tm! { pub struct ReportStock {
    #[table(title = "Deviza ISO")] pub currency_id: String,
    #[table(title = "NOSTRO", format(precision = 2usize))] pub nostro: f64,
    #[table(title = "BKR", format(precision = 2usize))] pub bkr: f64,
    #[table(title = "BKH", format(precision = 2usize))] pub bkh: f64,
    #[table(title = "FKR", format(precision = 2usize))] pub fkr: f64,
    #[table(title = "FKH", format(precision = 2usize))] pub fkh: f64,
    #[table(title = "EPK", format(precision = 2usize))] pub epk: f64,
    #[table(title = "ELE", format(precision = 2usize))] pub ele: f64,
    #[table(title = "PENZTAR", format(precision = 2usize))] pub penztar: f64,
    #[table(title = "LOROB", format(precision = 2usize))] pub lorob: f64,
    #[table(title = "LOROE", format(precision = 2usize))] pub loroe: f64,
    #[table(title = "BFR", format(precision = 2usize))] pub bfr: f64,
    #[table(title = "BFH", format(precision = 2usize))] pub bfh: f64,
    #[table(title = "FFR", format(precision = 2usize))] pub ffr: f64,
    #[table(title = "FFH", format(precision = 2usize))] pub ffh: f64,
    #[table(title = "EPT", format(precision = 2usize))] pub ept: f64,
    #[table(title = "ELF", format(precision = 2usize))] pub elf: f64,
    #[table(title = "DEVTOKE", format(precision = 2usize))] pub devtoke: f64,
} }