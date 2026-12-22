use primitive::Placed;
use serde::{Deserialize, Serialize};

/// Names a picture and its folder in the library. Newer pictures have higher numbers.
pub type PictureId = u64;

/// The longer side, in pixels, of the copy a picture is painted from.
const RESOLUTION: u32 = 512;

/// The opacities on offer; `None` picks one for each shape.
pub const OPACITIES: [Option<u8>; 4] = [None, Some(64), Some(128), Some(255)];

/// What a picture is painted with. The values are the modes of `primitive`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Mix = 0,
    #[default]
    Triangle = 1,
    Rectangle = 2,
    Ellipse = 3,
    Circle = 4,
    RotatedRectangle = 5,
    Curve = 6,
    RotatedEllipse = 7,
    Polygon = 8,
}

impl Style {
    /// Every style, in the order they are offered.
    pub const ALL: [Self; 9] = [
        Self::Triangle,
        Self::Rectangle,
        Self::RotatedRectangle,
        Self::Polygon,
        Self::Circle,
        Self::Ellipse,
        Self::RotatedEllipse,
        Self::Curve,
        Self::Mix,
    ];

    /// The name used for icons and translations.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Mix => "mix",
            Self::Triangle => "triangle",
            Self::Rectangle => "rectangle",
            Self::Ellipse => "ellipse",
            Self::Circle => "circle",
            Self::RotatedRectangle => "rotated_rectangle",
            Self::Curve => "curve",
            Self::RotatedEllipse => "rotated_ellipse",
            Self::Polygon => "polygon",
        }
    }
}

/// How many shapes to paint, on a scale that is finer for small numbers.
pub struct Goal;

impl Goal {
    pub const MIN: usize = 10;
    pub const MAX: usize = 3000;

    /// The number of shapes at `position`, from 0 to 1.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn at(position: f32) -> usize {
        let range = Self::MAX as f32 / Self::MIN as f32;
        let exact = (Self::MIN as f32 * range.powf(position.clamp(0.0, 1.0))).round() as usize;
        let step = match exact {
            0..100 => 1,
            100..1000 => 10,
            _ => 100,
        };
        (exact + step / 2) / step * step
    }

    /// The reverse of [`Goal::at`].
    #[must_use]
    pub fn position(goal: usize) -> f32 {
        let range = Self::MAX as f32 / Self::MIN as f32;
        (goal as f32 / Self::MIN as f32).ln() / range.ln()
    }
}

/// A picture in the library: how to paint it, and the shapes painted so far.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    /// The folder name says it, so the file does not repeat it.
    #[serde(skip)]
    pub id: PictureId,
    pub title: String,
    /// Size of the original image.
    pub width: u32,
    pub height: u32,
    /// The coordinates of the shapes are pixels of a copy this long.
    pub resolution: u32,
    pub style: Style,
    pub opacity: Option<u8>,
    pub goal: usize,
    pub shapes: Vec<Placed>,
}

impl Picture {
    #[must_use]
    pub fn new(title: String, (width, height): (u32, u32)) -> Self {
        Self {
            id: 0,
            title,
            width,
            height,
            resolution: RESOLUTION,
            style: Style::default(),
            opacity: None,
            goal: 500,
            shapes: Vec::new(),
        }
    }

    /// The shapes to show. Those past the goal are kept, for when it is raised again.
    #[must_use]
    pub fn visible(&self) -> &[Placed] {
        &self.shapes[..self.shapes.len().min(self.goal)]
    }

    #[must_use]
    pub fn is_done(&self) -> bool {
        self.shapes.len() >= self.goal
    }

    /// How far the painting is, from 0 to 1.
    #[must_use]
    pub fn progress(&self) -> f32 {
        self.visible().len() as f32 / self.goal.max(1) as f32
    }

    /// The longer side of an exported image.
    #[must_use]
    pub fn export_size(&self) -> u32 {
        self.width.max(self.height).clamp(1024, 4096)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goals_survive_the_slider() {
        assert_eq!((Goal::at(0.0), Goal::at(1.0)), (Goal::MIN, Goal::MAX));
        for step in 0..=100 {
            let goal = Goal::at(step as f32 / 100.0);
            assert_eq!(Goal::at(Goal::position(goal)), goal);
        }
    }

    #[test]
    fn every_style_has_its_own_mode() {
        let mut modes = Style::ALL.map(|style| style as u8);
        modes.sort_unstable();
        assert_eq!(modes, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(primitive::MAX_MODE, 8);
    }
}
