# DEMO — the audit run sheet

Everything to run and say in front of the auditor, in order. Every command
below was executed against this repo and produces the output shown.

**How to use this:** keep this file open on a second screen. Copy each block,
paste it, and read the *Say* line while it runs.

> **Use Git Bash, not PowerShell.**
> Two commands here (`awk`, `cmp`) are Unix tools that ship with Git Bash.
> And on PowerShell, `>` redirection corrupts `.ppm` files to UTF-16 — which is
> exactly why this project has the `-o` flag.

---

## 0. Before they arrive — pre-flight

Run this **before** the audit starts. A cold build takes ~30 seconds and that
silence feels like a minute.

```bash
cd "path/to/rt"
cargo build --release
cargo test --release
cargo run --release -- all
```

Then open, ready on screen:

- [ ] The four `.ppm` files in an image viewer (GIMP / IrfanView / feh)
- [ ] `docs/DOCUMENTATION.md` in a tab
- [ ] `src/scenes.rs` in your editor — you will edit it live in step 7
- [ ] Terminal font size **increased** — they need to read it
- [ ] Notifications off

---

## 1. Opening — what it is · `00:00 – 02:00`

```bash
ls src/
cat Cargo.toml
```

Expected:

```
camera.rs  light.rs  main.rs  objects.rs  ray.rs  scene.rs  scenes.rs  vec3.rs

[package]
name = "rt"
version = "0.1.0"
edition = "2021"

[dependencies]          # <- empty. Point at this with your finger.

[profile.release]
opt-level = 3
```

> **Say:** "This is rt, a ray tracer written in Rust from scratch. There are no
> dependencies at all — the Cargo.toml dependencies section is empty, so every
> bit of maths and the image writing are mine."
>
> "It renders four object types — sphere, cube, flat plane and cylinder — with
> point lights, adjustable brightness and hard shadows, and writes .ppm images
> at any resolution."
>
> "I'll build it, render the four required images, then show you the code. Stop
> me any time."

**Two minutes maximum.** They want to see it run, not hear a preamble.

---

## 2. Render all four, live · `02:00 – 04:00`

```bash
cargo run --release -- all
```

Expected (takes about half a second):

```
rt: wrote images/sphere.ppm
rt: wrote images/plane_cube.ppm
rt: wrote images/all_objects.ppm
rt: wrote images/all_objects_other_view.ppm
```

> **Say:** "One command regenerates all four required images at 800 by 600, in
> about half a second."
>
> "It's deterministic — no random sampling anywhere, so running it again gives
> byte-identical files. Nothing is pre-baked; these come out of the code you're
> about to read."

**Do:** open all four in the viewer now and leave them open.

✅ Answers: *"Did the student provide 4 .ppm pictures?"*

---

## 3. Prove the file is really yours · `04:00 – 05:00`

```bash
head -3 images/sphere.ppm
ls -1 images/*.ppm | wc -l
```

Expected:

```
P3
800 600
255
4
```

> **Say:** "PPM is plain text — that's why the subject asks for it, nothing is
> hidden behind a library. P3 means ASCII RGB, then the dimensions, then the
> maximum channel value. Everything after that is one pixel per line, left to
> right, top to bottom — 480,000 of them."

✅ Answers the **800×600** requirement *and* shows you wrote the encoder.

---

## 4. The four images · `05:00 – 09:30`

Walk the viewer through them one at a time. Then run this to back up the
brightness claim with a number:

```bash
for f in images/*.ppm; do
  printf "%-32s %s / 255\n" "$(basename $f)" \
    "$(awk 'NR>3 {s+=($1*0.299+$2*0.587+$3*0.114); n++} END {printf "%.0f", s/n}' "$f")"
done
```

Expected:

```
all_objects.ppm                  134 / 255
all_objects_other_view.ppm       110 / 255
plane_cube.ppm                   70 / 255
sphere.ppm                       150 / 255
```

**Image 1 — sphere:**

> **Say:** "The sphere sits on a plane so it casts a shadow — the subject wants
> shadows visible in every image, and a sphere floating in empty sky has
> nothing to cast onto. The gradient across the ball is Lambert's law:
> brightness is the dot product between the surface normal and the direction to
> the lamp."

**Image 2 — deliberately dimmer:**

> **Say:** "This one is about half as bright, and that's on purpose. I turn two
> independent dials: the scene's ambient light drops from 0.15 to 0.08, and the
> lamp's intensity drops from 1.0 to 0.55."
>
> "Measured mean brightness is 70 out of 255, against 150 for the sphere scene
> — so it's not a matter of opinion, it's less than half."

