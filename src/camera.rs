use crate::ray::Ray;
use crate::vec3::Vec3;

/// A pinhole camera. Build it with `look_from` / `look_at` and it will shoot
/// one primary ray per pixel through an imaginary viewport.
pub struct Camera {
    /// Where the camera stands. Kept so the CLI can override it.
    pub look_from: Vec3,
    /// The point the camera aims at.
    pub look_at: Vec3,
    /// Rough "up" reference. Only a hint: `new` corrects it into a true
    /// perpendicular with two cross products.
    pub up_hint: Vec3,
    /// Vertical field of view, in degrees.
    pub vertical_fov_degrees: f64,
    /// Where every primary ray starts. A copy of `look_from`.
    ray_origin: Vec3,
    /// World-space position of the viewport's bottom-left corner.
    lower_left_corner: Vec3,
    /// Vector spanning the full width of the viewport, left to right.
    horizontal_span: Vec3,
    /// Vector spanning the full height of the viewport, bottom to top.
    vertical_span: Vec3,
}

impl Camera {
    /// * `look_from`            - camera position in world space
    /// * `look_at`              - point the camera aims at
    /// * `up_hint`              - "up" reference, usually (0, 1, 0)
    /// * `vertical_fov_degrees` - vertical field of view in degrees
    /// * `aspect_ratio`         - width / height of the output image
    pub fn new(
        look_from: Vec3,
        look_at: Vec3,
        up_hint: Vec3,
        vertical_fov_degrees: f64,
        aspect_ratio: f64,
    ) -> Self {
        let vertical_fov_radians = vertical_fov_degrees.to_radians();
        let viewport_height = 2.0 * (vertical_fov_radians / 2.0).tan();
        let viewport_width = viewport_height * aspect_ratio;

        // Orthonormal basis of the camera. `backward` points away from the
        // target (a right-handed convention), which is why the corner below
        // subtracts it to move forwards.
        let backward = (look_from - look_at).normalize();
        let right = up_hint.cross(backward).normalize();
        let up = backward.cross(right);

        let horizontal_span = right * viewport_width;
        let vertical_span = up * viewport_height;
        let lower_left_corner = look_from - horizontal_span / 2.0 - vertical_span / 2.0 - backward;

        Self {
            look_from,
            look_at,
            up_hint,
            vertical_fov_degrees,
            ray_origin: look_from,
            lower_left_corner,
            horizontal_span,
            vertical_span,
        }
    }

    /// Rebuild this camera with some of its parameters replaced. Used by the
    /// `--camera` / `--look-at` / `--fov` flags so a scene can be viewed from
    /// anywhere without editing the source.
    ///
    /// Each `Option` that is `None` keeps the camera's current value.
    pub fn moved(
        &self,
        look_from: Option<Vec3>,
        look_at: Option<Vec3>,
        vertical_fov_degrees: Option<f64>,
        aspect_ratio: f64,
    ) -> Self {
        Self::new(
            look_from.unwrap_or(self.look_from),
            look_at.unwrap_or(self.look_at),
            self.up_hint,
            vertical_fov_degrees.unwrap_or(self.vertical_fov_degrees),
            aspect_ratio,
        )
    }

    /// Ray through the viewport at normalized coordinates in 0..=1.
    ///
    /// * `across` - 0.0 at the left edge of the image, 1.0 at the right
    /// * `up`     - 0.0 at the bottom edge, 1.0 at the top
    pub fn ray(&self, across: f64, up: f64) -> Ray {
        Ray::new(
            self.ray_origin,
            self.lower_left_corner + self.horizontal_span * across + self.vertical_span * up
                - self.ray_origin,
        )
    }
}
