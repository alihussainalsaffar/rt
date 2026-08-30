use crate::vec3::Vec3;

/// A half-line starting at `origin` going along `direction`.
#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
        }
    }

    /// Point reached after travelling `distance` units along the ray.
    /// Because `direction` is always normalized, this is a real world-space
    /// distance rather than an arbitrary scale factor.
    pub fn at(&self, distance: f64) -> Vec3 {
        self.origin + self.direction * distance
    }
}
