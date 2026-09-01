# rt

A ray tracer written in Rust from scratch. It renders scenes containing
spheres, cubes, flat planes and cylinders with point lights, shadows and
optional reflections, and outputs `.ppm` images. The camera, the light and the
positions of the objects can all be set from the command line, so one build
covers every scene variation, and no object can be placed inside another.

See [docs/DOCUMENTATION.md](docs/DOCUMENTATION.md) for a full guide on how to
build scenes, move the camera, change brightness and render images.

## Quick start

```console
# render the 4 required sample scenes into ./images
cargo run --release -- all

# render a single scene to a file
# (use -o, not `>`: PowerShell corrupts redirected output to UTF-16)
cargo run --release -- 1 -o sphere.ppm

# custom resolution
cargo run --release -- 3 --width 400 --height 300 -o preview.ppm

# move the camera without editing any code
cargo run --release -- 3 --camera 5.5,3,-1 --look-at 0,-0.3,-5 -o moved.ppm

# move the light, or rearrange the objects, without editing any code
cargo run --release -- 3 --light -6,2,-1.5 -o lit_from_the_left.ppm
cargo run --release -- 3 --move sphere:2.2,0,-5 --move cylinder:-2.2,-1,-4.8 -o swapped.ppm

# a move that would bury one object in another is refused before rendering
cargo run --release -- 3 --move sphere:0,-0.35,-4.5 -o bad.ppm

# enable the reflection bonus
cargo run --release -- 3 --reflect -o shiny.ppm
```

See [HOW_TO_RUN.md](HOW_TO_RUN.md) for a step-by-step guide.

## Documentation

| File | What it covers |
|------|----------------|
| [HOW_TO_RUN.md](HOW_TO_RUN.md) | Step-by-step: install, build, render, change resolution, move the camera |
| [gallery.html](gallery.html) | 101 renders side by side: camera, light direction, brightness, object layout |
| [DEMO.md](DEMO.md) | The audit run sheet: every command to run and what to say, in order |
| [docs/DOCUMENTATION.md](docs/DOCUMENTATION.md) | Reference: creating objects, changing brightness, moving the camera |
| [docs/subject.md](docs/subject.md) | The official project subject, copied from 01-edu/public |
| [docs/audit.md](docs/audit.md) | The official audit checklist, copied from 01-edu/public |
