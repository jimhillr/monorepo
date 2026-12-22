// Generated from authz/flags.toml by auth_sdk_authz::flags::codegen. Don't edit.
pub const DECLARED: &[::auth_sdk::flags::Declared] = &[
    ::auth_sdk::flags::Declared { key: "sponsor", choices: &["off", "on"], default: "off" },
    ::auth_sdk::flags::Declared { key: "theme", choices: &["classic", "earthy", "bright"], default: "classic" },
];
pub static READER: ::auth_sdk::flags::ApiReader = ::auth_sdk::flags::ApiReader::new(DECLARED);
