//! Whole Photo masks in a sidecar, for LightCraft versions without them (catalog format 40 and older).
//!
//! Such a version can't read an `lc:settings` with a mask shape it doesn't know: it takes none of the photo's develop
//! settings from the file, and its next save replaces them all. So `lc:settings` names a shape every version reads and
//! that covers the whole photo too, a radial gradient far larger than it ([`stand_in`]). The photo looks the same there,
//! the other settings are read, and the shape goes through that version's own save unchanged. [`restore`] makes it Whole
//! Photo again.

use std::borrow::Cow;

use lightcraft_develop::{DevelopSettings, MaskShape};
use lightcraft_geom::Point;

/// The stand-in's radius in long edges of the photo. No drag on the photo makes a gradient this large.
const RADIUS: f64 = 64.0;

/// A circle around the middle, without a soft edge: turning or mirroring the photo leaves it as it is, but for its angle.
fn stand_in() -> MaskShape {
    MaskShape::Radial { center: Point::new(0.5, 0.5), rx: RADIUS, ry: RADIUS, angle: 0.0, feather: 0.0, invert: false }
}

fn is_stand_in(shape: &MaskShape) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    matches!(shape, MaskShape::Radial { center, rx, ry, feather, invert: false, .. }
        if near(center.x, 0.5) && near(center.y, 0.5) && near(*rx, RADIUS) && near(*ry, RADIUS) && near(*feather, 0.0))
}

/// `develop` as `lc:settings` holds it: each Whole Photo as its [`stand_in`].
pub(super) fn readable_by_older(develop: &DevelopSettings) -> Cow<'_, DevelopSettings> {
    let whole = |shape: &MaskShape| *shape == MaskShape::WholePhoto;
    if !develop.masks.iter().flat_map(|m| &m.components).any(|c| whole(&c.shape)) {
        return Cow::Borrowed(develop);
    }
    let mut out = develop.clone();
    for c in out.masks.iter_mut().flat_map(|m| &mut m.components).filter(|c| whole(&c.shape)) {
        c.shape = stand_in();
    }
    Cow::Owned(out)
}

/// Make each [`stand_in`] in `settings` (a sidecar's `lc:settings`) Whole Photo again.
pub(super) fn restore(settings: &mut DevelopSettings) {
    for c in settings.masks.iter_mut().flat_map(|m| &mut m.components).filter(|c| is_stand_in(&c.shape)) {
        c.shape = MaskShape::WholePhoto;
    }
}

#[cfg(test)]
mod tests {
    use lightcraft_pipeline::{geometry::Frame, masks::shape_alpha_without_guide};

    use super::*;

    /// The photo looks the same in a version that knows only the stand-in, also under a strong perspective correction.
    #[test]
    fn the_stand_in_covers_all_of_the_photo() {
        let mut develop = DevelopSettings::default();
        (develop.geometry.vertical, develop.geometry.horizontal) = (100.0, -100.0);
        for develop in [DevelopSettings::default(), develop] {
            let frame = Frame::new(90, 60, &develop, false);
            for frame in [frame.for_mask(false), frame.for_mask(true)] {
                let alpha = |shape| shape_alpha_without_guide(&shape, &frame, 90, 60, 0.0, None).unwrap().data;
                assert_eq!(alpha(stand_in()), alpha(MaskShape::WholePhoto));
            }
        }
    }
}