**Images 3 & 4:**

> **Say:** "Image three has all four types — sphere, cube, cylinder, and the
> plane they stand on — and each casts its own shadow. Image four is the same
> world, literally the same all_objects_world() function, with only the camera
> moved. I'll prove that in a moment."

⚠️ **Point at the shadow in each of the four images with your finger.** Don't
assume they see them. That closes a whole checklist item in ten seconds.

✅ Answers 4 checklist items: sphere · dimmer plane+cube · all objects · shadows in all

---

## 5. Lower the resolution · `09:30 – 10:30`

```bash
cargo run --release -- 3 --width 200 --height 150 -o preview.ppm
head -2 preview.ppm
```

Expected:

```
rt: wrote preview.ppm
P3
200 150
```

Open `preview.ppm` — same framing, visibly blocky.

> **Say:** "Any size you like. It works because the render loop only ever deals
> in u and v between 0 and 1 — it has no idea what the resolution is. And the
> camera recomputes its aspect ratio from the flags, so the picture doesn't
> distort."

✅ Answers: *"Is it possible for you to reduce the resolution?"*

---

## 6. Move the camera — then prove it · `10:30 – 12:30`

**This is your strongest moment.** Run both commands:

```bash
cargo run --release -- 3 --camera 5.5,3,-1 --look-at 0,-0.3,-5 -o moved.ppm
cmp moved.ppm images/all_objects_other_view.ppm && echo "BYTE-IDENTICAL"
```

Expected:

```
rt: wrote moved.ppm
BYTE-IDENTICAL
```

> **Say:** "Those are scene 4's exact camera values. I just rendered **scene 3**
> with **scene 4's camera** and got a file byte-identical to my submitted image
> four. That's proof those two images are one world seen from two positions —
> not two scenes built to look alike."

`cmp` prints nothing when files match, which is why we add the `&& echo`.

Want more angles? Any of these:

```bash
cargo run --release -- 3 --camera 0,8,-4 --look-at 0,-1,-5 -o top.ppm
cargo run --release -- 3 --fov 25 -o telephoto.ppm
cargo run --release -- 3 --fov 100 -o wide.ppm
```

✅ Answers: *"Does moving the camera show the same scene from a new viewpoint?"*

---

## 7. Build a scene live · `12:30 – 14:00`

The checklist asks you to **construct** a scene. Move the sphere in front of
them. Either edit `src/scenes.rs` in your editor, or run this:

```bash
sed -i 's/Vec3::new(-2\.2, 0\.0, -5\.0)/Vec3::new(1.0, 1.0, 1.0)/' src/scenes.rs
cargo run --release -- 3 -o custom.ppm
```

Open `custom.ppm` — the red sphere has jumped up and to the right.

> **Say:** "Scenes are ordinary Rust — a list of objects, a list of lights, and
> a camera. To move anything I change its position vector and re-run; the
> rebuild takes about a second."

**Then put it back — do not skip this:**

```bash
git checkout src/scenes.rs
cargo run --release -- all
```

✅ Answers: *"Using the ray tracer construct any scene you want"* and *"Does the
image correspond to the scene you created?"*

---

## 8. Show the documentation · `14:00 – 15:30`

Open `docs/DOCUMENTATION.md` and scroll to each heading while you talk. To find
them fast:

```bash
grep -n "^###" docs/DOCUMENTATION.md
```

Expected:

```
67:### Creating the objects
114:### Changing the brightness
131:### Changing the camera position and angle
164:### Reflections (bonus)
```

> **Say:** "The documentation is in two files. HOW_TO_RUN.md is the step-by-step
> for someone who has never seen the project. This one, DOCUMENTATION.md, is
> the reference."
>
> "Here is *Creating the objects* — all four constructors with every argument
> commented. Here is *Changing the brightness* — ambient for the whole scene,
> intensity per lamp. And *Changing the camera position and angle* — in code,
> and the same values as command-line flags."

⚠️ Point at each **heading**. Don't read the contents aloud.

✅ Answers: *"Did the student provide clear documentation (create elements,
change brightness, move the camera)?"*

---

## 9. The bonus, then finish on the tests · `21:30 – 23:00`

```bash
cargo run --release -- 3 --reflect -o shiny.ppm
cargo test --release
```

Expected:

