# rt — documentation

`rt` is a ray tracer: for every pixel of the output image it shoots a ray
from the camera into the scene, finds the closest object it hits, and shades
that point using the scene lights (with hard shadows and an optional mirror
reflection bonus). The result is written as an ASCII `.ppm` (P3) image.

## Features

- Four object types: **sphere**, **cube**, **flat plane** and **cylinder**
- Objects can be placed anywhere in the scene (world coordinates)
- Movable camera (`look_from` / `look_at` / field of view)
- Point lights with configurable intensity + global ambient light
- Hard shadows (a surface lit only by ambient light when a light is blocked)
- Objects are checked for overlap before rendering, so none can be placed
  inside another
- Any output resolution (`--width` / `--height`)
- Bonus: mirror reflections (`--reflect` flag, per-material reflectivity)

## Rendering images

```console
# the four sample scenes, written to ./images at 800x600
cargo run --release -- all

# one scene straight to a file
cargo run --release -- 1 -o sphere.ppm

# smaller image for quick previews
cargo run --release -- 3 --width 400 --height 300 -o preview.ppm

# with the reflection bonus enabled
cargo run --release -- 4 --reflect -o reflective.ppm
```

Scene names: `1`/`sphere`, `2`/`plane-cube`, `3`/`all-objects`, `4`/`other-view`.

> **Prefer `-o file.ppm` over `> file.ppm`.** Shell redirection works on
> Linux/macOS, but **Windows PowerShell** re-encodes redirected output as
> UTF-16, which produces a `.ppm` no image viewer can open. The `-o` flag
> writes the bytes itself and is safe on every platform.

## The four sample images

`cargo run --release -- all` regenerates all four, each 800x600, into `images/`:

| # | File | Contents | Mean brightness |
|---|------|----------|-----------------|
| 1 | `sphere.ppm` | A sphere on a ground plane, casting a shadow | 150 / 255 |
| 2 | `plane_cube.ppm` | A flat plane and a cube, **deliberately dimmer** | 70 / 255 |
| 3 | `all_objects.ppm` | Sphere + cube + cylinder + plane, front view | 134 / 255 |
| 4 | `all_objects_other_view.ppm` | The **same world as #3**, camera moved | 110 / 255 |

Scene 2 is lit at roughly **half** the brightness of scene 1 (ambient `0.08`
vs `0.15`, light intensity `0.55` vs `1.0`), which is the "reduced brightness"
the subject asks for. Every one of the four images contains at least one
object shadow.

Scenes 3 and 4 call the *same* `all_objects_world()` function and differ only
in their `Camera`, which is what makes them a genuine change of viewpoint
rather than a second, separately-built scene.

## Building a scene

Scenes are plain Rust code in [`src/scenes.rs`](../src/scenes.rs). A scene is
a list of objects plus a list of lights, and a camera. Everything below can be
pasted into a scene function.

### Creating the objects

```rust
use crate::objects::{Cube, Cylinder, Material, Plane, Sphere};
use crate::vec3::{Color, Vec3};

// A matte red sphere centered on (1, 1, 1) with radius 1.
let sphere = Sphere::new(
    Vec3::new(1.0, 1.0, 1.0),          // center
    1.0,                               // radius
    Material::matte(Color::new(0.85, 0.2, 0.2)),
);

// An axis-aligned cube given by center point and edge length.
let cube = Cube::new(
    Vec3::new(0.0, 0.0, -4.0),         // center
    1.5,                               // edge length
    Material::matte(Color::new(0.2, 0.45, 0.85)),
);

// An infinite flat plane given by a point on it and its normal.
let floor = Plane::new(
    Vec3::new(0.0, -1.0, 0.0),         // point on the plane
    Vec3::new(0.0, 1.0, 0.0),          // normal (this one faces up)
    Material::matte(Color::new(0.6, 0.6, 0.6)),
);

// A vertical cylinder given by the center of its bottom disc,
// its radius and its height.
let cylinder = Cylinder::new(
    Vec3::new(2.0, -1.0, -5.0),        // bottom center
    0.7,                               // radius
    2.2,                               // height
    Material::matte(Color::new(0.2, 0.75, 0.35)),
);

// Register them in the scene:
scene.add(Box::new(sphere));
scene.add(Box::new(cube));
scene.add(Box::new(floor));
scene.add(Box::new(cylinder));
```

To move an object, change its position vector — e.g. rendering the sphere at
`(1, 1, 1)` instead of the origin is just `Vec3::new(1.0, 1.0, 1.0)` as its
center.

You do not have to edit the source to do that. `--move` takes the object's
name and the position to put it at, and may be repeated:

```console
cargo run --release -- 3 --move sphere:0,1.8,-5 -o floating.ppm
cargo run --release -- 3 --move sphere:2.2,0,-5 --move cylinder:-2.2,-1,-4.8 -o swapped.ppm
```

