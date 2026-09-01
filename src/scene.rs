use crate::light::Light;
use crate::objects::{HitRecord, Object};
use crate::ray::Ray;
use crate::vec3::Color;
use crate::vec3::Vec3;

/// Small offset used to avoid self-intersection ("shadow acne").
/// Rays start this far along instead of at zero, so a surface cannot report
/// hitting itself because of floating-point rounding.
const SURFACE_EPSILON: f64 = 1e-4;
/// Maximum number of reflection bounces (bonus feature).
const MAX_REFLECTION_BOUNCES: u32 = 4;

pub struct Scene {
    pub objects: Vec<Box<dyn Object>>,
    pub lights: Vec<Light>,
    /// Base amount of light that reaches every surface (0.0..=1.0).
    pub ambient: f64,
    pub background: Color,
}

impl Scene {
    pub fn new(ambient: f64, background: Color) -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
            ambient,
            background,
        }
    }

    pub fn add(&mut self, object: Box<dyn Object>) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    /// Two objects found sharing the same space.
    pub fn collision(&self) -> Option<Collision> {
        // Every pair once: the inner loop starts one past the outer one, so a
        // pair is never tested twice and nothing is tested against itself.
        for (i, first) in self.objects.iter().enumerate() {
            let Some(first_bounds) = first.bounds() else {
                continue;
            };
            for second in &self.objects[i + 1..] {
                let Some(second_bounds) = second.bounds() else {
                    continue;
                };
                if let Some(overlap) = first_bounds.overlap(&second_bounds) {
                    return Some(Collision {
                        first: first.name(),
                        second: second.name(),
                        overlap,
                    });
                }
            }
        }
        None
    }

    /// Put the object called `name` at `position`, so the command line can
    /// rearrange a scene without the scene source being edited.
    /// Returns false when the scene holds no object by that name.
    pub fn move_object(&mut self, name: &str, position: crate::vec3::Vec3) -> bool {
        for object in &mut self.objects {
            if object.name() == name {
                object.move_to(position);
                return true;
            }
        }
        false
    }

    /// Move every lamp in the scene to `position`. The sample scenes each
    /// have exactly one, so this reads as "move the light".
    pub fn set_light_position(&mut self, position: crate::vec3::Vec3) {
        for light in &mut self.lights {
            light.position = position;
        }
    }

    /// Set the brightness of every lamp in the scene.
    pub fn set_light_intensity(&mut self, intensity: f64) {
        for light in &mut self.lights {
            light.intensity = intensity;
        }
    }

    /// Closest intersection of `ray` with any object in the scene.
    ///
    /// Feeding the best distance found so far back in as the new upper bound
    /// is what makes this the depth test: later objects are only considered
    /// over the range where they could still win.
    fn hit(&self, ray: &Ray, min_distance: f64, max_distance: f64) -> Option<HitRecord> {
        let mut closest_distance = max_distance;
        let mut closest_hit = None;
        for object in &self.objects {
            if let Some(record) = object.hit(ray, min_distance, closest_distance) {
                closest_distance = record.distance;
                closest_hit = Some(record);
            }
        }
        closest_hit
    }

    /// True if something blocks the segment between a point and a light.
    fn in_shadow(&self, point: crate::vec3::Vec3, light: &Light) -> bool {
        let to_light = light.position - point;
        // Search stops at the lamp, so an object behind it cannot block it.
        let distance_to_light = to_light.length();
        let shadow_ray = Ray::new(point, to_light);
        self.hit(&shadow_ray, SURFACE_EPSILON, distance_to_light)
            .is_some()
    }

    /// Color seen along `ray`. Lambertian shading + hard shadows, plus
    /// mirror reflections when `reflections` is enabled.
    pub fn trace(&self, ray: &Ray, reflections: bool) -> Color {
        self.trace_with_bounces(ray, reflections, MAX_REFLECTION_BOUNCES)
    }

    /// * `bounces_left` - reflection budget, decremented on each recursion,
    ///   which is what guarantees this terminates
    fn trace_with_bounces(&self, ray: &Ray, reflections: bool, bounces_left: u32) -> Color {
        let Some(surface) = self.hit(ray, SURFACE_EPSILON, f64::INFINITY) else {
            return self.background;
        };

        // Ambient term so shadowed areas are not pitch black.
        let mut illumination = Color::new(1.0, 1.0, 1.0) * self.ambient;

        for light in &self.lights {
            if self.in_shadow(surface.point, light) {
                continue;
            }
            let to_light = (light.position - surface.point).normalize();
            // Lambert's law. The max() matters: a surface facing away gives a
            // negative dot product and would otherwise subtract light.
            let diffuse_factor = surface.normal.dot(to_light).max(0.0);
            illumination += light.color * (diffuse_factor * light.intensity);
        }

        // Clamping the illumination before the multiply means several lamps
        // can never make a surface brighter than its own color.
        let mut color = surface.material.color * illumination.clamp(0.0, 1.0);

        // Bonus: mirror reflection, weighted by the material reflectivity.
        if reflections && surface.material.reflectivity > 0.0 && bounces_left > 0 {
            let reflected_ray = Ray::new(surface.point, ray.direction.reflect(surface.normal));
            let reflected_color =
                self.trace_with_bounces(&reflected_ray, reflections, bounces_left - 1);
            let reflectivity = surface.material.reflectivity;
            color = color * (1.0 - reflectivity) + reflected_color * reflectivity;
        }

        color.clamp(0.0, 1.0)
    }
}

/// A pair of objects that are inside one another, and by how much.
pub struct Collision {
    pub first: &'static str,
    pub second: &'static str,
    /// How deep the overlap runs along each axis.
    pub overlap: Vec3,
}

impl Collision {
    /// The axis the pair is least buried along, as a name and a distance.
    ///
    /// Separating them along that axis is the smallest move that fixes the
    /// overlap, so it is the one worth suggesting.
    pub fn shallowest_axis(&self) -> (&'static str, f64) {
        let (mut axis, mut depth) = ("x", self.overlap.x);
        if self.overlap.y < depth {
            (axis, depth) = ("y", self.overlap.y);
        }
        if self.overlap.z < depth {
            (axis, depth) = ("z", self.overlap.z);
        }
        (axis, depth)
    }
}
