use std::{fs, io::Write, process::Command};

mod project;
use project::*;

fn main() {
    let mut args = std::env::args();
    args.next().unwrap();

    let Some(project_path) = args.next() else {
        eprintln!("Missing argument: project file path");
        return;
    };

    let project = Project::from_file(&project_path).expect("Failed to open project file");

    let output = project.gen_svg_mapping();

    let out_dir = std::path::Path::new(".").join(&project.options.output_dir);
    fs::create_dir_all(&out_dir).expect("Failed to create output directory");

    let svg_path = out_dir.join(".tmp.svg");
    let png_path = out_dir.join(&project.options.mapping_file);
    let mut out_file = fs::File::create(&svg_path).expect("Failed to open output file");
    out_file
        .write_all(output.as_bytes())
        .expect("Failed to write output to file");

    Command::new("magick")
        .arg("-verbose")
        .args(["-background", "transparent"])
        .args([&svg_path, &png_path])
        .spawn()
        .expect("Failed to spawn magick")
        .wait()
        .expect("Failed to wait for magick");

    fs::remove_file(&svg_path).expect("Failed to remove file");

    let output = project.gen_svg_mask();

    let svg_path = out_dir.join(".tmp.svg");
    let png_path = out_dir.join(&project.options.mask_file);
    let mut out_file = fs::File::create(&svg_path).expect("Failed to open output file");
    out_file
        .write_all(output.as_bytes())
        .expect("Failed to write output to file");

    Command::new("magick")
        .arg("-verbose")
        .args(["-background", "transparent"])
        .args([&svg_path, &png_path])
        .spawn()
        .expect("Failed to spawn magick")
        .wait()
        .expect("Failed to wait for magick");

    fs::remove_file(&svg_path).expect("Failed to remove file");
}
