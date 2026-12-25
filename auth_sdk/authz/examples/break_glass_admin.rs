//! Prints the break-glass migration that removes every admin of an app
//! whose admins can't sign in any more
//! (`auth_sdk/docs/runbooks/break-glass-admin.md`):
//!
//! ```bash
//! cargo run --quiet --features levels --example break_glass_admin -- \
//!   <tenant> <newest history id> <its hash>
//! ```

use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};

use auth_sdk_authz::access::Sql;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [tenant, id, hash] = &args[..] else {
        return Err("usage: break_glass_admin <tenant> <newest history id> <its hash>".into());
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    print!(
        "{}",
        Sql::new(tenant)?.remove_every_admin(id.parse()?, hash, now)?
    );
    Ok(())
}
