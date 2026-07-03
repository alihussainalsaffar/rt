mod camera;
mod light;
mod objects;
mod ray;
mod scene;
mod scenes;
mod vec3;

use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process::exit;

use camera::Camera;
use scene::Scene;

const USAGE: &str = "\
Usage: rt <scene> [options]

Scenes:
  1 | sphere       a single sphere
  2 | plane-cube   a flat plane and a cube (lower brightness)
  3 | all-objects  one of each object (sphere, cube, cylinder, plane)
  4 | other-view   scene 3 from another camera position
  all              render the four scenes into ./images

Options:
  --width <n>    image width in pixels  (default 800)
  --height <n>   image height in pixels (default 600)
  -o <file>      write the image to <file> instead of stdout
  --reflect      enable the reflection bonus
";

struct Options {
    scene: String,
    width: usize,
    height: usize,
    output: Option<String>,
    reflections: bool,
}

fn parse_args() -> Options {
    let mut args = env::args().skip(1);
    let mut options = Options {
        scene: String::new(),
        width: 800,
        height: 600,
        output: None,
        reflections: false,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--width" => options.width = expect_number(args.next(), "--width"),
            "--height" => options.height = expect_number(args.next(), "--height"),
            "-o" | "--output" => match args.next() {
                Some(path) => options.output = Some(path),
                None => fail("-o expects a file path"),
            },
            "--reflect" => options.reflections = true,
            "-h" | "--help" => {
                print!("{USAGE}");
                exit(0);
            }
            name if options.scene.is_empty() => options.scene = name.to_string(),
            other => fail(&format!("unknown argument '{other}'")),
        }
    }

    if options.scene.is_empty() {
        fail("missing scene name");
    }
    options
}

fn expect_number(value: Option<String>, flag: &str) -> usize {
    match value.and_then(|v| v.parse().ok()) {
        Some(n) if n > 0 => n,
        _ => fail(&format!("{flag} expects a positive integer")),
    }
}

fn fail(message: &str) -> ! {
    eprintln!("rt: {message}\n\n{USAGE}");
    exit(1);
}

fn build_scene(name: &str, aspect: f64) -> (Scene, Camera) {
    match name {
        "1" | "sphere" => scenes::sphere(aspect),
        "2" | "plane-cube" => scenes::plane_and_cube(aspect),
        "3" | "all-objects" => scenes::all_objects(aspect),
        "4" | "other-view" => scenes::all_objects_other_view(aspect),
        other => fail(&format!("unknown scene '{other}'")),
    }
}

/// Render `scene` and write it as an ASCII PPM (P3) image.
fn render(
    scene: &Scene,
    camera: &Camera,
    options: &Options,
    out: &mut dyn Write,
) -> io::Result<()> {
    let (width, height) = (options.width, options.height);
    writeln!(out, "P3")?;
    writeln!(out, "{width} {height}")?;
    writeln!(out, "255")?;

    for row in 0..height {
        // PPM rows go top to bottom, viewport coordinates bottom to top.
        let v = 1.0 - (row as f64 + 0.5) / height as f64;
        for col in 0..width {
            let u = (col as f64 + 0.5) / width as f64;
            let color = scene.trace(&camera.ray(u, v), options.reflections);
            let c = color.clamp(0.0, 1.0) * 255.0;
            writeln!(out, "{} {} {}", c.x as u8, c.y as u8, c.z as u8)?;
        }
    }
    Ok(())
}

fn render_to(scene_name: &str, options: &Options, path: Option<&str>) -> io::Result<()> {
    let aspect = options.width as f64 / options.height as f64;
    let (scene, camera) = build_scene(scene_name, aspect);
    match path {
        Some(path) => {
            let file = File::create(path)?;
            let mut writer = BufWriter::new(file);
            render(&scene, &camera, options, &mut writer)?;
            eprintln!("rt: wrote {path}");
        }
        None => {
            let stdout = io::stdout();
            let mut writer = BufWriter::new(stdout.lock());
            render(&scene, &camera, options, &mut writer)?;
        }
    }
    Ok(())
}

/// Render the four required sample images into ./images.
fn render_batch(options: &Options) -> io::Result<()> {
    std::fs::create_dir_all("images")?;
    let jobs = [
        ("1", "images/sphere.ppm"),
        ("2", "images/plane_cube.ppm"),
        ("3", "images/all_objects.ppm"),
        ("4", "images/all_objects_other_view.ppm"),
    ];
    for (scene, path) in jobs {
        render_to(scene, options, Some(path))?;
    }
    Ok(())
}

fn main() {
    let options = parse_args();

    let result = if options.scene == "all" {
        render_batch(&options)
    } else {
        render_to(&options.scene, &options, options.output.as_deref())
    };

    if let Err(error) = result {
        eprintln!("rt: {error}");
        exit(1);
    }
}
