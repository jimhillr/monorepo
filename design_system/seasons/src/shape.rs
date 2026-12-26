//! The shapes, each one path on a 12-unit grid in the header's own color.

/// One shape: its path, and whether it is filled or drawn as lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub path: &'static str,
    /// The `fill` attribute.
    pub fill: &'static str,
    /// The `stroke` attribute.
    pub stroke: &'static str,
}

const fn lines(path: &'static str) -> Shape {
    Shape {
        path,
        fill: "none",
        stroke: "currentColor",
    }
}

const fn solid(path: &'static str) -> Shape {
    Shape {
        path,
        fill: "currentColor",
        stroke: "none",
    }
}

pub const SNOWFLAKE: Shape = lines("M6 1v10M1.7 3.5l8.6 5M10.3 3.5l-8.6 5");
pub const PETAL: Shape = solid("M6 1C9.4 3.4 9.6 8 6 11 2.4 8 2.6 3.4 6 1Z");
pub const SUN: Shape = lines(
    "M6 4a2 2 0 1 1 0 4 2 2 0 0 1 0-4ZM6 .8v1.4M6 9.8v1.4M.8 6h1.4M9.8 6h1.4M2.3 2.3l1 1M8.7 8.7l1 1M9.7 2.3l-1 1M3.3 8.7l-1 1",
);
pub const LEAF: Shape =
    solid("M.8 10.6 2.4 9C1.4 4.4 4.8 1.2 11 1 10.8 7.2 7.6 10.6 3 9.6L1.4 11.2Z");
pub const SPARK: Shape = solid("M6 .8 7.2 4.8 11.2 6 7.2 7.2 6 11.2 4.8 7.2.8 6 4.8 4.8Z");
pub const HEART: Shape = solid(
    "M6 10.4C2.6 7.8 1 6 1 4.2 1 2.7 2.1 1.6 3.5 1.6 4.6 1.6 5.5 2.2 6 3.1 6.5 2.2 7.4 1.6 8.5 1.6 9.9 1.6 11 2.7 11 4.2 11 6 9.4 7.8 6 10.4Z",
);
pub const BURST: Shape = lines(
    "M6 1v2.6M6 8.4V11M1 6h2.6M8.4 6H11M2.5 2.5l1.8 1.8M7.7 7.7l1.8 1.8M9.5 2.5 7.7 4.3M4.3 7.7 2.5 9.5",
);
pub const BAT: Shape = solid(
    "M5.2 3.2 6 4.2 6.8 3.2 7.2 4.4C8.4 2.8 10 2.6 11.6 3 10.6 4 10.4 5.2 10.4 6.6 9.4 6 8.4 6.2 7.8 7 7 6.8 6.4 7.4 6 8.6 5.6 7.4 5 6.8 4.2 7 3.6 6.2 2.6 6 1.6 6.6 1.6 5.2 1.4 4 .4 3 2 2.6 3.6 2.8 4.8 4.4Z",
);
