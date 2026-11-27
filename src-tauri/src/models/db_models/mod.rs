pub mod app_settings;
pub mod currency;
pub mod rate;
pub mod data_inter_bank_b_and_p;
pub mod data_other_bank_b_and_p;
pub mod data_security;
pub mod data_stock;
pub mod data_spot;
pub mod data_forward;
pub mod data_swap;
pub mod foreign_exchange_holiday;
pub mod fx_transaction;
pub mod report_stock;
pub mod current_cf;
pub mod partner;
pub mod file_path;

use daily_report_macros::DbEnum;

#[derive(Debug, DbEnum)]
pub enum TransactionType
//sfs
{
    #[db_value = "Eredeti"]
    Original,
    #[db_value = "Módosító"]
    Modify,
    #[db_value = "Törlő"]
    Delete,
}
#[derive(Debug, DbEnum)]
pub enum SpotType
//sfs
{
    #[db_value = "Eladási opciós ügylet lehívása"]
    OE = 0,
    #[db_value = "Vételi opciós ügylet lehívása"]
    OV = 1,
    #[db_value = "Határidős ügylet leszállításos teljesítése"]
    TM = 2,
    #[db_value = "Normál spot üzlet"]
    XX = 3,
}

#[derive(Debug, DbEnum)]
pub enum TransactionCompound
//sfs
{
    #[db_value = "Nem treasury által kötött tranzakciók összevont lejelentésekor"]
    BO = 0,
    #[db_value = "Nem treasury által kötött tranzakciók tételes lejelentésekor"]
    BT = 1,
    #[db_value = "Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan"]
    F = 2,
    #[db_value = "5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor"]
    O = 3,
    #[db_value = "Egyéb"]
    XX = 4,
}

#[derive(Debug, DbEnum)]
pub enum TechnFlag
//sfs
{
    #[db_value = "Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén"]
    E = 0,
    #[db_value = "Technikai ügyletek, nem valódi"]
    TH = 1,
    #[db_value = "Egyéb, tényleges üzlet"]
    XX = 2,
}

#[derive(Debug, DbEnum)]
pub enum MarginAccount
//sfs
{
    #[db_value = "Kapcsolódódik hozzá letéti számla"]
    L = 0,
    #[db_value = "Nincs hozzá letéti számla"]
    XX = 1,
}

#[derive(Debug, DbEnum)]
pub enum MaturityType
//f - sec
{
    #[db_value = "H-Hosszú"]
    H = 0,
    #[db_value = "S-Rövid:spot napon túl"]
    S = 1,
}

#[derive(Debug, DbEnum)]
pub enum Otc
//forward swap
{
    #[db_value = "Nem tőzsdei üzlet"]
    O,
    #[db_value = "Tőzsdén kötött üzlet"]
    T,
}
