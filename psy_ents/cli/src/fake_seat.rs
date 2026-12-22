//! The fake seat: tints its input so tests and CI never need a person or a
//! model (`psy_ents` decision 0002 point 5). Each flow gets its own tint, so a
//! test can tell which pass a picture went through.

use std::fs;
use std::io::Cursor;

use anyhow::{Context, Result};
use image::{ImageFormat, Rgba, RgbaImage};

use crate::seat::{Flow, ImageSeat, Item, Reply};

/// How far each pixel moves toward the tint, out of 256.
const STRENGTH: u16 = 64;

/// A seat that answers at once with its input picture, tinted.
#[derive(Debug, Default)]
pub struct FakeSeat {
    /// Item ids to refuse, to test how the pipeline counts a refusal.
    refuse: Vec<String>,
}

impl FakeSeat {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Refuse the item with this id, as a model's safety filter would.
    #[must_use]
    pub fn refusing(mut self, id: &str) -> Self {
        self.refuse.push(id.to_owned());
        self
    }
}

/// The color each flow tints toward.
#[must_use]
pub const fn tint(flow: Flow) -> [u8; 3] {
    match flow {
        Flow::Cast => [200, 60, 160],
        Flow::Whole => [230, 140, 30],
        Flow::Scene => [40, 150, 60],
        Flow::Figures => [40, 90, 220],
        Flow::Diagram => [140, 60, 200],
        Flow::Clean => [250, 250, 250],
    }
}

/// Move every pixel of `picture` a quarter of the way toward `color`,
/// keeping its alpha.
pub fn apply_tint(picture: &mut RgbaImage, color: [u8; 3]) {
    for Rgba(px) in picture.pixels_mut() {
        for (c, t) in px.iter_mut().zip(color) {
            let (c16, t16) = (u16::from(*c), u16::from(t));
            let mixed = (c16 * (256 - STRENGTH) + t16 * STRENGTH) / 256;
            *c = u8::try_from(mixed).unwrap_or(u8::MAX);
        }
    }
}

impl ImageSeat for FakeSeat {
    fn name(&self) -> &'static str {
        "fake"
    }

    #[expect(clippy::disallowed_methods, reason = "reads the picture to tint")]
    fn paint(&mut self, item: &Item) -> Result<Reply> {
        if self.refuse.contains(&item.id) {
            return Ok(Reply::Refused(format!("fake seat refuses {}", item.id)));
        }
        let mut picture = match &item.picture {
            Some(path) => {
                let bytes =
                    fs::read(path).with_context(|| format!("reading {}", path.display()))?;
                image::load_from_memory_with_format(&bytes, ImageFormat::Png)
                    .with_context(|| format!("decoding {} as PNG", path.display()))?
                    .to_rgba8()
            }
            None => RgbaImage::from_pixel(
                item.shape.width,
                item.shape.height,
                Rgba([128, 128, 128, 255]),
            ),
        };
        apply_tint(&mut picture, tint(item.flow));
        let mut png = Cursor::new(Vec::new());
        picture
            .write_to(&mut png, ImageFormat::Png)
            .context("encoding the tinted PNG")?;
        Ok(Reply::Picture(png.into_inner()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seat::Shape;

    fn item(picture: Option<std::path::PathBuf>, flow: Flow) -> Item {
        Item {
            id: "spread-02".into(),
            flow,
            prompt: "paint it".into(),
            picture,
            references: vec![],
            shape: Shape {
                width: 8,
                height: 4,
            },
        }
    }

    fn decode(reply: Reply) -> RgbaImage {
        match reply {
            Reply::Picture(bytes) => image::load_from_memory_with_format(&bytes, ImageFormat::Png)
                .map_or_else(
                    |e| panic!("fake seat returned a bad PNG: {e}"),
                    |i| i.to_rgba8(),
                ),
            other => panic!("expected a picture, got {other:?}"),
        }
    }

    #[test]
    fn tints_the_input_and_keeps_its_size() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("in.png");
        RgbaImage::from_pixel(10, 5, Rgba([0, 0, 0, 200])).save(&path)?;
        let out = decode(FakeSeat::new().paint(&item(Some(path), Flow::Whole))?);
        assert_eq!(out.dimensions(), (10, 5));
        let Rgba(px) = *out.get_pixel(3, 3);
        assert_eq!(px, [57, 35, 7, 200]);
        Ok(())
    }

    #[test]
    fn paints_a_blank_canvas_at_the_asked_shape() -> Result<()> {
        let out = decode(FakeSeat::new().paint(&item(None, Flow::Cast))?);
        assert_eq!(out.dimensions(), (8, 4));
        Ok(())
    }

    #[test]
    fn every_flow_has_its_own_tint() {
        let tints: std::collections::HashSet<_> = Flow::ALL.iter().map(|f| tint(*f)).collect();
        assert_eq!(tints.len(), Flow::ALL.len());
    }

    #[test]
    fn refuses_what_it_is_told_to() -> Result<()> {
        let reply = FakeSeat::new()
            .refusing("spread-02")
            .paint(&item(None, Flow::Whole))?;
        assert!(matches!(reply, Reply::Refused(_)));
        Ok(())
    }

    #[test]
    fn a_missing_picture_is_an_error() {
        let missing = Some("/no/such/picture.png".into());
        assert!(FakeSeat::new().paint(&item(missing, Flow::Whole)).is_err());
    }
}
