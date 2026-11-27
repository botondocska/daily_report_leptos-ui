-- Add migration script here
CREATE TABLE IF NOT EXISTS currency (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    iso TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL,
    unit REAL NOT NULL,
    npj_unit REAL NOT NULL,
    mnb_standard TEXT NOT NULL CHECK (mnb_standard IN ('igen', 'nem')),
    download_key TEXT NOT NULL,
    download_unit REAL NOT NULL,

    created_at TEXT NOT NULL DEFAULT (datetime('now'))
) STRICT;

CREATE TABLE IF NOT EXISTS partner (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    partner_id TEXT NOT NULL UNIQUE,
    partner_name TEXT NOT NULL,
    bank_to_bank TEXT NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    is_domestic  TEXT NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    giro INTEGER NOT NULL,
    currency_iso TEXT NOT NULL,
    swift TEXT NOT NULL,
    telephone_number TEXT NOT NULL,
    city TEXT NOT NULL,
    postal_code TEXT NOT NULL,
    address TEXT NOT NULL,
    contact TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS data_inter_bank_b_and_ps (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    value_date TEXT NOT NULL,
    partner_id TEXT NOT NULL,
    ref_num TEXT NOT NULL,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('Felvét', 'Felvét törlesztés', 'Kihelyezés', 'Kihelyezés visszahívás')),
    currency_iso TEXT NOT NULL,
    amount REAL NOT NULL CHECK (amount > 0),
    maturity_date TEXT NOT NULL,
    maturity_type TEXT NOT NULL CHECK (maturity_type IN ('H-Hosszú', 'R-Rövid')),    
    is_domestic  TEXT NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (partner_id)  REFERENCES partner(partner_id),
    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS data_other_bank_b_and_ps (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    bank_to_bank TEXT NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    value_date TEXT NOT NULL,
    partner_id TEXT NOT NULL,
    ref_num TEXT NOT NULL,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('Felvét', 'Felvét törlesztés', 'Kihelyezés', 'Kihelyezés visszahívás')),
    currency_iso TEXT NOT NULL,
    amount REAL NOT NULL CHECK (amount > 0),
    maturity_date TEXT NOT NULL,
    maturity_type TEXT NOT NULL CHECK (maturity_type IN ('H-Hosszú', 'R-Rövid')),    
    is_domestic  TEXT NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (partner_id)  REFERENCES partner(partner_id),
    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS arch_inter_bank_b_and_ps (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id INTEGER NOT NULL,
    report_date TEXT NOT NULL,
    value_date TEXT NOT NULL,
    partner_id TEXT NOT NULL,
    ref_num TEXT NOT NULL,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('Felvét', 'Felvét törlesztés', 'Kihelyezés', 'Kihelyezés visszahívás')),
    currency_iso TEXT NOT NULL,
    amount REAL NOT NULL CHECK (amount > 0),
    maturity_date TEXT NOT NULL,
    maturity_type TEXT NOT NULL CHECK (maturity_type IN ('H-Hosszú', 'R-Rövid')),    
    is_domestic  TEXT NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),

    UNIQUE (id, report_date)
    FOREIGN KEY (partner_id)  REFERENCES partner(partner_id),
    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS arch_other_bank_b_and_ps (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id INTEGER NOT NULL,
    report_date TEXT NOT NULL,
    bank_to_bank TEXT NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    value_date TEXT NOT NULL,
    partner_id TEXT NOT NULL,
    ref_num TEXT NOT NULL,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('Felvét', 'Felvét törlesztés', 'Kihelyezés', 'Kihelyezés visszahívás')),
    currency_iso TEXT NOT NULL,
    amount REAL NOT NULL CHECK (amount > 0),
    maturity_date TEXT NOT NULL,
    maturity_type TEXT NOT NULL CHECK (maturity_type IN ('H-Hosszú', 'R-Rövid')),    
    is_domestic  TEXT NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),

    UNIQUE (id, report_date),
    FOREIGN KEY (partner_id)  REFERENCES partner(partner_id),
    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS data_forwards (
    id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    event_type TEXT NOT NULL CHECK (event_type IN ('OE-Opció eladás/kiírás -kötelezettség', 'OV-Opció vétel -jog', 'TM-Termin')),
    value_date TEXT NOT NULL,
    bought_currency_iso TEXT NOT NULL,
    buy_amount REAL NOT NULL CHECK (buy_amount > 0),
    sold_currency_iso TEXT NOT NULL,
    sell_amount REAL NOT NULL CHECK (sell_amount > 0),
    partner_id TEXT NOT NULL,
    is_domestic  TEXT NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    bank_to_bank TEXT NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    ref_num TEXT,
    otc TEXT NOT NULL CHECK (otc IN ('Nem tőzsdei üzlet', 'Tőzsdén kötött üzlet')),
    maturity_type TEXT NOT NULL CHECK (maturity_type IN ('H-Hosszú', 'S-Rövid:spot napon túl')),
    option_fee REAL NOT NULL,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('Eredeti', 'Módosító', 'Törlő')),
    spot_type TEXT NOT NULL CHECK (spot_type IN ('Eladási opciós ügylet lehívása', 'Vételi opciós ügylet lehívása', 'Határidős ügylet leszállításos teljesítése', 'Normál spot üzlet')),
    transaction_compound TEXT NOT NULL CHECK (transaction_compound IN (
        'Nem treasury által kötött tranzakciók összevont lejelentésekor',
        'Nem treasury által kötött tranzakciók tételes lejelentésekor',
        'Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan',
        '5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor',
        'Egyéb')),
    techn_flag TEXT NOT NULL CHECK (techn_flag IN (
        'Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén',
        'Technikai ügyletek, nem valódi',
        'Egyéb, tényleges üzlet')),
    margin_account TEXT NOT NULL CHECK (margin_account IN ('Kapcsolódódik hozzá letéti számla', 'Nincs hozzá letéti számla')),
    time_stamp TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (bought_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (sold_currency_iso)   REFERENCES currency(iso),
    FOREIGN KEY (partner_id)         REFERENCES partner(partner_id)
) STRICT;

