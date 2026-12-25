-- Which version of the expert agreement each expert accepted
-- (../../docs/privacy/expert-agreement.toml, standards decision 0057).
-- Everyone who accepted it before versions were kept has none, which
-- counts as an older one: they are asked again at their next visit.
ALTER TABLE blue_eel_expert_asks ADD COLUMN agreement INTEGER;
