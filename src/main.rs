mod camera;
mod light;
mod objects;
mod ray;
mod scene;
mod scenes;
mod vec3;

use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;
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
  --light x,y,z     move the light to this position
  --light-intensity <n>  lamp brightness (1.0 is the normal lamp)
  --ambient <n>     base light on every surface, which sets shadow depth
  --move <name>:x,y,z    move one object; name is sphere, cube, cylinder or
                    plane. May be given more than once.
  --allow-overlap   render even if two objects share the same space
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
    light_position: Option<Vec3>,
    light_intensity: Option<f64>,
    ambient: Option<f64>,
    /// Every `--move name:x,y,z` given, in the order they appeared.
    object_moves: Vec<(String, Vec3)>,
    allow_overlap: bool,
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
        light_position: None,
        light_intensity: None,
        ambient: None,
        object_moves: Vec::new(),
        allow_overlap: false,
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
            "--light" => options.light_position = Some(expect_vec3(args.next(), "--light")),
            "--light-intensity" => {
                options.light_intensity = Some(expect_amount(args.next(), "--light-intensity"))
            }
            "--ambient" => options.ambient = Some(expect_amount(args.next(), "--ambient")),
            "--move" => options
                .object_moves
                .push(expect_named_vec3(args.next(), "--move")),
            "--allow-overlap" => options.allow_overlap = true,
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

/// Parse a `name:x,y,z` pair, e.g. `--move sphere:0,1,-5`.
/// Only the first colon separates them, so the numbers may be negative.
fn expect_named_vec3(value: Option<String>, flag: &str) -> (String, Vec3) {
    let bad = || fail(&format!("{flag} expects <name>:x,y,z, e.g. sphere:0,1,-5"));
    let Some(text) = value else { bad() };
    let Some((name, coordinates)) = text.split_once(':') else {
        bad()
    };
    if name.is_empty() {
        bad();
    }
    let position = expect_vec3(Some(coordinates.to_string()), flag);
    (name.to_string(), position)
}

/// Parse a flag value that must be a number of zero or more, used for the
/// light and ambient amounts. Both are meaningless as negatives.
fn expect_amount(value: Option<String>, flag: &str) -> f64 {
    match value.and_then(|text| text.parse().ok()) {
        Some(amount) if amount >= 0.0 => amount,
        _ => fail(&format!("{flag} expects a number of 0 or more")),
    }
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

/// Open `path` for writing, clearing the obstacles that make Windows answer
/// with a bare "Access is denied. (os error 5)".
///
/// Three of them, none of which is really a permission problem:
///
/// * the path names a directory (`-o images`), and a directory cannot be
///   opened as a file;
/// * the parent directory does not exist yet (`-o out/render.ppm`);
/// * the file exists and carries the Windows read-only attribute, which a
///   previous copy or a checkout can set.
///
/// The first two get an explanation instead of the OS text. The third is
/// cleared and the write retried, which is what running the shell as an
/// administrator would otherwise be needed for. Anything left is a genuine
/// permission problem and is reported with the path attached.
fn create_output_file(path: &str) -> io::Result<File> {
    let target = Path::new(path);

    if target.is_dir() {
        fail(&format!(
            "'{path}' is a directory, not a file. Give -o a file name, for example -o {path}/render.ppm"
        ));
    }

    // `parent` is None for a bare name like "out.ppm", and "" for a path that
    // is already relative to here; neither needs creating.
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "cannot create the directory '{}': {error}",
                        parent.display()
                    ),
                )
            })?;
        }
    }

    match File::create(target) {
        Ok(file) => Ok(file),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            // Take the read-only attribute off and try once more. If the file
            // is missing entirely, or the attribute was not the cause, the
            // second attempt fails the same way and the error below reports it.
            clear_read_only(target);
            File::create(target).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "cannot write '{path}': {error}. The file may be open in another program, or owned by another user."
                    ),
                )
            })
        }
        Err(error) => Err(io::Error::new(
            error.kind(),
            format!("cannot write '{path}': {error}"),
        )),
    }
}

/// Best effort removal of the Windows read-only attribute. A failure here is
/// not reported: the caller retries the write, and that retry produces the
/// error that actually matters.
#[cfg(windows)]
fn clear_read_only(path: &Path) {
    if let Ok(metadata) = fs::metadata(path) {
        let mut permissions = metadata.permissions();
        if permissions.readonly() {
            // Windows only clears one attribute bit here. The lint fires
            // because the same call would make the file world writable on
            // Unix, which is why the Unix version below does nothing at all.
            #[allow(clippy::permissions_set_readonly_false)]
            permissions.set_readonly(false);
            let _ = fs::set_permissions(path, permissions);
        }
    }
}

/// Everywhere else there is no read-only attribute to clear: a refused write
/// is a real permission problem, and widening the file mode behind the user's
/// back would be the wrong answer to it.
#[cfg(not(windows))]
fn clear_read_only(_path: &Path) {}

fn render_to(scene_name: &str, options: &Options, path: Option<&str>) -> io::Result<()> {
    let aspect_ratio = options.width as f64 / options.height as f64;
    let (mut scene, camera) = build_scene(scene_name, aspect_ratio);
    // Let the CLI relight and rearrange the scene without touching its source,
    // the same way the camera flags below move the point of view. Each of
    // these is None or empty unless the flag was given.
    if let Some(position) = options.light_position {
        scene.set_light_position(position);
    }
    if let Some(intensity) = options.light_intensity {
        scene.set_light_intensity(intensity);
    }
    if let Some(ambient) = options.ambient {
        scene.ambient = ambient;
    }
    for (name, position) in &options.object_moves {
        if !scene.move_object(name, *position) {
            fail(&format!(
                "--move: this scene has no object called '{name}'. The names are sphere, cube, cylinder and plane."
            ));
        }
    }
    // Solid objects cannot share the same space. Checking here catches both a
    // scene that was written that way and a --move that put one object inside
    // another, and it happens before any pixel is traced, so nothing is spent
    // rendering a picture that was never going to be right.
    if !options.allow_overlap {
        if let Some(collision) = scene.collision() {
            let (axis, depth) = collision.shallowest_axis();
            fail(&format!(
                "the {} and the {} are inside each other by {:.2} x {:.2} x {:.2}. Separate them by more than {depth:.2} along {axis}, make one smaller, or pass --allow-overlap to render them as they are.",
                collision.first,
                collision.second,
                collision.overlap.x,
                collision.overlap.y,
                collision.overlap.z,
            ));
        }
    }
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
            let file = create_output_file(path)?;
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
