-- What release 5.12.8 (database layout 18) has that layout 13 does not.
--
-- schema.sql is layout 13, from the v5.8.30 source. There is no source
-- for 5.12.8, so every table, column, length and starting value here was
-- read from the 5.12.8 program itself: docs/legacy/layout-18.md says how.
-- The comment on each column is the legacy column name, with its text
-- length or "(Currency)", as in schema.sql.
--
-- Left out on purpose: "Payments Grid Usage" (255), which the old
-- program only filled and cleared while it drew a grid.
--
-- Six legacy text columns grew from 30 to 255 characters in this layout:
-- Orders Product, Shade and Size, and Products Description, Shade Color
-- Fragrance and Size. SQLite text has no length, so nothing changes here.

-- A customer. A new one starts as F, English, "No Picture".
ALTER TABLE customers ADD COLUMN gender TEXT NOT NULL DEFAULT 'F'; -- Customers Gender (1)
ALTER TABLE customers ADD COLUMN language TEXT NOT NULL DEFAULT 'English'; -- Customers Language (255)
ALTER TABLE customers ADD COLUMN picture_url TEXT NOT NULL DEFAULT 'No Picture'; -- Customers Picture URL (255)

-- A saved order row.
ALTER TABLE orders ADD COLUMN notes TEXT NOT NULL DEFAULT ''; -- Orders Notes (255)
ALTER TABLE orders ADD COLUMN special_price INTEGER NOT NULL DEFAULT 0; -- Orders Special Price (Currency)
ALTER TABLE orders ADD COLUMN bo_message_original TEXT NOT NULL DEFAULT ''; -- Orders BO Message Original (50)
ALTER TABLE orders ADD COLUMN delivered TEXT NOT NULL DEFAULT 'N'; -- Orders Delivered (1)

-- A product in a campaign's catalog.
ALTER TABLE products ADD COLUMN notes TEXT NOT NULL DEFAULT ''; -- Products Notes (255)
ALTER TABLE products ADD COLUMN special_price INTEGER NOT NULL DEFAULT 0; -- Products Special Price (Currency)

-- The settings row.
ALTER TABLE options ADD COLUMN rep_state TEXT NOT NULL DEFAULT ''; -- Options Rep State (50)
ALTER TABLE options ADD COLUMN rep_zip TEXT NOT NULL DEFAULT ''; -- Options Rep Zip (10)
ALTER TABLE options ADD COLUMN rep_country TEXT NOT NULL DEFAULT ''; -- Options Rep Country (2)
ALTER TABLE options ADD COLUMN points_title1 TEXT NOT NULL DEFAULT 'Points 1'; -- Options Points Title1 (20)
ALTER TABLE options ADD COLUMN points_title2 TEXT NOT NULL DEFAULT 'Points 2'; -- Options Points Title2 (20)
ALTER TABLE options ADD COLUMN points_title3 TEXT NOT NULL DEFAULT 'Points 3'; -- Options Points Title3 (20)
ALTER TABLE options ADD COLUMN points_title4 TEXT NOT NULL DEFAULT 'Points 4'; -- Options Points Title4 (20)
ALTER TABLE options ADD COLUMN points_title5 TEXT NOT NULL DEFAULT 'Points 5'; -- Options Points Title5 (20)
ALTER TABLE options ADD COLUMN points_title6 TEXT NOT NULL DEFAULT 'Points 6'; -- Options Points Title6 (20)
ALTER TABLE options ADD COLUMN points_title7 TEXT NOT NULL DEFAULT 'Points 7'; -- Options Points Title7 (20)
ALTER TABLE options ADD COLUMN points_title8 TEXT NOT NULL DEFAULT 'Points 8'; -- Options Points Title8 (20)
ALTER TABLE options ADD COLUMN points_title9 TEXT NOT NULL DEFAULT 'Points 9'; -- Options Points Title9 (20)
ALTER TABLE options ADD COLUMN baseline_price_update_flag TEXT NOT NULL DEFAULT 'N'; -- Options Baseline Price Update Flag (1)

-- Stock the representative keeps at home. A row is either stock on hand
-- (qty above 0, nothing sold) or a sale from stock (sold_to_qty above 0,
-- with who bought it and in which campaign). The legacy table has no key.
CREATE TABLE inventory (
    catalog_number TEXT NOT NULL DEFAULT '', -- Inventory Catalog Number (10)
    description TEXT NOT NULL DEFAULT '', -- Inventory Description (255)
    shade_color_fragrance TEXT NOT NULL DEFAULT '', -- Inventory Shade Color Fragrance (255)
    size TEXT NOT NULL DEFAULT '', -- Inventory Size (255)
    notes TEXT NOT NULL DEFAULT '', -- Inventory Notes (255)
    category TEXT NOT NULL DEFAULT '', -- Inventory Category (255)
    price INTEGER NOT NULL DEFAULT 0, -- Inventory Price (Currency)
    qty INTEGER NOT NULL DEFAULT 0, -- Inventory Qty
    storage_location TEXT NOT NULL DEFAULT '', -- Inventory Storage Location (255)
    sold_to_name TEXT NOT NULL DEFAULT '', -- Inventory Sold To Name (255)
    sold_to_qty INTEGER NOT NULL DEFAULT 0, -- Inventory Sold To Qty
    sold_to_campaign_year INTEGER NOT NULL DEFAULT 0, -- Inventory Sold To Campaign Year
    sold_to_campaign_number INTEGER NOT NULL DEFAULT 0, -- Inventory Sold to Campaign Number
    delete_flag INTEGER NOT NULL DEFAULT 0 -- Inventory Delete Flag
) STRICT;

-- The invoice's words in another language. The legacy table has no key.
CREATE TABLE translations (
    language TEXT NOT NULL DEFAULT '', -- Translations Language (255)
    key INTEGER NOT NULL DEFAULT 0, -- Translations Key
    description TEXT NOT NULL DEFAULT '', -- Translations Description (255)
    female TEXT NOT NULL DEFAULT '', -- Translations Female (255)
    male TEXT NOT NULL DEFAULT '' -- Translations Male (255)
) STRICT;

-- Which version of the program opened the database, and when. The
-- legacy table is named ExeHistory and has no key.
CREATE TABLE exe_history (
    run_date TEXT, -- RunDate
    exe_version TEXT NOT NULL DEFAULT '', -- ExeVersion (255)
    db_version TEXT NOT NULL DEFAULT '', -- DbVersion (255)
    comments TEXT NOT NULL DEFAULT '' -- Comments (255)
) STRICT;
