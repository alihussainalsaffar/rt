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
    pub distance: f64,
    /// World-space point of the hit.
    pub point: Vec3,
    /// Unit surface normal at the hit point (always facing the ray origin).
    pub normal: Vec3,
    pub material: Material,
}

/// Any geometry that a ray can intersect.
/// An axis-aligned box that fully contains an object, used to keep two
/// objects from being placed inside one another.
///
/// A box is a deliberately generous stand-in for the real shape: it is the
/// smallest one that contains the object, so the test never lets a genuine
/// overlap through, but it can report one for a sphere sitting close to the
/// corner of a cube where the surfaces do not actually meet. Refusing that
/// placement is the safe way to be wrong, and `--allow-overlap` is there for
/// when it is wrong.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

/// Boxes closer than this count as touching rather than overlapping, so an
/// object resting exactly on the ground or set flush against another one is
/// allowed. It is far below any distance that is visible in a render.
const TOUCHING_TOLERANCE: f64 = 1e-6;

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    /// How far the two boxes reach into each other along each axis, or `None`
    /// if they miss on at least one axis.
    ///
    /// Two boxes overlap only when they overlap on *all three* axes, which is
    /// why one clear axis is enough to answer no. Every returned component is
    /// greater than the touching tolerance.
    pub fn overlap(&self, other: &Aabb) -> Option<Vec3> {
        let depth =
            |min_a: f64, max_a: f64, min_b: f64, max_b: f64| max_a.min(max_b) - min_a.max(min_b);
        let x = depth(self.min.x, self.max.x, other.min.x, other.max.x);
        let y = depth(self.min.y, self.max.y, other.min.y, other.max.y);
        let z = depth(self.min.z, self.max.z, other.min.z, other.max.z);
        if x > TOUCHING_TOLERANCE && y > TOUCHING_TOLERANCE && z > TOUCHING_TOLERANCE {
            Some(Vec3::new(x, y, z))
        } else {
            None
        }
    }
}

pub trait Object: Sync {
    /// Find where `ray` first meets this object.
    ///
    /// * `min_distance` - closest hit to accept, used to skip the surface the
    ///   ray just left
    /// * `max_distance` - furthest hit to accept; the scene shrinks this to
    ///   the nearest hit found so far, and shadow rays stop at the lamp
    fn hit(&self, ray: &Ray, min_distance: f64, max_distance: f64) -> Option<HitRecord>;

    /// The name this object answers to on the command line, so `--move` can
    /// pick it out of the scene: "sphere", "cube", "cylinder" or "plane".
    fn name(&self) -> &'static str;

    /// Put the object's defining point at `position`, keeping its size and
    /// its material. That point is the centre for a sphere and a cube, the
    /// centre of the bottom disc for a cylinder, and any point lying on the
    /// surface for a plane.
    fn move_to(&mut self, position: Vec3);

