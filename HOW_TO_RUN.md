# How to run `rt`

A ray tracer written in Rust with **no external dependencies** — only the
standard library. If you have Rust installed, nothing else is needed.

---

## 1. Requirements

| Need | Version | Check with |
|------|---------|-----------|
| Rust toolchain | 1.70+ (edition 2021) | `rustc --version` |
| Cargo | ships with Rust | `cargo --version` |

Don't have Rust? Install it from [rustup.rs](https://rustup.rs).

---

## 2. Build it

```bash
cargo build --release
```

Always use `--release`. The debug build does the same work but is roughly
**20x slower**, because ray tracing is a pure number-crunching workload.

---

## 3. Render the four required images

One command produces all four `.ppm` files into `images/`:

```bash
cargo run --release -- all
```

Expected output:

```
rt: wrote images/sphere.ppm
rt: wrote images/plane_cube.ppm
rt: wrote images/all_objects.ppm
rt: wrote images/all_objects_other_view.ppm
```

The whole batch takes well under a second.

---

## 4. Render one scene at a time

```bash
cargo run --release -- 1 -o sphere.ppm
```

| Scene | Name | What you get |
|-------|------|--------------|
| `1` | `sphere` | A red sphere on a plane, casting a shadow |
| `2` | `plane-cube` | A flat plane and a blue cube, dimly lit |
| `3` | `all-objects` | Sphere + cube + cylinder + plane |
| `4` | `other-view` | The same world as scene 3, camera moved |

Both forms work — `cargo run --release -- 1` and
`cargo run --release -- sphere` are the same thing.

> ### ⚠️ Use `-o`, not `>`
>
> On **Windows PowerShell**, `cargo run -- 1 > sphere.ppm` writes the file as
> UTF-16 and the resulting `.ppm` will not open in any image viewer. The `-o`
> flag writes the bytes directly and is safe on every platform.

---

## 5. Change the resolution

Any width and height you like:

```bash
# quick low-res preview
cargo run --release -- 3 --width 200 --height 150 -o preview.ppm

# large render
cargo run --release -- 3 --width 1920 --height 1080 -o big.ppm
```

The camera adapts its aspect ratio automatically, so the framing stays
correct at any resolution — you get the same picture, just more or fewer
pixels.

---

## 6. Move the camera

Any scene can be viewed from anywhere without touching the source:

```bash
cargo run --release -- 3 --camera 5.5,3,-1 --look-at 0,-0.3,-5 -o moved.ppm
```

| Flag | Meaning |
|------|---------|
| `--camera x,y,z` | Where the camera stands |
| `--look-at x,y,z` | The point it aims at |
| `--fov <degrees>` | Vertical field of view (default 60) |

Those particular numbers are worth knowing: they are exactly the camera used
by scene 4. Rendering **scene 3 with scene 4's camera produces a
byte-identical file** to `images/all_objects_other_view.ppm`:

```bash
cargo run --release -- 3 --camera 5.5,3,-1 --look-at 0,-0.3,-5 -o proof.ppm
cmp proof.ppm images/all_objects_other_view.ppm    # no output = identical
```

That is the clearest possible demonstration that scenes 3 and 4 are the same
world seen from two viewpoints, rather than two separately built scenes.

Try a few of your own:

```bash
# from above, looking down
cargo run --release -- 3 --camera 0,8,-4 --look-at 0,-1,-5 -o top.ppm

# telephoto — narrow field of view
cargo run --release -- 3 --fov 25 -o zoomed.ppm
```

---

## 7. Bonus: reflections

```bash
cargo run --release -- 3 --reflect -o shiny.ppm
```

The floor and the sphere become mirror-like. Reflections are off by default
so the standard render stays fast.

---

## 7b. Moving the light and the objects

The lamp and the objects are flags too, so a whole set of lighting scenarios
comes out of one build:

```bash
# light from the left, from above, and from the upper right
cargo run --release -- 3 --light -6,2,-1.5 -o left.ppm
cargo run --release -- 3 --light 0,8,-1.5  -o above.ppm
cargo run --release -- 3 --light 6,7,-1.5  -o upper_right.ppm

# dimmer lamp, and darker shadows
cargo run --release -- 3 --light-intensity 0.4 -o dim.ppm
cargo run --release -- 3 --ambient 0.0 -o hard_shadows.ppm

# rearrange the objects; --move may be repeated
cargo run --release -- 3 --move sphere:2.2,0,-5 --move cylinder:-2.2,-1,-4.8 -o swapped.ppm
```

The object names are `sphere`, `cube`, `cylinder` and `plane`. A shadow always
points directly away from the lamp, so moving the lamp left swings the shadows
right, and raising the lamp shortens them.

A `--move` that would put one object inside another is refused before anything
is rendered — see section 7c.

---

## 7c. Objects cannot be put inside one another

Two solid objects in the same place is not a scene, it is a mistake, and it
looks like one: the surfaces cut through each other and the shadows stop making
sense. Every pair of objects is checked before a single pixel is traced:

```bash
cargo run --release -- 3 --move sphere:0,-0.35,-4.5 -o bad.ppm
```

```
rt: the sphere and the cube are inside each other by 1.30 x 1.30 x 1.30.
Separate them by more than 1.30 along x, make one smaller, or pass
--allow-overlap to render them as they are.
```

The message names both objects, says how deep the overlap runs on each axis,
and gives the cheapest way out — the shortest distance along one axis that
separates them.

Three things worth knowing:

