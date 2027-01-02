mod bundles;
mod events;
mod lease;
mod runs;
mod sim;

use events_envelope::CommitId;

use crate::name::{Holder, Millis, Seq, TargetName, VersionId};
use crate::target::{Needs, Pace, Wanted};

const PACE: Pace = Pace {
    lease: 900_000,
    retry: 30_000,
};
const T0: Millis = 1_000_000;

fn name(text: &str) -> TargetName {
    text.to_owned().try_into().unwrap()
}

fn holder(text: &str) -> Holder {
    text.to_owned().try_into().unwrap()
}

fn version(text: &str) -> VersionId {
    text.to_owned().try_into().unwrap()
}

fn wanted(seq: Seq) -> Wanted {
    Wanted {
        seq,
        commit: CommitId::parse(&format!("{seq:040x}")).unwrap(),
        needs: Needs::new(),
    }
}
