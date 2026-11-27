use crate::models::db_models::foreign_exchange_holiday::{
    ForeignExchangeHoliday, ForeignExchangeHolidayDto, ForeignExchangeHolidayRow,
};

pub async fn get_holidays_for_currency(
    pool: &sqlx::SqlitePool,
    currency_iso: &str,
) -> Result<Vec<ForeignExchangeHolidayDto>, String> {
    let rows = sqlx::query_as!(
        ForeignExchangeHolidayRow,
        r#"SELECT id, currency_iso, holiday
           FROM foreign_exchange_holiday
           WHERE currency_iso = ?"#,
        currency_iso
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    rows.into_iter()
        .map(|r| ForeignExchangeHoliday::try_from(r).map(ForeignExchangeHolidayDto::from))
        .collect()
}
