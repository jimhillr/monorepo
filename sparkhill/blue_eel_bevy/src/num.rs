//! The few number conversions the screen needs, in one place: counts and
//! line units are small, so these never lose anything that matters.

/// A small count (points in a stroke, corners of a dot) as `f32`. Counts
/// past `u16::MAX` saturate; nothing on the screen comes near.
#[must_use]
pub fn f32_of(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

/// A coordinate in line units (a few hundred at most) as `f32`.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "line units are hundreds at most, far inside f32's range"
)]
pub fn f32_from(x: f64) -> f32 {
    x as f32
}

/// The index `i` clamped into `0..len`.
#[must_use]
pub fn clamp_index(i: isize, len: usize) -> usize {
    usize::try_from(i.max(0))
        .unwrap_or(0)
        .min(len.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_numbers_convert_exactly() {
        assert!((f32_of(14) - 14.0).abs() < f32::EPSILON);
        assert!((f32_of(usize::MAX) - 65535.0).abs() < f32::EPSILON);
        assert!((f32_from(150.25) - 150.25).abs() < f32::EPSILON);
        assert_eq!(clamp_index(-1, 5), 0);
        assert_eq!(clamp_index(7, 5), 4);
        assert_eq!(clamp_index(2, 5), 2);
    }
}
