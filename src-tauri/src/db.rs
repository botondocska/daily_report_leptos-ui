use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};
use std::str::FromStr;

pub type DbPool = Pool<Sqlite>;

async fn build_pool(db_path: &str, create_if_missing: bool) -> Result<DbPool, sqlx::Error> {
    let db_url = format!("sqlite:{}", db_path);
    let opts = SqliteConnectOptions::from_str(&db_url)?.create_if_missing(create_if_missing);

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opts)
        .await
}

async fn validate_database(pool: &DbPool) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM _sqlx_migrations WHERE description LIKE 'daily report init'",
    )
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0
}

pub async fn create_db(db_path: &str) -> Result<DbPool, String> {
    if std::path::Path::new(db_path).exists() {
        return Err(format!(
            "File already exists: {}. Either try connecting, or delete the file.",
            db_path
        ));
    }

    let pool = build_pool(db_path, true).await.map_err(|e| e.to_string())?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(pool)
}

pub async fn connect_db(db_path: &str) -> Result<(DbPool, usize), String> {
    if !std::path::Path::new(db_path).exists() {
        return Err(format!(
            "File does not exist: {}. Either try creating a database, or use a different file.",
            db_path
        ));
    }

    let pool = build_pool(db_path, false)
        .await
        .map_err(|e| e.to_string())?;

    if !validate_database(&pool).await {
        return Err("Not a recognized database. This file was not created by this app.".into());
    }

    let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| e.to_string())?;

    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .unwrap_or(0);

    Ok((pool, (after - before).max(0) as usize))
}