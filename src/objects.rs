use crate::ray::Ray;
use crate::vec3::{Color, Vec3};

/// Surface properties shared by every object.
#[derive(Debug, Clone, Copy)]
pub struct Material {
    /// Base color of the surface, each channel in 0.0..=1.0.
    pub color: Color,
    /// 0.0 = perfectly matte, 1.0 = perfect mirror (used by the reflection bonus).
    pub reflectivity: f64,
}

impl Material {
    pub fn matte(color: Color) -> Self {
        Self {
            color,
            reflectivity: 0.0,
        }
    }

    pub fn reflective(color: Color, reflectivity: f64) -> Self {
        Self {
            color,
            reflectivity,
        }
    }
}

/// Everything the shader needs to know about a ray/object intersection.
#[derive(Debug, Clone, Copy)]
pub struct HitRecord {
    /// Distance along the ray where the hit happened.
    pub t: f64,
    /// World-space point of the hit.
    pub point: Vec3,
    /// Unit surface normal at the hit point (always facing the ray origin).
    pub normal: Vec3,
    pub material: Material,
}

/// Any geometry that a ray can intersect.
pub trait Object: Sync {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}

// ---------------------------------------------------------------------------
// Sphere
// ---------------------------------------------------------------------------

pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub material: Material,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64, material: Material) -> Self {
        Self {
            center,
            radius,
            material,
        }
    }
}

impl Object for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        // Solve |o + t*d - c|^2 = r^2, a quadratic in t.
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = oc.dot(ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrt_d = discriminant.sqrt();
        // Prefer the closest root inside the accepted range.
        let mut t = (-half_b - sqrt_d) / a;
        if t < t_min || t > t_max {
            t = (-half_b + sqrt_d) / a;
            if t < t_min || t > t_max {
                return None;
            }
        }

        let point = ray.at(t);
        let mut normal = (point - self.center) / self.radius;
        if normal.dot(ray.direction) > 0.0 {
            normal = -normal; // we are inside the sphere
        }
        Some(HitRecord {
            t,
            point,
            normal,
            material: self.material,
        })
    }
}

// ---------------------------------------------------------------------------
// Flat plane
// ---------------------------------------------------------------------------

pub struct Plane {
    /// Any point lying on the plane.
    pub point: Vec3,
    /// Unit normal of the plane.
    pub normal: Vec3,
    pub material: Material,
}

impl Plane {
    pub fn new(point: Vec3, normal: Vec3, material: Material) -> Self {
        Self {
            point,
            normal: normal.normalize(),
            material,
        }
    }
}

impl Object for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);
        if denom.abs() < 1e-9 {
            return None; // ray is parallel to the plane
        }
        let t = (self.point - ray.origin).dot(self.normal) / denom;
        if t < t_min || t > t_max {
            return None;
        }
        let normal = if denom < 0.0 { self.normal } else { -self.normal };
        Some(HitRecord {
            t,
            point: ray.at(t),
            normal,
            material: self.material,
        })
    }
}

// ---------------------------------------------------------------------------
// Axis-aligned cube
// ---------------------------------------------------------------------------

pub struct Cube {
    pub min: Vec3,
    pub max: Vec3,
    pub material: Material,
}

impl Cube {
    /// Build a cube from its center point and edge length.
    pub fn new(center: Vec3, size: f64, material: Material) -> Self {
        let half = Vec3::new(size / 2.0, size / 2.0, size / 2.0);
        Self {
            min: center - half,
            max: center + half,
            material,
        }
    }
}

impl Object for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        // Slab method: intersect the ray with the three pairs of parallel
        // planes and keep the overlapping interval [t_near, t_far].
        let mut t_near = f64::NEG_INFINITY;
        let mut t_far = f64::INFINITY;
        let mut near_axis = 0;
        let mut near_sign = 1.0;

        let origin = [ray.origin.x, ray.origin.y, ray.origin.z];
        let dir = [ray.direction.x, ray.direction.y, ray.direction.z];
        let min = [self.min.x, self.min.y, self.min.z];
        let max = [self.max.x, self.max.y, self.max.z];

        for axis in 0..3 {
            if dir[axis].abs() < 1e-12 {
                // Ray is parallel to this slab: reject if outside it.
                if origin[axis] < min[axis] || origin[axis] > max[axis] {
                    return None;
                }
                continue;
            }
            let inv = 1.0 / dir[axis];
            let mut t0 = (min[axis] - origin[axis]) * inv;
            let mut t1 = (max[axis] - origin[axis]) * inv;
            let mut sign = -1.0; // entered through the `min` face
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
                sign = 1.0; // entered through the `max` face
            }
            if t0 > t_near {
                t_near = t0;
                near_axis = axis;
                near_sign = sign;
            }
            t_far = t_far.min(t1);
            if t_near > t_far {
                return None;
            }
        }

        // Take the entry point unless the camera sits inside the cube.
        let t = if t_near >= t_min && t_near <= t_max {
            t_near
        } else if t_far >= t_min && t_far <= t_max {
            t_far
        } else {
            return None;
        };

        let mut normal = match near_axis {
            0 => Vec3::new(near_sign, 0.0, 0.0),
            1 => Vec3::new(0.0, near_sign, 0.0),
            _ => Vec3::new(0.0, 0.0, near_sign),
        };
        if normal.dot(ray.direction) > 0.0 {
            normal = -normal;
        }
        Some(HitRecord {
            t,
            point: ray.at(t),
            normal,
            material: self.material,
        })
    }
}

