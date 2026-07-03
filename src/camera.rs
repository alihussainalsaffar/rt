use crate::ray::Ray;
use crate::vec3::Vec3;

/// A pinhole camera. Build it with `look_from` / `look_at` and it will shoot
/// one primary ray per pixel through an imaginary viewport.
pub struct Camera {
    origin: Vec3,
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    /// * `look_from` - camera position in world space
    /// * `look_at`   - point the camera aims at
    /// * `vup`       - "up" reference, usually (0, 1, 0)
    /// * `vfov`      - vertical field of view in degrees
    /// * `aspect`    - width / height of the output image
    pub fn new(look_from: Vec3, look_at: Vec3, vup: Vec3, vfov: f64, aspect: f64) -> Self {
        let theta = vfov.to_radians();
        let viewport_height = 2.0 * (theta / 2.0).tan();
        let viewport_width = viewport_height * aspect;

        // Orthonormal basis of the camera: w points backwards, u right, v up.
        let w = (look_from - look_at).normalize();
        let u = vup.cross(w).normalize();
        let v = w.cross(u);

        let horizontal = u * viewport_width;
        let vertical = v * viewport_height;
        let lower_left = look_from - horizontal / 2.0 - vertical / 2.0 - w;

        Self {
            origin: look_from,
            lower_left,
            horizontal,
            vertical,
        }
    }

    /// Ray through the viewport at normalized coordinates (s, t) in 0..=1.
    pub fn ray(&self, s: f64, t: f64) -> Ray {
        Ray::new(
            self.origin,
            self.lower_left + self.horizontal * s + self.vertical * t - self.origin,
        )
    }
}
