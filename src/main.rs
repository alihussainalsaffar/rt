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
use vec3::Vec3;

const USAGE: &str = "\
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
";

/// Everything the command line can set.
///
/// The `Option` fields are the ones where "the user did not say" differs from
/// any particular value, so the scene's own setting can be kept instead.
struct Options {
    scene: String,
    width: usize,
    height: usize,
    output_path: Option<String>,
    reflections: bool,
    camera_position: Option<Vec3>,
    camera_look_at: Option<Vec3>,
    vertical_fov_degrees: Option<f64>,
}

fn parse_args() -> Options {
    // skip(1) drops argv[0], which is the program's own path.
    let mut args = env::args().skip(1);
    let mut options = Options {
        scene: String::new(),
        width: 800,
        height: 600,
        output_path: None,
        reflections: false,
        camera_position: None,
        camera_look_at: None,
        vertical_fov_degrees: None,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--width" => options.width = expect_positive_integer(args.next(), "--width"),
            "--height" => options.height = expect_positive_integer(args.next(), "--height"),
            "-o" | "--output" => match args.next() {
                Some(path) => options.output_path = Some(path),
                None => fail("-o expects a file path"),
            },
            "--reflect" => options.reflections = true,
            "--camera" => options.camera_position = Some(expect_vec3(args.next(), "--camera")),
            "--look-at" => options.camera_look_at = Some(expect_vec3(args.next(), "--look-at")),
            "--fov" => {
                options.vertical_fov_degrees = Some(expect_angle_degrees(args.next(), "--fov"))
            }
            "-h" | "--help" => {
                print!("{USAGE}");
                exit(0);
            }
            // The first word that is not a known flag is the scene name, so
            // the scene may be given before or after the flags.
            name if options.scene.is_empty() => options.scene = name.to_string(),
            other => fail(&format!("unknown argument '{other}'")),
        }
    }

    if options.scene.is_empty() {
        fail("missing scene name");
    }
    options
}

/// Parse a flag value that must be a whole number greater than zero.
fn expect_positive_integer(value: Option<String>, flag: &str) -> usize {
    match value.and_then(|text| text.parse().ok()) {
        Some(number) if number > 0 => number,
        _ => fail(&format!("{flag} expects a positive integer")),
    }
}

/// Parse a `x,y,z` triple, e.g. `--camera 5.5,3,-1`.
/// Spaces after the commas are tolerated.
fn expect_vec3(value: Option<String>, flag: &str) -> Vec3 {
    // One closure so the same message serves every failure path. Callable
    // where a value is expected because `fail` never returns.
    let bad = || fail(&format!("{flag} expects three numbers as x,y,z"));
    let Some(text) = value else { bad() };
    let parts: Vec<&str> = text.split(',').collect();
    if parts.len() != 3 {
        bad();
    }
    let mut components = [0.0; 3];
    for (component, part) in components.iter_mut().zip(parts) {
        match part.trim().parse() {
            Ok(parsed) => *component = parsed,
            Err(_) => bad(),
        }
    }
    Vec3::new(components[0], components[1], components[2])
}

/// Parse an angle in degrees, strictly between 0 and 180.
/// tan(90 degrees) is infinite and 180 or more has no geometric meaning.
fn expect_angle_degrees(value: Option<String>, flag: &str) -> f64 {
    match value.and_then(|text| text.parse().ok()) {
        Some(degrees) if degrees > 0.0 && degrees < 180.0 => degrees,
        _ => fail(&format!("{flag} expects a number between 0 and 180")),
    }
}

/// Print an error plus the usage text and exit with status 1.
///
/// The `!` return type means this never returns, which is what lets it be
/// called where a value is expected. Output goes to stderr so it cannot
/// corrupt an image being redirected to stdout.
fn fail(message: &str) -> ! {
    eprintln!("rt: {message}\n\n{USAGE}");
    exit(1);
}

fn build_scene(name: &str, aspect_ratio: f64) -> (Scene, Camera) {
    match name {
        "1" | "sphere" => scenes::sphere(aspect_ratio),
        "2" | "plane-cube" => scenes::plane_and_cube(aspect_ratio),
        "3" | "all-objects" => scenes::all_objects(aspect_ratio),
        "4" | "other-view" => scenes::all_objects_other_view(aspect_ratio),
        other => fail(&format!("unknown scene '{other}'")),
    }
}

/// Render `scene` and write it as an ASCII PPM (P3) image.
///
/// * `output` - taken as a trait object so one function serves both a file
///   and stdout
fn render(
    scene: &Scene,
    camera: &Camera,
    options: &Options,
    output: &mut dyn Write,
) -> io::Result<()> {
    let (width, height) = (options.width, options.height);
    writeln!(output, "P3")?;
    writeln!(output, "{width} {height}")?;
    writeln!(output, "255")?;

    for row in 0..height {
        // PPM rows go top to bottom, viewport coordinates bottom to top, so
        // this flips one into the other. The + 0.5 samples the centre of the
        // pixel rather than its corner. Dividing by the image size keeps the
        // loop resolution-independent, which is why --width and --height need
        // no other code anywhere.
        let up = 1.0 - (row as f64 + 0.5) / height as f64;
        for column in 0..width {
            let across = (column as f64 + 0.5) / width as f64;
            let color = scene.trace(&camera.ray(across, up), options.reflections);
            // Clamp before scaling, so a value above 1.0 cannot overflow the
            // byte range. `as u8` truncates: 172.68 becomes 172.
            let scaled = color.clamp(0.0, 1.0) * 255.0;
            writeln!(
                output,
                "{} {} {}",
                scaled.x as u8, scaled.y as u8, scaled.z as u8
            )?;
        }
    }
    Ok(())
}

fn render_to(scene_name: &str, options: &Options, path: Option<&str>) -> io::Result<()> {
    let aspect_ratio = options.width as f64 / options.height as f64;
    let (scene, camera) = build_scene(scene_name, aspect_ratio);
    // Let the CLI move the point of view without touching the scene source.
    // With no camera flags every option is None and this is a no-op.
    let camera = camera.moved(
        options.camera_position,
        options.camera_look_at,
        options.vertical_fov_degrees,
        aspect_ratio,
    );
    match path {
        Some(path) => {
            let file = File::create(path)?;
            // Without buffering every writeln! would be its own system call,
            // 480,000 of them for a default-sized image.
            let mut writer = BufWriter::new(file);
            render(&scene, &camera, options, &mut writer)?;
            // Confirmation on stderr, so it cannot land inside a redirected
            // image file.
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
    for (scene_name, path) in jobs {
        render_to(scene_name, options, Some(path))?;
    }
    Ok(())
}

fn main() {
    let options = parse_args();

    let result = if options.scene == "all" {
        render_batch(&options)
    } else {
        render_to(&options.scene, &options, options.output_path.as_deref())
    };

    if let Err(error) = result {
        eprintln!("rt: {error}");
        exit(1);
    }
}
