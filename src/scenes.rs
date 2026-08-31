//! The four sample scenes required by the subject. Edit these (or add your
//! own) to build different images — see docs/DOCUMENTATION.md.

use crate::camera::Camera;
use crate::light::Light;
use crate::objects::{Cube, Cylinder, Material, Plane, Sphere};
use crate::scene::Scene;
use crate::vec3::{Color, Vec3};

const SKY: Color = Color::new(0.55, 0.70, 0.85);

/// Scene 1: a single sphere resting on a ground plane, so the sphere casts a
/// visible shadow. This is the brightest of the four scenes.
pub fn sphere(aspect_ratio: f64) -> (Scene, Camera) {
    let mut scene = Scene::new(0.15, SKY);
    // Ground plane placed exactly at the bottom of the sphere.
    scene.add(Box::new(Plane::new(
        Vec3::new(0.0, -1.2, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Material::matte(Color::new(0.75, 0.75, 0.78)),
    )));
    scene.add(Box::new(Sphere::new(
        Vec3::new(0.0, 0.0, -4.0),
        1.2,
        Material::reflective(Color::new(0.85, 0.20, 0.20), 0.25),
    )));
    scene.add_light(Light::new(Vec3::new(4.0, 6.0, 2.0), 1.0));

    let camera = Camera::new(
        Vec3::new(0.0, 0.8, 2.0),
        Vec3::new(0.0, 0.0, -4.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect_ratio,
    );
    (scene, camera)
}

/// Scene 2: a flat plane and a cube, dimmer than the sphere scene.
pub fn plane_and_cube(aspect_ratio: f64) -> (Scene, Camera) {
    // Lower ambient light and lower lamp intensity than in `sphere`.
    let mut scene = Scene::new(0.08, SKY * 0.55);
    scene.add(Box::new(Plane::new(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Material::matte(Color::new(0.55, 0.55, 0.60)),
    )));
    scene.add(Box::new(Cube::new(
        Vec3::new(0.0, -0.25, -4.5),
        1.5,
        Material::matte(Color::new(0.20, 0.45, 0.85)),
    )));
    scene.add_light(Light::new(Vec3::new(3.0, 5.0, 1.0), 0.55));

    let camera = Camera::new(
        Vec3::new(0.0, 1.0, 1.5),
        Vec3::new(0.0, -0.3, -4.5),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect_ratio,
    );
    (scene, camera)
}

/// Shared world for scenes 3 and 4: one of every object.
fn all_objects_world() -> Scene {
    let mut scene = Scene::new(0.15, SKY);
    scene.add(Box::new(Plane::new(
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Material::reflective(Color::new(0.60, 0.60, 0.60), 0.15),
    )));
    scene.add(Box::new(Sphere::new(
        Vec3::new(-2.2, 0.0, -5.0),
        1.0,
        Material::reflective(Color::new(0.85, 0.20, 0.20), 0.30),
    )));
    scene.add(Box::new(Cube::new(
        Vec3::new(0.0, -0.35, -4.5),
        1.3,
        Material::matte(Color::new(0.20, 0.45, 0.85)),
    )));
    scene.add(Box::new(Cylinder::new(
        Vec3::new(2.2, -1.0, -5.5),
        0.7,
        2.2,
        Material::matte(Color::new(0.20, 0.75, 0.35)),
    )));
    // A single lamp, so every object casts exactly one shadow. A second fill
    // light would lift the shaded sides, but it also gives each object a
    // second shadow going the other way, which reads as a bug.
    scene.add_light(Light::new(Vec3::new(4.0, 7.0, 2.0), 1.0));
    scene
}

/// Scene 3: every object, seen from the front.
pub fn all_objects(aspect_ratio: f64) -> (Scene, Camera) {
    let camera = Camera::new(
        Vec3::new(0.0, 1.2, 2.0),
        Vec3::new(0.0, -0.2, -5.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect_ratio,
    );
    (all_objects_world(), camera)
}

/// Scene 4: the exact same world as scene 3, from another point of view.
pub fn all_objects_other_view(aspect_ratio: f64) -> (Scene, Camera) {
    let camera = Camera::new(
        Vec3::new(5.5, 3.0, -1.0),
        Vec3::new(0.0, -0.3, -5.0),
        Vec3::new(0.0, 1.0, 0.0),
        60.0,
        aspect_ratio,
    );
    (all_objects_world(), camera)
}
