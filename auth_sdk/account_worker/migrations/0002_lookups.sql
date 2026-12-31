-- The product's own tables, from product_db::migration.
CREATE TABLE IF NOT EXISTS lookups (
  day INTEGER NOT NULL,
  product TEXT NOT NULL,
  reason TEXT NOT NULL,
  n INTEGER NOT NULL,
  PRIMARY KEY (day, product, reason)
);
CREATE TABLE IF NOT EXISTS turns (
  n INTEGER NOT NULL,
  at INTEGER NOT NULL,
  PRIMARY KEY (n)
);
