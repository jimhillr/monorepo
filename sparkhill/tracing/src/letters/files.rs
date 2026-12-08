//! The letter files bundled with the app, by lettering version and letter.
//! Nothing is fetched at runtime (SPRK-002).

use super::set::LetterSet;

/// Every letter and its file in `set`: a to z, then A to Z.
#[must_use]
pub fn files(set: LetterSet) -> &'static [(char, &'static str); 52] {
    match set {
        LetterSet::Traced => &TRACED,
        LetterSet::Rigid => &RIGID,
        LetterSet::Ideal => &IDEAL,
    }
}

/// The 52 letter files of one folder of `tracing/`, a to z then A to Z.
macro_rules! letter_files {
    ($dir:literal) => {
        letter_files!($dir;
            a A, b B, c C, d D, e E, f F, g G, h H, i I, j J, k K, l L, m M,
            n N, o O, p P, q Q, r R, s S, t T, u U, v V, w W, x X, y Y, z Z)
    };
    ($dir:literal; $($lower:ident $upper:ident),*) => {
        [
            $((
                stringify!($lower).as_bytes()[0] as char,
                include_str!(concat!("../../", $dir, "/lower-", stringify!($lower), ".svg")),
            ),)*
            $((
                stringify!($upper).as_bytes()[0] as char,
                include_str!(concat!("../../", $dir, "/upper-", stringify!($lower), ".svg")),
            ),)*
        ]
    };
}

/// v0, traced: `tracing/letters/`.
const TRACED: [(char, &str); 52] = letter_files!("letters");
/// v1, rigid: `tracing/rigid-letters/`, generated from v0 (`rigid/`).
const RIGID: [(char, &str); 52] = letter_files!("rigid-letters");
/// v2, ideal: `tracing/ideal-letters/`, drawn from its `design.txt`
/// (`ideal/`).
const IDEAL: [(char, &str); 52] = letter_files!("ideal-letters");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_version_has_a_to_z_then_capitals() {
        let want: Vec<char> = ('a'..='z').chain('A'..='Z').collect();
        for set in LetterSet::ALL {
            let got: Vec<char> = files(set).iter().map(|(c, _)| *c).collect();
            assert_eq!(got, want, "{set:?}");
            assert!(
                files(set).iter().all(|(_, f)| f.contains("<path")),
                "{set:?}"
            );
        }
    }
}
