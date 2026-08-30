use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

/// A 3D vector. Also used to store RGB colors (x = r, y = g, z = b).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub const fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    pub fn normalize(self) -> Self {
        let length = self.length();
        if length == 0.0 {
            return Self::zero();
        }
        self / length
    }

    /// Reflect this vector around a (unit) normal.
    pub fn reflect(self, normal: Self) -> Self {
        self - normal * (2.0 * self.dot(normal))
    }

    /// Component-wise clamp, used when converting colors to 0..=255.
    pub fn clamp(self, minimum: f64, maximum: f64) -> Self {
        Self::new(
            self.x.clamp(minimum, maximum),
            self.y.clamp(minimum, maximum),
            self.z.clamp(minimum, maximum),
        )
    }
}

/// Colors are plain vectors: (r, g, b) with each channel in 0.0..=1.0.
pub type Color = Vec3;

impl Add for Vec3 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, scalar: f64) -> Self {
        Self::new(self.x * scalar, self.y * scalar, self.z * scalar)
    }
}

/// Component-wise product, used to mix light color with surface color.
impl Mul for Vec3 {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self::new(self.x * other.x, self.y * other.y, self.z * other.z)
    }
}

impl Div<f64> for Vec3 {
    type Output = Self;
    fn div(self, scalar: f64) -> Self {
        Self::new(self.x / scalar, self.y / scalar, self.z / scalar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_and_cross() {
        let x_axis = Vec3::new(1.0, 0.0, 0.0);
        let y_axis = Vec3::new(0.0, 1.0, 0.0);
        assert_eq!(x_axis.dot(y_axis), 0.0);
        assert_eq!(x_axis.cross(y_axis), Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn normalize_gives_unit_length() {
        let unit = Vec3::new(3.0, 4.0, 0.0).normalize();
        assert!((unit.length() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn reflect_flips_incoming_ray() {
        let incoming = Vec3::new(1.0, -1.0, 0.0);
        let floor_normal = Vec3::new(0.0, 1.0, 0.0);
        assert_eq!(incoming.reflect(floor_normal), Vec3::new(1.0, 1.0, 0.0));
    }
}
