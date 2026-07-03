use crate::vec3::{Color, Vec3};

/// A point light. `intensity` scales its contribution: 1.0 is a normal lamp,
/// lower values dim the scene, higher values brighten it.
pub struct Light {
    pub position: Vec3,
    pub intensity: f64,
    pub color: Color,
}

impl Light {
    pub fn new(position: Vec3, intensity: f64) -> Self {
        Self {
            position,
            intensity,
            color: Color::new(1.0, 1.0, 1.0),
        }
    }
}
