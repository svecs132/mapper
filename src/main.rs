use std::{fs, io::Write, process::Command};

mod screen;
use screen::*;

mod layout;
use layout::*;

fn main() {
    let layout = Layout::builder()
        .screen(640, 896, 0, 0)
        .screen(128, 1280, 5 * 128, 0)
        .screen(128, 1152, 6 * 128, 0)
        .screen(1536, 640, 7 * 128, 384)
        .screen(128, 384, 7 * 128, 0)
        .screen(128, 384, 8 * 128, 0)
        .screen(128, 384, 9 * 128, 0)
        .screen(128, 384, 10 * 128, 0)
        .screen(128, 1152, 19 * 128, 0)
        .screen(128, 1280, 20 * 128, 0)
        .screen(640, 896, 21 * 128, 0)
        .autosize()
        .build();

    let output = layout.render_mapping();

    fs::create_dir_all("./output").expect("Failed to create output directory");

    let mut out_file =
        fs::File::create("./output/mapping.svg").expect("Failed to open output file");
    out_file
        .write_all(output.as_bytes())
        .expect("Failed to write output to file");

    Command::new("magick")
        .arg("-verbose")
        .args(["-background", "transparent"])
        .args(["./output/mapping.svg", "./output/mapping.png"])
        .spawn()
        .expect("Failed to spawn magick")
        .wait()
        .expect("Failed to wait for magick");

    fs::remove_file("./output/mapping.svg").expect("Failed to remove file");

    let output = layout.render_mask();

    let mut out_file = fs::File::create("./output/mask.svg").expect("Failed to open output file");
    out_file
        .write_all(output.as_bytes())
        .expect("Failed to write output to file");

    Command::new("magick")
        .arg("-verbose")
        .args(["-background", "transparent"])
        .args(["./output/mask.svg", "./output/mask.png"])
        .spawn()
        .expect("Failed to spawn magick")
        .wait()
        .expect("Failed to wait for magick");

    fs::remove_file("./output/mask.svg").expect("Failed to remove file");
}
