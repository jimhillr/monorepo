//! The relay's Git LFS base (forge decision 0021 point 4): agent sessions
//! read and write big files at `<secret management>/lfs`, with the same
//! agent-key check as git. The batch API is `forge/lfs`, over the LFS
//! store's own R2 bucket, so no object ever goes to a forge.
//! `glue_lfs` serves it; this part is pure, so `cargo test` checks it.

/// The base path clients put in `lfs.url`.
pub const BASE: &str = "/lfs";

/// The path below [`BASE`] (such as `/objects/batch`), or `None` when the
/// request isn't for the LFS store.
pub fn below(path: &str) -> Option<&str> {
    path.strip_prefix(BASE)
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_paths_under_the_base() {
        assert_eq!(below("/lfs/objects/batch"), Some("/objects/batch"));
        assert_eq!(below("/lfs"), Some(""));
        assert_eq!(below("/lfsx/objects/batch"), None);
        assert_eq!(below("/git/lfs/objects/batch"), None);
    }

    /// The `name = "value"` settings in a TOML file, comments left out.
    fn setting<'a>(toml: &'a str, name: &str) -> Vec<&'a str> {
        toml.lines()
            .filter_map(|l| l.split_once('='))
            .filter(|(k, _)| k.trim() == name)
            .map(|(_, v)| v.trim().trim_matches('"'))
            .collect()
    }

    /// This Worker and the LFS store must bind the same bucket, and this
    /// deploy asks for the bucket's indefinite lock (forge decision 0021
    /// point 6). `free-tiers.sh` locks it whatever a deploy asks
    /// (`R2_NEVER_EXPIRE`, tested in jimhillr/workflow_tests).
    #[test]
    fn the_bucket_is_the_stores_and_is_kept() {
        let ours = setting(include_str!("../wrangler.toml"), "bucket_name");
        let store = setting(
            include_str!("../../../forge/lfs_worker/wrangler.toml"),
            "bucket_name",
        );
        assert_eq!(ours.len(), 1);
        assert_eq!(ours, store);
        assert_eq!(setting(include_str!("../mise.toml"), "R2_KEEP"), ours);
        assert!(
            include_str!("../../../standards/tasks/cloudflare-worker.toml").contains("R2_KEEP"),
            "the deploy task must honor R2_KEEP"
        );
    }
}
