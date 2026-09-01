# rt

A ray tracer written in Rust from scratch. It renders scenes containing
spheres, cubes, flat planes and cylinders with point lights, shadows and
optional reflections, and outputs `.ppm` images.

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

# enable the reflection bonus
cargo run --release -- 3 --reflect -o shiny.ppm
```

See [HOW_TO_RUN.md](HOW_TO_RUN.md) for a step-by-step guide.

## Documentation

| File | What it covers |
|------|----------------|
| [HOW_TO_RUN.md](HOW_TO_RUN.md) | Step-by-step: install, build, render, change resolution, move the camera |
| [gallery.html](gallery.html) | 61 renders side by side: every flag, every light and object change |
| [DEMO.md](DEMO.md) | The audit run sheet: every command to run and what to say, in order |
| [docs/DOCUMENTATION.md](docs/DOCUMENTATION.md) | Reference: creating objects, changing brightness, moving the camera |
| [docs/subject.md](docs/subject.md) | The official project subject, copied from 01-edu/public |
| [docs/audit.md](docs/audit.md) | The official audit checklist, copied from 01-edu/public |
