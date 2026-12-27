-- The `bear_down` tenant's access tables keep no email once a request is
-- answered (standards decision 0056), from
-- auth_sdk_authz::access::Sql::emails_to_labels. Only for empty tables.
ALTER TABLE bear_down_access_requests ADD COLUMN name TEXT;
ALTER TABLE bear_down_appointments ADD COLUMN label TEXT;
ALTER TABLE bear_down_appointments DROP COLUMN email;