The names are `sphere`, `cube`, `cylinder` and `plane`. The position is the
object's defining point: the centre of a sphere or a cube, the centre of the
bottom disc of a cylinder, and any point lying on a plane. A size is *not*
exposed this way, because it is fixed when the object is built — change a
radius, a side length or a height in `src/scenes.rs`.

### Objects cannot be put inside one another

Two solid objects in the same place is not a scene, it is a mistake, and it
looks like one: the surfaces cut through each other and the shadows stop making
sense. So before anything is traced, every pair of objects is checked, and a
scene that has one object buried in another is refused with the names and the
depth:

```console
$ cargo run --release -- 3 --move sphere:0,-0.35,-4.5 -o bad.ppm
rt: the sphere and the cube are inside each other by 1.30 x 1.30 x 1.30.
Separate them by more than 1.30 along x, make one smaller, or pass
--allow-overlap to render them as they are.
```

The check happens once, after the scene is built and after any `--move`, so it
catches a hand-edited `src/scenes.rs` as well as a bad flag, and it costs
nothing per pixel.

What is compared is each object's **axis-aligned bounding box** — the smallest
upright box that contains it. For a cube that box is the shape exactly; for a
sphere and a cylinder it is a little larger than the shape, so a sphere resting
near the corner of a cube can be refused although the two surfaces never quite
meet. Being too careful is the safe direction to be wrong in, and
`--allow-overlap` renders the scene anyway when the placement really is fine
(or when the overlap is the point).

Objects that merely *touch* are allowed, which matters because every sample
scene rests its objects exactly on the ground plane. The plane itself is
excluded from the check: it is infinite, so it has no box, and everything is
supposed to be sitting on it.

### Changing the brightness

Brightness comes from two places:

```rust
// 1. The ambient light of the scene: base light every surface receives.
//    First argument of Scene::new — 0.0 = pitch black shadows.
let mut scene = Scene::new(0.15, background_color);

// 2. Each light's intensity: 1.0 is a normal lamp, 0.5 is half as bright.
scene.add_light(Light::new(Vec3::new(4.0, 6.0, 2.0), 1.0));  // bright
```

The `plane-cube` sample scene is dimmer than the `sphere` one exactly this
way: it uses `ambient = 0.08` and a light intensity of `0.55`.

> **One lamp per scene, on purpose.** Adding a second light is supported —
> `add_light` can be called any number of times — but every extra lamp gives
> every object **another shadow**, pointing away from that lamp. All four
> sample scenes use a single light so each object casts exactly one shadow.
> To lift the shaded side of an object, raise `ambient` rather than adding a
> fill light.

Both numbers, and the position of the lamp, are also on the command line:

```console
cargo run --release -- 3 --light -6,2,-1.5 -o from_the_left.ppm
cargo run --release -- 3 --light-intensity 0.4 -o dim.ppm
cargo run --release -- 3 --ambient 0.0 -o black_shadows.ppm
```

`--light` moves every lamp in the scene, which is one lamp in all four sample
scenes. A shadow always points directly away from the lamp, so moving the lamp
left swings the shadows right; raising it shortens them.
[`gallery.html`](../gallery.html) shows the whole range of this side by side.

### Changing the camera position and angle

```rust
use crate::camera::Camera;

let camera = Camera::new(
    Vec3::new(0.0, 1.2, 2.0),   // look_from: where the camera stands
    Vec3::new(0.0, 0.0, -5.0),  // look_at:   the point it aims at
    Vec3::new(0.0, 1.0, 0.0),   // up vector, (0,1,0) unless you want to roll
    60.0,                        // vertical field of view in degrees
    aspect,                      // width / height, passed in by main
);
```

Moving `look_from` while keeping `look_at` produces the same scene from a
different perspective — that is exactly how scene 4 reuses the world of
scene 3.

You do not have to edit the source to do this. The same three parameters are
exposed on the command line:

```console
cargo run --release -- 3 --camera 5.5,3,-1 --look-at 0,-0.3,-5 -o moved.ppm
cargo run --release -- 3 --fov 25 -o telephoto.ppm
```

Those coordinates are scene 4's camera, so that first command renders scene 3
into a file that is **byte-identical** to `images/all_objects_other_view.ppm`:

```console
cmp moved.ppm images/all_objects_other_view.ppm   # silent = identical
```

### Reflections (bonus)

Materials built with `Material::reflective(color, k)` mix `k` (0.0–1.0) of
the mirrored image into their own color. Reflections are ignored unless the
`--reflect` flag is passed, so the base render stays fast.

## PPM output format

The generated file is a P3 (ASCII) portable pixmap:

```
P3          <- format tag
800 600     <- width, height
255         <- maximum channel value
r g b       <- one pixel per line, top-left to bottom-right
...
```

Most image viewers (and GIMP, IrfanView, feh...) open `.ppm` directly.