| | |
|---|---|
| **Touching is allowed** | Every sample scene rests its objects exactly on the ground, so a shared face is fine. Only genuine overlap is refused. |
| **The plane is exempt** | It is infinite, so it has no bounding box, and everything is meant to be standing on it. |
| **The test is deliberately generous** | What is compared is each object's upright bounding box, which is exact for a cube but slightly larger than a sphere or a cylinder. A sphere very close to the corner of a cube can be refused although the surfaces never quite meet. |

`--allow-overlap` renders anyway, for the case where the test is being too
careful or where the overlap is the point:

```bash
cargo run --release -- 3 --move sphere:0,-0.35,-4.5 --allow-overlap -o merged.ppm
```

---

## 8. Everything the CLI accepts

```
Usage: rt <scene> [options]

Scenes:
  1 | sphere       a single sphere
  2 | plane-cube   a flat plane and a cube (lower brightness)
  3 | all-objects  one of each object (sphere, cube, cylinder, plane)
  4 | other-view   scene 3 from another camera position
  all              render the four scenes into ./images

Options:
  --width <n>       image width in pixels  (default 800)
  --height <n>      image height in pixels (default 600)
  -o <file>         write the image to <file> instead of stdout
  --reflect         enable the reflection bonus
  --camera x,y,z    move the camera to this position
  --look-at x,y,z   aim the camera at this point
  --fov <degrees>   vertical field of view (default 60)
  --light x,y,z     move the light to this position
  --light-intensity <n>  lamp brightness (1.0 is the normal lamp)
  --ambient <n>     base light on every surface, which sets shadow depth
  --move <name>:x,y,z    move one object; name is sphere, cube, cylinder or
                    plane. May be given more than once.
  --allow-overlap   render even if two objects share the same space
```

Run `cargo run --release -- --help` to see it yourself.

---

## 9. Viewing a `.ppm` file

`.ppm` is a plain-text image format. It opens directly in **GIMP**,
**IrfanView**, **feh**, or the VS Code *Image Preview* extension.

To convert one to PNG:

```bash
# with ImageMagick
magick images/sphere.ppm sphere.png
```

You can also just open the file in a text editor — the first three lines are
the header (`P3`, dimensions, max value), and every line after that is one
pixel as `R G B`.

---

## 10. Running the tests

```bash
cargo test --release
```

8 unit tests cover the vector maths and every ray/object intersection
(sphere hit, sphere miss, plane, cube face, cylinder side and cap).

---

## 11. Making your own scene

Scenes are ordinary Rust functions in [`src/scenes.rs`](src/scenes.rs).
Copy one, change the numbers, and add it to the `match` in
[`src/main.rs`](src/main.rs).

```rust
let mut scene = Scene::new(0.15, SKY);          // ambient light, background

scene.add(Box::new(Sphere::new(
    Vec3::new(1.0, 1.0, 1.0),                    // move it anywhere
    1.0,                                         // radius
    Material::matte(Color::new(0.85, 0.2, 0.2)), // colour
)));

scene.add_light(Light::new(Vec3::new(4.0, 6.0, 2.0), 1.0)); // position, brightness

let camera = Camera::new(
    Vec3::new(0.0, 1.0, 2.0),   // where the camera stands
    Vec3::new(0.0, 0.0, -5.0),  // what it looks at
    Vec3::new(0.0, 1.0, 0.0),   // up
    60.0,                        // field of view
    aspect,
);
```

Full details in [docs/DOCUMENTATION.md](docs/DOCUMENTATION.md).

---

## 12. See every option side by side

[`gallery.html`](gallery.html) is a single self-contained page with 101 renders
grouped into fifteen comparisons: the four required scenes, eight camera
positions, five fields of view, five resolutions, reflections on and off, six
light positions, a nine-way light compass, a seven-step left-to-right light
sweep, a five-step light rise, five light intensities, four ambient levels, ten
object positions, a fifteen-cell grid of five light directions against three
object arrangements, four shots of the overlap guard allowing and refusing a
placement, and ten object sizes.

Every image but the last ten carries the exact command that produced it; the
last ten change a size, which has no flag, so those carry the line of
`src/scenes.rs` instead. Open it in any browser — no server needed.

---

## 13. If Windows says "Access is denied"

`rt` writes the file for you, so the two usual causes are handled:

| What you did | What happens now |
|--------------|------------------|
| `-o images` (a directory, not a file) | A message telling you to give `-o` a file name |
| `-o out/render.ppm` where `out/` does not exist | The directory is created for you |
| The target file has the Windows read-only attribute | The attribute is cleared and the write retried |

If it still fails, the file is genuinely locked — usually because an image
viewer still has it open. Close the viewer and run the command again. You do
not need an administrator shell.

**A separate one, and not something the program can fix:** on a machine with
Smart App Control turned on, Windows sometimes refuses to start a freshly
compiled `target/release/rt.exe` with *"An Application Control policy has
blocked this file"* or a bare *Permission denied*. Smart App Control judges
each unsigned binary on its own, and the verdict sticks to that exact build, so
waiting does not help.

Building again does. Rust does not produce a byte-identical executable twice,
so the new build is judged fresh and normally runs:

```bash
touch src/main.rs && cargo build --release
```

Check whether the policy is on. In **PowerShell** (not Git Bash, which mangles
the `/v` into a path):

```powershell
reg query "HKLM\SYSTEM\CurrentControlSet\Control\CI\Policy" /v VerifiedAndReputablePolicyState
```

`1` means it is enforcing. Leave it that way — it is a security setting, and on
Windows 11 it cannot be switched back on once turned off without reinstalling.