    /// The box that contains this object, or `None` for one that has no
    /// finite extent. Only the plane returns `None`: it is unbounded, and
    /// every other object is meant to rest on it rather than avoid it.
    fn bounds(&self) -> Option<Aabb>;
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
    fn name(&self) -> &'static str {
        "sphere"
    }

    fn move_to(&mut self, position: Vec3) {
        self.center = position;
    }

    fn bounds(&self) -> Option<Aabb> {
        let radius = Vec3::new(self.radius, self.radius, self.radius);
        Some(Aabb::new(self.center - radius, self.center + radius))
    }

    fn hit(&self, ray: &Ray, min_distance: f64, max_distance: f64) -> Option<HitRecord> {
        // Solve |o + t*d - c|^2 = r^2, a quadratic in t.
        let center_to_origin = ray.origin - self.center;
        let a: f64 = ray.direction.length_squared();
        // Tracking b/2 rather than b cancels every 2 and 4 out of the
        // quadratic formula, which is why there is no factor of four below.
        let half_b = center_to_origin.dot(ray.direction);
        let c = center_to_origin.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrt_discriminant = discriminant.sqrt();
        // Prefer the closest root inside the accepted range. The far root is
        // only needed when the camera sits inside the sphere.
        let mut distance = (-half_b - sqrt_discriminant) / a;
        if distance < min_distance || distance > max_distance {
            distance = (-half_b + sqrt_discriminant) / a;
            if distance < min_distance || distance > max_distance {
                return None;
            }
        }

        let point = ray.at(distance);
        // Dividing by the radius normalizes the normal for free, because that
        // distance is the radius.
        let mut normal = (point - self.center) / self.radius;
        if normal.dot(ray.direction) > 0.0 {
            normal = -normal; // we are inside the sphere
        }
        Some(HitRecord {
            distance,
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
    fn name(&self) -> &'static str {
        "plane"
    }

    fn move_to(&mut self, position: Vec3) {
        self.point = position;
    }

    fn bounds(&self) -> Option<Aabb> {
        // A plane runs on for ever, so there is no box to give.
        None
    }

    fn hit(&self, ray: &Ray, min_distance: f64, max_distance: f64) -> Option<HitRecord> {
        // How much of the ray runs along the normal. A tolerance rather than
        // an equality test, because floating point rarely lands on exact zero.
        let normal_dot_direction = self.normal.dot(ray.direction);
        if normal_dot_direction.abs() < 1e-9 {
            return None; // ray is parallel to the plane
        }
        let distance = (self.point - ray.origin).dot(self.normal) / normal_dot_direction;
        if distance < min_distance || distance > max_distance {
            return None;
        }
        // Negative means the ray arrives against the normal, so we are above
        // the plane; positive means we are underneath and it must be flipped.
        let normal = if normal_dot_direction < 0.0 {
            self.normal
        } else {
            -self.normal
        };
        Some(HitRecord {
            distance,
            point: ray.at(distance),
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
        let half_extent = Vec3::new(size / 2.0, size / 2.0, size / 2.0);
        Self {
            min: center - half_extent,
            max: center + half_extent,
            material,
        }
    }
}

impl Object for Cube {
    fn name(&self) -> &'static str {
        "cube"
    }

    fn move_to(&mut self, position: Vec3) {
        let half_extent = (self.max - self.min) * 0.5;
        self.min = position - half_extent;
        self.max = position + half_extent;
    }

    fn bounds(&self) -> Option<Aabb> {
        // A cube is already stored as its own box, and being axis aligned it
        // is the one shape the box describes exactly.
        Some(Aabb::new(self.min, self.max))
    }

    fn hit(&self, ray: &Ray, min_distance: f64, max_distance: f64) -> Option<HitRecord> {
        // Slab method: intersect the ray with the three pairs of parallel
        // planes and keep the overlapping interval [entry, exit].
        let mut entry_distance = f64::NEG_INFINITY;
        let mut exit_distance = f64::INFINITY;
        // Which slab produced the entry, and through which of its two faces.
        // Together these give the surface normal further down.
        let mut entry_axis = 0;
        let mut entry_face_sign = 1.0;

        // Indexable copies, so one loop covers all three axes instead of the
        // same code written out three times.
        let ray_origin = [ray.origin.x, ray.origin.y, ray.origin.z];
        let ray_direction = [ray.direction.x, ray.direction.y, ray.direction.z];
        let box_min = [self.min.x, self.min.y, self.min.z];
        let box_max = [self.max.x, self.max.y, self.max.z];

        for axis in 0..3 {
            if ray_direction[axis].abs() < 1e-12 {
                // Ray is parallel to this slab: reject if outside it.
                if ray_origin[axis] < box_min[axis] || ray_origin[axis] > box_max[axis] {
                    return None;
                }
                continue;
            }
            let inverse_direction = 1.0 / ray_direction[axis];
            let mut slab_enter = (box_min[axis] - ray_origin[axis]) * inverse_direction;
            let mut slab_exit = (box_max[axis] - ray_origin[axis]) * inverse_direction;
            let mut face_sign = -1.0; // entered through the `min` face
            if slab_enter > slab_exit {
                std::mem::swap(&mut slab_enter, &mut slab_exit);
                face_sign = 1.0; // entered through the `max` face
            }
            if slab_enter > entry_distance {
                entry_distance = slab_enter;
                entry_axis = axis;
                entry_face_sign = face_sign;
            }
            exit_distance = exit_distance.min(slab_exit);
            // The three intervals no longer overlap, so the ray misses.
            if entry_distance > exit_distance {
                return None;
            }
        }

        // Take the entry point unless the camera sits inside the cube.
        let distance = if entry_distance >= min_distance && entry_distance <= max_distance {
            entry_distance
        } else if exit_distance >= min_distance && exit_distance <= max_distance {
            exit_distance
        } else {
            return None;
        };

        // An axis-aligned face normal is all zeros except a single +1 or -1.
        let mut normal = match entry_axis {
            0 => Vec3::new(entry_face_sign, 0.0, 0.0),
            1 => Vec3::new(0.0, entry_face_sign, 0.0),
            _ => Vec3::new(0.0, 0.0, entry_face_sign),
        };
        if normal.dot(ray.direction) > 0.0 {
            normal = -normal;
        }
        Some(HitRecord {
            distance,
            point: ray.at(distance),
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
    ///
    /// Seen from above a vertical cylinder is a circle, so this is the sphere
    /// quadratic with the y terms dropped.
    ///
    /// Returns the distance and the surface normal, or `None`.
    fn hit_side(&self, ray: &Ray, min_distance: f64, max_distance: f64) -> Option<(f64, Vec3)> {
        // Offsets from the cylinder axis, in the x-z plane only.
        let origin_x = ray.origin.x - self.base.x;
        let origin_z = ray.origin.z - self.base.z;
        let direction_x = ray.direction.x;
        let direction_z = ray.direction.z;

        let a = direction_x * direction_x + direction_z * direction_z;
        if a.abs() < 1e-12 {
            return None; // ray is vertical, can only hit the caps
        }
        let half_b = origin_x * direction_x + origin_z * direction_z;
        let c = origin_x * origin_x + origin_z * origin_z - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let sqrt_discriminant = discriminant.sqrt();

        // Near root first, then the far one.
        for distance in [
            (-half_b - sqrt_discriminant) / a,
            (-half_b + sqrt_discriminant) / a,
        ] {
            if distance < min_distance || distance > max_distance {
                continue;
            }
            // Solving gave hits on an infinitely tall tube; this is the check
            // that clips it to the real height.
            let hit_height = ray.origin.y + distance * ray.direction.y;
            if hit_height >= self.base.y && hit_height <= self.base.y + self.height {
                let point = ray.at(distance);
                // Horizontal, straight out from the axis, no y component.
                let normal =
                    Vec3::new(point.x - self.base.x, 0.0, point.z - self.base.z).normalize();
                return Some((distance, normal));
            }
        }
        None
    }

    /// Intersect with the top or bottom disc.
    ///
    /// * `cap_height` - the y coordinate of the disc: `base.y` for the bottom,
    ///   `base.y + height` for the top
    fn hit_cap(
        &self,
        ray: &Ray,
        cap_height: f64,
        min_distance: f64,
        max_distance: f64,
    ) -> Option<(f64, Vec3)> {
        // A horizontal ray never crosses a horizontal plane.
        if ray.direction.y.abs() < 1e-12 {
            return None;
        }
        let distance = (cap_height - ray.origin.y) / ray.direction.y;
        if distance < min_distance || distance > max_distance {
            return None;
        }
        let point = ray.at(distance);
        let offset_x = point.x - self.base.x;
        let offset_z = point.z - self.base.z;
        // Outside the disc. Comparing squares avoids a square root.
        if offset_x * offset_x + offset_z * offset_z > self.radius * self.radius {
            return None;
        }
        // A ray heading upwards sees the cap from underneath.
        let normal = if ray.direction.y > 0.0 {
            Vec3::new(0.0, -1.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        Some((distance, normal))
    }
}

impl Object for Cylinder {
    fn name(&self) -> &'static str {
        "cylinder"
    }

    fn move_to(&mut self, position: Vec3) {
        self.base = position;
    }

    fn bounds(&self) -> Option<Aabb> {
        // Upright, so the box is the radius sideways and the height upward
        // from the centre of the bottom disc.
        Some(Aabb::new(
            self.base - Vec3::new(self.radius, 0.0, self.radius),
            self.base + Vec3::new(self.radius, self.height, self.radius),
        ))
    }

    fn hit(&self, ray: &Ray, min_distance: f64, max_distance: f64) -> Option<HitRecord> {
        // The only shape here made of more than one surface, so it is the only
        // one that has to pick a winner among several candidates.
        let mut nearest: Option<(f64, Vec3)> = None;
        let candidates = [
            self.hit_side(ray, min_distance, max_distance),
            self.hit_cap(ray, self.base.y, min_distance, max_distance),
            self.hit_cap(ray, self.base.y + self.height, min_distance, max_distance),
        ];
        // `flatten` skips the misses, so the loop only sees real hits.
        for candidate in candidates.into_iter().flatten() {
            let (candidate_distance, _) = candidate;
            if nearest.is_none() || candidate_distance < nearest.unwrap().0 {
                nearest = Some(candidate);
            }
        }
        nearest.map(|(distance, mut normal)| {
            if normal.dot(ray.direction) > 0.0 {
                normal = -normal;
            }
            HitRecord {
                distance,
                point: ray.at(distance),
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
        assert!((hit.distance - 4.0).abs() < 1e-9);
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
        assert!((hit.distance - 2.0).abs() < 1e-9);
        assert_eq!(hit.normal, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn ray_hits_cube_front_face() {
        let cube = Cube::new(Vec3::new(0.0, 0.0, -5.0), 2.0, material());
        let ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
        let hit = cube.hit(&ray, 0.001, f64::INFINITY).unwrap();
        assert!((hit.distance - 4.0).abs() < 1e-9);
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn ray_hits_cylinder_side_and_cap() {
        let cylinder = Cylinder::new(Vec3::new(0.0, -1.0, -5.0), 1.0, 2.0, material());
        // Horizontal ray hits the side.
        let side_ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
        let side_hit = cylinder.hit(&side_ray, 0.001, f64::INFINITY).unwrap();
        assert!((side_hit.distance - 4.0).abs() < 1e-9);
        // Vertical ray from above hits the top cap.
        let cap_ray = Ray::new(Vec3::new(0.0, 5.0, -5.0), Vec3::new(0.0, -1.0, 0.0));
        let cap_hit = cylinder.hit(&cap_ray, 0.001, f64::INFINITY).unwrap();
        assert_eq!(cap_hit.normal, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn bounds_wrap_each_shape() {
        let sphere = Sphere::new(Vec3::new(0.0, 1.0, -5.0), 2.0, material());
        let sphere_box = sphere.bounds().unwrap();
        assert_eq!(sphere_box.min, Vec3::new(-2.0, -1.0, -7.0));
        assert_eq!(sphere_box.max, Vec3::new(2.0, 3.0, -3.0));

        // A cylinder grows sideways by its radius and upward by its height,
        // starting from the centre of its bottom disc.
        let cylinder = Cylinder::new(Vec3::new(0.0, -1.0, -5.0), 0.5, 3.0, material());
        let cylinder_box = cylinder.bounds().unwrap();
        assert_eq!(cylinder_box.min, Vec3::new(-0.5, -1.0, -5.5));
        assert_eq!(cylinder_box.max, Vec3::new(0.5, 2.0, -4.5));

        // A plane is unbounded, so it has no box and is never in the way.
        let plane = Plane::new(Vec3::zero(), Vec3::new(0.0, 1.0, 0.0), material());
        assert!(plane.bounds().is_none());
    }

    #[test]
    fn overlap_needs_all_three_axes() {
        let unit = |x: f64, y: f64, z: f64| {
            Aabb::new(Vec3::new(x, y, z), Vec3::new(x + 1.0, y + 1.0, z + 1.0))
        };
        let origin = unit(0.0, 0.0, 0.0);

        // Buried by a quarter on every axis.
        let overlap = origin.overlap(&unit(0.75, 0.75, 0.75)).unwrap();
        assert!((overlap.x - 0.25).abs() < 1e-9);
        assert!((overlap.y - 0.25).abs() < 1e-9);
        assert!((overlap.z - 0.25).abs() < 1e-9);

        // Clear on z alone is enough to miss, however deep the other two are.
        assert!(origin.overlap(&unit(0.75, 0.75, 2.0)).is_none());
    }

    #[test]
    fn touching_faces_are_not_an_overlap() {
        // The case every sample scene relies on: an object resting exactly on
        // the surface below it must not count as being inside it.
        let lower = Aabb::new(Vec3::zero(), Vec3::new(1.0, 1.0, 1.0));
        let resting_on_top = Aabb::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 2.0, 1.0));
        assert!(lower.overlap(&resting_on_top).is_none());
    }
}