CREATE TABLE IF NOT EXISTS arch_forwards (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id INTEGER NOT NULL,
    report_date TEXT NOT NULL,
    event_type TEXT NOT NULL CHECK (event_type IN ('OE-Opció eladás/kiírás -kötelezettség', 'OV-Opció vétel -jog', 'TM-Termin')),
    value_date TEXT NOT NULL,
    bought_currency_iso TEXT NOT NULL,
    buy_amount REAL NOT NULL CHECK (buy_amount > 0),
    sold_currency_iso TEXT NOT NULL,
    sell_amount REAL NOT NULL CHECK (sell_amount > 0),
    partner_id TEXT NOT NULL,
    is_domestic  TEXT NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    bank_to_bank TEXT NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    ref_num TEXT,
    otc TEXT NOT NULL CHECK (otc IN ('Nem tőzsdei üzlet', 'Tőzsdén kötött üzlet')),
    maturity_type TEXT NOT NULL CHECK (maturity_type IN ('H-Hosszú', 'S-Rövid:spot napon túl')),
    option_fee REAL NOT NULL,
    transaction_type TEXT NOT NULL CHECK (transaction_type IN ('Eredeti', 'Módosító', 'Törlő')),
    spot_type TEXT NOT NULL CHECK (spot_type IN ('Eladási opciós ügylet lehívása', 'Vételi opciós ügylet lehívása', 'Határidős ügylet leszállításos teljesítése', 'Normál spot üzlet')),
    transaction_compound TEXT NOT NULL CHECK (transaction_compound IN (
        'Nem treasury által kötött tranzakciók összevont lejelentésekor',
        'Nem treasury által kötött tranzakciók tételes lejelentésekor',
        'Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan',
        '5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor',
        'Egyéb')),
    techn_flag TEXT NOT NULL CHECK (techn_flag IN (
        'Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén',
        'Technikai ügyletek, nem valódi',
        'Egyéb, tényleges üzlet')),
    margin_account TEXT NOT NULL CHECK (margin_account IN ('Kapcsolódódik hozzá letéti számla', 'Nincs hozzá letéti számla')),
    time_stamp TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    
    UNIQUE (id, report_date),
    FOREIGN KEY (bought_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (sold_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (partner_id) REFERENCES partner(partner_id)
) STRICT;

CREATE TABLE IF NOT EXISTS data_securities (
    id               INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    value_date       TEXT    NOT NULL,
    transaction_type TEXT    NOT NULL CHECK (transaction_type IN ('Eladás', 'Kibocsátás', 'Lejárat', 'Vétel')),
    is_domestic      TEXT    NOT NULL CHECK (is_domestic IN ('Belföldi', 'Külföldi')),
    currency_iso     TEXT    NOT NULL,
    security_type    TEXT    NOT NULL CHECK (security_type IN ('Egyéb', 'Kötvény', 'Részvény')),
    issuer           TEXT    NOT NULL CHECK (issuer IN ('Idegen', 'Saját')),
    maturity_type    TEXT    NOT NULL CHECK (maturity_type IN ('H-Hosszú', 'S-Rövid:spot napon túl')),
    amount           REAL    NOT NULL CHECK (amount > 0),
    maturity_date    TEXT    NOT NULL,
    ref_num          TEXT,                        
    created_at       TEXT    NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS arch_securities (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id               INTEGER NOT NULL,
    report_date      TEXT    NOT NULL,
    value_date       TEXT    NOT NULL,
    transaction_type TEXT    NOT NULL CHECK (transaction_type IN ('Eladás', 'Kibocsátás', 'Lejárat', 'Vétel')),
    is_domestic      TEXT    NOT NULL CHECK (is_domestic IN ('Belföldi', 'Külföldi')),
    currency_iso     TEXT    NOT NULL,
    security_type    TEXT    NOT NULL CHECK (security_type IN ('Egyéb', 'Kötvény', 'Részvény')),
    issuer           TEXT    NOT NULL CHECK (issuer IN ('Idegen', 'Saját')),
    maturity_type    TEXT    NOT NULL CHECK (maturity_type IN ('H-Hosszú', 'S-Rövid:spot napon túl')),
    amount           REAL    NOT NULL CHECK (amount > 0),
    maturity_date    TEXT    NOT NULL,
    ref_num          TEXT,
    created_at       TEXT    NOT NULL DEFAULT (datetime('now')),

    UNIQUE (id, report_date),
    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS data_spots (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    value_date           TEXT    NOT NULL,
    partner_id           TEXT    NOT NULL,
    bought_currency_iso  TEXT    NOT NULL,
    buy_amount           REAL    NOT NULL CHECK (buy_amount > 0),
    sold_currency_iso    TEXT    NOT NULL,
    sell_amount          REAL    NOT NULL CHECK (sell_amount > 0),
    is_domestic          TEXT    NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    bank_to_bank         TEXT    NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    ref_num              TEXT,
    transaction_type     TEXT    NOT NULL CHECK (transaction_type IN ('Eredeti', 'Módosító', 'Törlő')),
    spot_type            TEXT    NOT NULL CHECK (spot_type IN ('Eladási opciós ügylet lehívása', 'Vételi opciós ügylet lehívása', 'Határidős ügylet leszállításos teljesítése', 'Normál spot üzlet')),
    transaction_compound TEXT    NOT NULL CHECK (transaction_compound IN (
        'Nem treasury által kötött tranzakciók összevont lejelentésekor',
        'Nem treasury által kötött tranzakciók tételes lejelentésekor',
        'Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan',
        '5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor',
        'Egyéb')),
    techn_flag           TEXT    NOT NULL CHECK (techn_flag IN (
        'Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén',
        'Technikai ügyletek, nem valódi',
        'Egyéb, tényleges üzlet')),
    margin_account       TEXT    NOT NULL CHECK (margin_account IN ('Kapcsolódódik hozzá letéti számla', 'Nincs hozzá letéti számla')),
    time_stamp           TEXT,
    created_at           TEXT    NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (bought_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (sold_currency_iso)   REFERENCES currency(iso),
    FOREIGN KEY (partner_id)         REFERENCES partner(partner_id)
) STRICT;


CREATE TABLE IF NOT EXISTS arch_spots (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id                   INTEGER NOT NULL,
    report_date          TEXT    NOT NULL,
    value_date           TEXT    NOT NULL,
    partner_id           TEXT    NOT NULL,
    bought_currency_iso  TEXT    NOT NULL,
    buy_amount           REAL    NOT NULL CHECK (buy_amount > 0),
    sold_currency_iso    TEXT    NOT NULL,
    sell_amount          REAL    NOT NULL CHECK (sell_amount > 0),
    is_domestic          TEXT    NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    bank_to_bank         TEXT    NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    ref_num              TEXT,
    transaction_type     TEXT    NOT NULL CHECK (transaction_type IN ('Eredeti', 'Módosító', 'Törlő')),
    spot_type            TEXT    NOT NULL CHECK (spot_type IN ('Eladási opciós ügylet lehívása', 'Vételi opciós ügylet lehívása', 'Határidős ügylet leszállításos teljesítése', 'Normál spot üzlet')),
    transaction_compound TEXT    NOT NULL CHECK (transaction_compound IN (
        'Nem treasury által kötött tranzakciók összevont lejelentésekor',
        'Nem treasury által kötött tranzakciók tételes lejelentésekor',
        'Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan',
        '5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor',
        'Egyéb')),
    techn_flag           TEXT    NOT NULL CHECK (techn_flag IN (
        'Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén',
        'Technikai ügyletek, nem valódi',
        'Egyéb, tényleges üzlet')),
    margin_account       TEXT    NOT NULL CHECK (margin_account IN ('Kapcsolódódik hozzá letéti számla', 'Nincs hozzá letéti számla')),
    time_stamp           TEXT,
    created_at           TEXT    NOT NULL DEFAULT (datetime('now')),

    UNIQUE (id, report_date),
    FOREIGN KEY (bought_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (sold_currency_iso)   REFERENCES currency(iso),
    FOREIGN KEY (partner_id)         REFERENCES partner(partner_id)
) STRICT;


CREATE TABLE IF NOT EXISTS open_spots (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id                   INTEGER NOT NULL,
    report_date          TEXT    NOT NULL,
    value_date           TEXT    NOT NULL,
    partner_id           TEXT    NOT NULL,
    bought_currency_iso  TEXT    NOT NULL,
    buy_amount           REAL    NOT NULL CHECK (buy_amount > 0),
    sold_currency_iso    TEXT    NOT NULL,
    sell_amount          REAL    NOT NULL CHECK (sell_amount > 0),
    is_domestic          TEXT    NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    bank_to_bank         TEXT    NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    ref_num              TEXT,
    transaction_type     TEXT    NOT NULL CHECK (transaction_type IN ('Eredeti', 'Módosító', 'Törlő')),
    spot_type            TEXT    NOT NULL CHECK (spot_type IN ('Eladási opciós ügylet lehívása', 'Vételi opciós ügylet lehívása', 'Határidős ügylet leszállításos teljesítése', 'Normál spot üzlet')),
    transaction_compound TEXT    NOT NULL CHECK (transaction_compound IN (
        'Nem treasury által kötött tranzakciók összevont lejelentésekor',
        'Nem treasury által kötött tranzakciók tételes lejelentésekor',
        'Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan',
        '5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor',
        'Egyéb')),
    techn_flag           TEXT    NOT NULL CHECK (techn_flag IN (
        'Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén',
        'Technikai ügyletek, nem valódi',
        'Egyéb, tényleges üzlet')),
    margin_account       TEXT    NOT NULL CHECK (margin_account IN ('Kapcsolódódik hozzá letéti számla', 'Nincs hozzá letéti számla')),
    time_stamp           TEXT,
    created_at           TEXT    NOT NULL DEFAULT (datetime('now')),

    UNIQUE (id, report_date),
    FOREIGN KEY (bought_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (sold_currency_iso)   REFERENCES currency(iso),
    FOREIGN KEY (partner_id)         REFERENCES partner(partner_id)
) STRICT;

CREATE TABLE IF NOT EXISTS data_stocks (
    id           INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    value_date   TEXT    NOT NULL,
    amount       REAL    NOT NULL CHECK (amount > 0),
    is_domestic  TEXT    NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    currency_iso TEXT    NOT NULL,
    stock_title TEXT NOT NULL CHECK (stock_title IN (
        'Fel nem használt alaptőke',
        'Egyéb likvid eszközök',
        'Egyéb likvid források',
        'Banki loro állomány',
        'Egyéb loro állomány',
        'Nostro állomány',
        'Pénztári valutakészlet',
        'Netto határidős pozíció',
        'Garanciák pozíciója',
        'Opciós pozíció',
        'Egyéb jövőbeli pozíció')),
    created_at   TEXT    NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS arch_stocks (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id           INTEGER NOT NULL,
    report_date  TEXT    NOT NULL,
    value_date   TEXT    NOT NULL,
    amount       REAL    NOT NULL CHECK (amount > 0),
    is_domestic  TEXT    NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    currency_iso TEXT    NOT NULL,
    stock_title TEXT NOT NULL CHECK (stock_title IN (
        'Fel nem használt alaptőke',
        'Egyéb likvid eszközök',
        'Egyéb likvid források',
        'Banki loro állomány',
        'Egyéb loro állomány',
        'Nostro állomány',
        'Pénztári valutakészlet',
        'Netto határidős pozíció',
        'Garanciák pozíciója',
        'Opciós pozíció',
        'Egyéb jövőbeli pozíció')),
    created_at   TEXT    NOT NULL DEFAULT (datetime('now')),
    UNIQUE (id, report_date),
    FOREIGN KEY (currency_iso) REFERENCES currency(iso)
) STRICT;

CREATE TABLE IF NOT EXISTS data_swaps (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    value_date           TEXT    NOT NULL,
    partner_id           TEXT    NOT NULL,
    bought_currency_iso  TEXT    NOT NULL,
    buy_amount           REAL    NOT NULL CHECK (buy_amount > 0),
    sold_currency_iso    TEXT    NOT NULL,
    sell_amount          REAL    NOT NULL CHECK (sell_amount > 0),
    is_domestic          TEXT    NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    bank_to_bank         TEXT    NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    ref_num              TEXT,
    transaction_type     TEXT    NOT NULL CHECK (transaction_type IN ('Eredeti', 'Módosító', 'Törlő')),
    spot_type            TEXT    NOT NULL CHECK (spot_type IN ('Eladási opciós ügylet lehívása', 'Vételi opciós ügylet lehívása', 'Határidős ügylet leszállításos teljesítése', 'Normál spot üzlet')),
    transaction_compound TEXT    NOT NULL CHECK (transaction_compound IN (
        'Nem treasury által kötött tranzakciók összevont lejelentésekor',
        'Nem treasury által kötött tranzakciók tételes lejelentésekor',
        'Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan',
        '5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor',
        'Egyéb')),
    techn_flag           TEXT    NOT NULL CHECK (techn_flag IN (
        'Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén',
        'Technikai ügyletek, nem valódi',
        'Egyéb, tényleges üzlet')),
    margin_account       TEXT    NOT NULL CHECK (margin_account IN ('Kapcsolódódik hozzá letéti számla', 'Nincs hozzá letéti számla')),
    time_stamp           TEXT,

    -- Swap fields
    maturity_date        TEXT    NOT NULL,
    sws_type             TEXT    NOT NULL CHECK (sws_type IN ('R-spot napon belül', 'S-spot napon túl')),
    otc                  TEXT    NOT NULL CHECK (otc IN ('Nem tőzsdei üzlet', 'Tőzsdén kötött üzlet')),
    buy_sw               REAL    NOT NULL ,
    sell_sw              REAL    NOT NULL,
    swt_type             TEXT    NOT NULL CHECK (swt_type IN ('R-spot napon belül', 'S-spot napon túl', 'H-Hosszú')),
    created_at           TEXT    NOT NULL DEFAULT (datetime('now')),

    FOREIGN KEY (bought_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (sold_currency_iso)   REFERENCES currency(iso),
    FOREIGN KEY (partner_id)          REFERENCES partner(partner_id)
) STRICT;

CREATE TABLE IF NOT EXISTS open_swaps (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id                   INTEGER NOT NULL,
    report_date          TEXT    NOT NULL,
    value_date           TEXT    NOT NULL,
    partner_id           TEXT    NOT NULL,
    bought_currency_iso  TEXT    NOT NULL,
    buy_amount           REAL    NOT NULL CHECK (buy_amount > 0),
    sold_currency_iso    TEXT    NOT NULL,
    sell_amount          REAL    NOT NULL CHECK (sell_amount > 0),
    is_domestic          TEXT    NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    bank_to_bank         TEXT    NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    ref_num              TEXT,
    transaction_type     TEXT    NOT NULL CHECK (transaction_type IN ('Eredeti', 'Módosító', 'Törlő')),
    spot_type            TEXT    NOT NULL CHECK (spot_type IN ('Eladási opciós ügylet lehívása', 'Vételi opciós ügylet lehívása', 'Határidős ügylet leszállításos teljesítése', 'Normál spot üzlet')),
    transaction_compound TEXT    NOT NULL CHECK (transaction_compound IN (
        'Nem treasury által kötött tranzakciók összevont lejelentésekor',
        'Nem treasury által kötött tranzakciók tételes lejelentésekor',
        'Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan',
        '5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor',
        'Egyéb')),
    techn_flag           TEXT    NOT NULL CHECK (techn_flag IN (
        'Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén',
        'Technikai ügyletek, nem valódi',
        'Egyéb, tényleges üzlet')),
    margin_account       TEXT    NOT NULL CHECK (margin_account IN ('Kapcsolódódik hozzá letéti számla', 'Nincs hozzá letéti számla')),
    time_stamp           TEXT,

    -- Swap fields
    maturity_date        TEXT    NOT NULL,
    sws_type             TEXT    NOT NULL CHECK (sws_type IN ('R-spot napon belül', 'S-spot napon túl')),
    otc                  TEXT    NOT NULL CHECK (otc IN ('Nem tőzsdei üzlet', 'Tőzsdén kötött üzlet')),
    buy_sw               REAL    NOT NULL ,
    sell_sw              REAL    NOT NULL,
    swt_type             TEXT    NOT NULL CHECK (swt_type IN ('R-spot napon belül', 'S-spot napon túl', 'H-Hosszú')),
    created_at           TEXT    NOT NULL DEFAULT (datetime('now')),

    UNIQUE (id, report_date),
    FOREIGN KEY (bought_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (sold_currency_iso)   REFERENCES currency(iso),
    FOREIGN KEY (partner_id)          REFERENCES partner(partner_id)
) STRICT;

CREATE TABLE IF NOT EXISTS arch_swaps (
    arch_id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    id                   INTEGER NOT NULL,
    report_date          TEXT    NOT NULL,
    value_date           TEXT    NOT NULL,
    partner_id           TEXT    NOT NULL,
    bought_currency_iso  TEXT    NOT NULL,
    buy_amount           REAL    NOT NULL CHECK (buy_amount > 0),
    sold_currency_iso    TEXT    NOT NULL,
    sell_amount          REAL    NOT NULL CHECK (sell_amount > 0),
    is_domestic          TEXT    NOT NULL CHECK (is_domestic  IN ('Belföldi', 'Külföldi')),
    bank_to_bank         TEXT    NOT NULL CHECK (bank_to_bank IN ('Bankközi', 'Egyéb')),
    ref_num              TEXT,
    transaction_type     TEXT    NOT NULL CHECK (transaction_type IN ('Eredeti', 'Módosító', 'Törlő')),
    spot_type            TEXT    NOT NULL CHECK (spot_type IN ('Eladási opciós ügylet lehívása', 'Vételi opciós ügylet lehívása', 'Határidős ügylet leszállításos teljesítése', 'Normál spot üzlet')),
    transaction_compound TEXT    NOT NULL CHECK (transaction_compound IN (
        'Nem treasury által kötött tranzakciók összevont lejelentésekor',
        'Nem treasury által kötött tranzakciók tételes lejelentésekor',
        'Ha az adatszolgáltató a tranzakciónak csak a forint oldali összegét tünteti fel pontosan',
        '5 millió forint alatti, treasury által kötött ügyletek összevont lejelentésekor',
        'Egyéb')),
    techn_flag           TEXT    NOT NULL CHECK (techn_flag IN (
        'Állományi adatként lejelentett deviza eredmény forintosításához kapcsolódó konverzió esetén',
        'Technikai ügyletek, nem valódi',
        'Egyéb, tényleges üzlet')),
    margin_account       TEXT    NOT NULL CHECK (margin_account IN ('Kapcsolódódik hozzá letéti számla', 'Nincs hozzá letéti számla')),
    time_stamp           TEXT,

    -- Swap fields
    maturity_date        TEXT    NOT NULL,
    sws_type             TEXT    NOT NULL CHECK (sws_type IN ('R-spot napon belül', 'S-spot napon túl')),
    otc                  TEXT    NOT NULL CHECK (otc IN ('Nem tőzsdei üzlet', 'Tőzsdén kötött üzlet')),
    buy_sw               REAL    NOT NULL ,
    sell_sw              REAL    NOT NULL,
    swt_type             TEXT    NOT NULL CHECK (swt_type IN ('R-spot napon belül', 'S-spot napon túl', 'H-Hosszú')),
    created_at           TEXT    NOT NULL DEFAULT (datetime('now')),

    UNIQUE (id, report_date),
    FOREIGN KEY (bought_currency_iso) REFERENCES currency(iso),
    FOREIGN KEY (sold_currency_iso)   REFERENCES currency(iso),
    FOREIGN KEY (partner_id)          REFERENCES partner(partner_id)
) STRICT;