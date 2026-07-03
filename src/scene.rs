use crate::light::Light;
use crate::objects::{HitRecord, Object};
use crate::ray::Ray;
use crate::vec3::Color;

/// Small offset used to avoid self-intersection ("shadow acne").
const EPSILON: f64 = 1e-4;
/// Maximum number of reflection bounces (bonus feature).
const MAX_DEPTH: u32 = 4;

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

    /// Closest intersection of `ray` with any object in the scene.
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest = t_max;
        let mut best = None;
        for object in &self.objects {
            if let Some(hit) = object.hit(ray, t_min, closest) {
                closest = hit.t;
                best = Some(hit);
            }
        }
        best
    }

    /// True if something blocks the segment between a point and a light.
    fn in_shadow(&self, point: crate::vec3::Vec3, light: &Light) -> bool {
        let to_light = light.position - point;
        let distance = to_light.length();
        let shadow_ray = Ray::new(point, to_light);
        self.hit(&shadow_ray, EPSILON, distance).is_some()
    }

    /// Color seen along `ray`. Lambertian shading + hard shadows, plus
    /// mirror reflections when `reflections` is enabled.
    pub fn trace(&self, ray: &Ray, reflections: bool) -> Color {
        self.trace_depth(ray, reflections, MAX_DEPTH)
    }

    fn trace_depth(&self, ray: &Ray, reflections: bool, depth: u32) -> Color {
        let Some(hit) = self.hit(ray, EPSILON, f64::INFINITY) else {
            return self.background;
        };

        // Ambient term so shadowed areas are not pitch black.
        let mut illumination = Color::new(1.0, 1.0, 1.0) * self.ambient;

        for light in &self.lights {
            if self.in_shadow(hit.point, light) {
                continue;
            }
            let to_light = (light.position - hit.point).normalize();
            let diffuse = hit.normal.dot(to_light).max(0.0);
            illumination += light.color * (diffuse * light.intensity);
        }

        let mut color = hit.material.color * illumination.clamp(0.0, 1.0);

        // Bonus: mirror reflection, weighted by the material reflectivity.
        if reflections && hit.material.reflectivity > 0.0 && depth > 0 {
            let reflected = Ray::new(hit.point, ray.direction.reflect(hit.normal));
            let reflected_color = self.trace_depth(&reflected, reflections, depth - 1);
            let k = hit.material.reflectivity;
            color = color * (1.0 - k) + reflected_color * k;
        }

        color.clamp(0.0, 1.0)
    }
}