// ---------------------------------------------------------------------------
// Cylinder (vertical, with caps)
// ---------------------------------------------------------------------------

pub struct Cylinder {
    /// Center of the bottom disc.
    pub base: Vec3,
    pub radius: f64,
    pub height: f64,
    pub material: Material,
}

impl Cylinder {
    pub fn new(base: Vec3, radius: f64, height: f64, material: Material) -> Self {
        Self {
            base,
            radius,
            height,
            material,
        }
    }

    /// Intersect with the infinite side surface, keeping hits between the caps.
    fn hit_side(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        let ox = ray.origin.x - self.base.x;
        let oz = ray.origin.z - self.base.z;
        let dx = ray.direction.x;
        let dz = ray.direction.z;

        let a = dx * dx + dz * dz;
        if a.abs() < 1e-12 {
            return None; // ray is vertical, can only hit the caps
        }
        let half_b = ox * dx + oz * dz;
        let c = ox * ox + oz * oz - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let sqrt_d = discriminant.sqrt();

        for t in [(-half_b - sqrt_d) / a, (-half_b + sqrt_d) / a] {
            if t < t_min || t > t_max {
                continue;
            }
            let y = ray.origin.y + t * ray.direction.y;
            if y >= self.base.y && y <= self.base.y + self.height {
                let point = ray.at(t);
                let normal =
                    Vec3::new(point.x - self.base.x, 0.0, point.z - self.base.z).normalize();
                return Some((t, normal));
            }
        }
        None
    }

    /// Intersect with the top or bottom disc.
    fn hit_cap(&self, ray: &Ray, y: f64, t_min: f64, t_max: f64) -> Option<(f64, Vec3)> {
        if ray.direction.y.abs() < 1e-12 {
            return None;
        }
        let t = (y - ray.origin.y) / ray.direction.y;
        if t < t_min || t > t_max {
            return None;
        }
        let point = ray.at(t);
        let dx = point.x - self.base.x;
        let dz = point.z - self.base.z;
        if dx * dx + dz * dz > self.radius * self.radius {
            return None;
        }
        let normal = if ray.direction.y > 0.0 {
            Vec3::new(0.0, -1.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        Some((t, normal))
    }
}

impl Object for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut best: Option<(f64, Vec3)> = None;
        let candidates = [
            self.hit_side(ray, t_min, t_max),
            self.hit_cap(ray, self.base.y, t_min, t_max),
            self.hit_cap(ray, self.base.y + self.height, t_min, t_max),
        ];
        for candidate in candidates.into_iter().flatten() {
            if best.is_none() || candidate.0 < best.unwrap().0 {
                best = Some(candidate);
            }
        }
        best.map(|(t, mut normal)| {
            if normal.dot(ray.direction) > 0.0 {
                normal = -normal;
            }
            HitRecord {
                t,
                point: ray.at(t),
                normal,
                material: self.material,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn material() -> Material {
        Material::matte(Color::new(1.0, 0.0, 0.0))
    }

    #[test]
    fn ray_hits_sphere_head_on() {
        let sphere = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, material());
        let ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
        let hit = sphere.hit(&ray, 0.001, f64::INFINITY).unwrap();
        assert!((hit.t - 4.0).abs() < 1e-9);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn ray_misses_sphere() {
        let sphere = Sphere::new(Vec3::new(0.0, 5.0, -5.0), 1.0, material());
        let ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
        assert!(sphere.hit(&ray, 0.001, f64::INFINITY).is_none());
    }

    #[test]
    fn ray_hits_plane_from_above() {
        let plane = Plane::new(Vec3::zero(), Vec3::new(0.0, 1.0, 0.0), material());
        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let hit = plane.hit(&ray, 0.001, f64::INFINITY).unwrap();
        assert!((hit.t - 2.0).abs() < 1e-9);
        assert_eq!(hit.normal, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn ray_hits_cube_front_face() {
        let cube = Cube::new(Vec3::new(0.0, 0.0, -5.0), 2.0, material());
        let ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
        let hit = cube.hit(&ray, 0.001, f64::INFINITY).unwrap();
        assert!((hit.t - 4.0).abs() < 1e-9);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn ray_hits_cylinder_side_and_cap() {
        let cylinder = Cylinder::new(Vec3::new(0.0, -1.0, -5.0), 1.0, 2.0, material());
        // Horizontal ray hits the side.
        let side_ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
        let side_hit = cylinder.hit(&side_ray, 0.001, f64::INFINITY).unwrap();
        assert!((side_hit.t - 4.0).abs() < 1e-9);
        // Vertical ray from above hits the top cap.
        let cap_ray = Ray::new(Vec3::new(0.0, 5.0, -5.0), Vec3::new(0.0, -1.0, 0.0));
        let cap_hit = cylinder.hit(&cap_ray, 0.001, f64::INFINITY).unwrap();
        assert_eq!(cap_hit.normal, Vec3::new(0.0, 1.0, 0.0));
    }
}
