-- What the `blue_eel` tenant's admins call people, and the name on an open
-- request (standards decision 0056), from
-- auth_sdk_authz::access::Sql::add_labels.
ALTER TABLE blue_eel_access_requests ADD COLUMN name TEXT;
ALTER TABLE blue_eel_appointments ADD COLUMN label TEXT;
-- The same for a share: the name while it waits, then what a guardian calls
-- the expert or educator. Both may be empty, so the version before still
-- works.
ALTER TABLE blue_eel_grant_requests ADD COLUMN name TEXT;
ALTER TABLE blue_eel_access_grants ADD COLUMN label TEXT;