```
rt: wrote shiny.ppm
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Open `shiny.ppm` — the floor and sphere are mirror-like.

> **Say:** "Reflective objects are on the subject's bonus list. When a ray hits a
> reflective surface I bounce it and the tracer calls itself along the new
> direction, four bounces deep, then mixes the result in by the material's
> reflectivity. It's behind a flag and off by default so the standard render
> stays fast."
>
> "And eight tests, each with a hand-computed answer — a sphere five units away
> with radius one must be hit at exactly t = 4. So the maths is verified
> independently of what the picture looks like."

**Finish on the tests, not the bonus.** The last thing they hear before
questions should be a proof, not decoration.

---

## 10. Clean up after the audit

```bash
rm -f preview.ppm moved.ppm custom.ppm shiny.ppm top.ppm telephoto.ppm wide.ppm
git checkout src/
git status --short
```

`git status` must print nothing.

---

## Quick reference — the whole demo in one block

If you just want every command in order with nothing between them:

```bash
# 1. opening
ls src/ && cat Cargo.toml

# 2. render all four
cargo run --release -- all

# 3. prove the format
head -3 images/sphere.ppm && ls -1 images/*.ppm | wc -l

# 4. brightness numbers
for f in images/*.ppm; do
  printf "%-32s %s / 255\n" "$(basename $f)" \
    "$(awk 'NR>3 {s+=($1*0.299+$2*0.587+$3*0.114); n++} END {printf "%.0f", s/n}' "$f")"
done

# 5. lower the resolution
cargo run --release -- 3 --width 200 --height 150 -o preview.ppm && head -2 preview.ppm

# 6. move the camera, then prove it
cargo run --release -- 3 --camera 5.5,3,-1 --look-at 0,-0.3,-5 -o moved.ppm
cmp moved.ppm images/all_objects_other_view.ppm && echo "BYTE-IDENTICAL"

# 7. build a scene live, then restore
sed -i 's/Vec3::new(-2\.2, 0\.0, -5\.0)/Vec3::new(1.0, 1.0, 1.0)/' src/scenes.rs
cargo run --release -- 3 -o custom.ppm
git checkout src/scenes.rs && cargo run --release -- all

# 8. documentation
grep -n "^###" docs/DOCUMENTATION.md

# 9. bonus + tests
cargo run --release -- 3 --reflect -o shiny.ppm
cargo test --release

# 10. clean up
rm -f preview.ppm moved.ppm custom.ppm shiny.ppm top.ppm telephoto.ppm wide.ppm
git checkout src/ && git status --short
```

---

## Checklist coverage

| Checklist item | Step |
|----------------|------|
| Construct any scene including one of all objects | 7 |
| Does the image correspond to the scene you created? | 7 |
| Is it possible to reduce the resolution? | 5 |
| Same scene from a different perspective? | 6 |
| Did the student provide 4 `.ppm` pictures? | 2 |
| One image with a sphere? | 4 |
| Flat plane + cube with lower brightness? | 4 |
| One image with all object types? | 4 |
| Same scene, camera in another position? | 4, 6 |
| Shadows visible in all pictures? | 4 |
| Clear documentation? | 8 |
| Bonus: reflective objects | 9 |

---

## If something goes wrong

| Problem | Fix |
|---------|-----|
| `awk: command not found` | You're in PowerShell. Open **Git Bash**. The numbers are also in `docs/DOCUMENTATION.md` if you can't run it. |
| `cmp` prints `differ` | Your submitted image is stale. Run `cargo run --release -- all` and try again. |
| The `.ppm` won't open | The viewer doesn't support PPM — use GIMP or IrfanView. Never create the file with `>`, always `-o`. |
| Build fails on their machine | Show `cargo --version`; the project needs edition 2021. There are **no dependencies**, so nothing can fail to download. |
| You edited something and lost track | `git checkout src/` then `cargo run --release -- all` |
| A question you can't answer | "I'm not sure — my instinct is X, but I'd need to check." Then fall back to the four lines: ray per pixel → closest hit → light check → write colour. |

---

## Timing

| Segment | Time | Step |
|---------|------|------|
| Opening | 2 min | 1 |
| Render all four | 2 min | 2 |
| Prove the format | 1 min | 3 |
| The four images | 4.5 min | 4 |
| Lower the resolution | 1 min | 5 |
| Move the camera | 2 min | 6 |
| Build a scene live | 1.5 min | 7 |
| Documentation | 1.5 min | 8 |
| Code walkthrough | 6 min | — |
| Bonus + tests | 1.5 min | 9 |
| Questions | 2 min | — |

The code walkthrough and Q&A have no commands — they are covered in
`docs/DOCUMENTATION.md` and in the study guide.

**Golden rule: run first, explain second.** Show the picture, *then* say why it
looks like that.
