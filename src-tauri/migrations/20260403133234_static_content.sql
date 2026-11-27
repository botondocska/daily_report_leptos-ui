-- Add migration script here
CREATE TABLE IF NOT EXISTS foreign_exchange_holiday (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    currency_iso TEXT NOT NULL,
    holiday TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (currency_iso) REFERENCES currency(iso),
    UNIQUE(currency_iso, holiday)
) STRICT;

CREATE TABLE IF NOT EXISTS file_path (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    path TEXT NOT NULL,
    file_name TEXT NOT NULL,
    file_type TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
) STRICT;

CREATE TABLE IF NOT EXISTS rate (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    currency_iso TEXT NOT NULL,
    exchange_rate REAL NOT NULL,
    unit INTEGER NOT NULL,
    npj_unit INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS app_setting (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    report_date TEXT NOT NULL,
    next_report_date TEXT NOT NULL,
    bank_id TEXT NOT NULL,
    bank_name TEXT NOT NULL,
    base_equity REAL NOT NULL,
    max_rate_diff REAL NOT NULL,
    max_rate_change_diff REAL NOT NULL,
    process_state TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
) STRICT;

INSERT INTO app_setting (report_date, next_report_date, bank_id, bank_name, base_equity, max_rate_diff, max_rate_change_diff, process_state)
SELECT date('now'), date('now', '+1 day'), 'MNB', 'Magyar Nemzeti Bank', 1000000.0, 0.05, 0.02, 'initial'
WHERE NOT EXISTS (SELECT 1 FROM app_setting);