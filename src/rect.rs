use std::borrow::Borrow;

use glam::IVec2;

/// Axis-aligned bounding box.
pub struct Rectangle {
  top_left: IVec2,
  bottom_right: IVec2,
}

impl Rectangle {
  /// Creates a new Rectangle.
  pub fn new(from: IVec2, to: IVec2) -> Self {
    let top_left = IVec2::new(from.x.min(to.x), from.y.min(to.y));
    let bottom_right = IVec2::new(from.x.max(to.x), from.y.max(to.y));
    Self {
      top_left,
      bottom_right,
    }
  }

  pub fn contains(&self, p: impl Borrow<IVec2>) -> bool {
    let p = p.borrow();
    (self.top_left.x..self.bottom_right.x).contains(&p.x)
      && (self.top_left.y..self.bottom_right.y).contains(&p.y)
  }

  // pub fn overlaps(&self, other: Self) -> bool

  // pub fn corners(&self) -> [IVec2; 4]
}
