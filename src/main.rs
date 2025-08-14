use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
    process::Command,
};

use color::*;

struct Screen {
    w: usize,
    h: usize,
    x: usize,
    y: usize,
}

struct Layout {
    w: usize,
    h: usize,
    screens: Vec<Screen>,
}

fn calculate_hash<T: Hash>(t: &T) -> u64 {
    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish()
}

fn generate_color<T: Hash>(t: &T) -> OpaqueColor<Srgb> {
    let hash = calculate_hash(t);
    let r = (hash >> 0) % 256;
    let g = (hash >> 8) % 256;
    let b = (hash >> 16) % 256;
    OpaqueColor::from_rgb8(r as u8, g as u8, b as u8)
}

fn color_hex<CS: ColorSpace>(color: OpaqueColor<CS>) -> String {
    let color: OpaqueColor<Srgb> = color.convert();
    let [r, g, b] = color.components.map(|f| (f * 255.0).floor() as u8);
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

fn render_mapping(layout: &Layout) -> String {
    let mut output = String::new();

    output.push_str(&format!(
        r#"<svg version="1.1" width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">"#,
        layout.w, layout.h
    ));

    for (i, screen) in layout.screens.iter().enumerate() {
        let mut color = generate_color(
            &((i as u64)
                .wrapping_add(calculate_hash(&layout.w))
                .wrapping_add(calculate_hash(&layout.h))),
        );

        while color.relative_luminance() < 0.4 {
            color = color.map_lightness(|l| l + 0.05);
        }
        while color.relative_luminance() > 0.6 {
            color = color.map_lightness(|l| l - 0.05);
        }

        output.push_str("<g>");

        output.push_str(&format!(
            r#"<rect width="{}" height="{}" x="{}" y="{}" fill="{}"/>"#,
            screen.w,
            screen.h,
            screen.x,
            screen.y,
            color_hex(color)
        ));

        output.push_str(&format!(
            r##"<text x="{}" y="{}" fill="#000000" style="font-size:24px;font-weight:bold;font-family:'Open Sans',sans-serif;">({},{})</text>"##,
            screen.x + 6,
            screen.y + 24,
            screen.x,
            screen.y
        ));

        output.push_str(&format!(
            r##"<text x="{}" y="{}" text-anchor="middle" fill="#000000" style="font-size:24px;font-weight:bold;font-family:'Open Sans',sans-serif;">{}x{}</text>"##,
            screen.x + screen.w / 2,
            screen.y + screen.h / 2 + 10,
            screen.w,
            screen.h
        ));

        output.push_str("</g>");
    }

    output.push_str(r#"</svg>"#);

    output
}

fn render_mask(layout: &Layout) -> String {
    let mut output = String::new();

    output.push_str(&format!(
        r#"<svg version="1.1" width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">"#,
        layout.w, layout.h
    ));

    output.push_str(r#"<mask id="mask">"#);

    output.push_str(r##"<rect width="100%" height="100%" fill="#ffffff" />"##);

    for screen in layout.screens.iter() {
        output.push_str(&format!(
            r##"<rect width="{}" height="{}" x="{}" y="{}" fill="#000000" />"##,
            screen.w, screen.h, screen.x, screen.y
        ));
    }

    output.push_str(r#"</mask>"#);

    output.push_str(r##"<rect width="100%" height="100%" fill="#000000" mask="url(#mask)" />"##);

    output.push_str(r#"</svg>"#);

    output
}

fn main() {
    let layout = Layout {
        w: 3328,
        h: 1280,
        screens: vec![
            Screen {
                w: 640,
                h: 896,
                x: 0,
                y: 0,
            },
            Screen {
                w: 128,
                h: 1280,
                x: 5 * 128,
                y: 0,
            },
            Screen {
                w: 128,
                h: 1152,
                x: 6 * 128,
                y: 0,
            },
            Screen {
                w: 1536,
                h: 640,
                x: 7 * 128,
                y: 384,
            },
            Screen {
                w: 128,
                h: 384,
                x: 7 * 128,
                y: 0,
            },
            Screen {
                w: 128,
                h: 384,
                x: 8 * 128,
                y: 0,
            },
            Screen {
                w: 128,
                h: 384,
                x: 9 * 128,
                y: 0,
            },
            Screen {
                w: 128,
                h: 384,
                x: 10 * 128,
                y: 0,
            },
            Screen {
                w: 128,
                h: 1152,
                x: 19 * 128,
                y: 0,
            },
            Screen {
                w: 128,
                h: 1280,
                x: 20 * 128,
                y: 0,
            },
            Screen {
                w: 640,
                h: 896,
                x: 21 * 128,
                y: 0,
            },
        ],
    };

    let output = render_mapping(&layout);

    let mut out_file = fs::File::create("mapping.svg").expect("Failed to open output file");
    out_file
        .write_all(output.as_bytes())
        .expect("Failed to write output to file");

    Command::new("magick")
        .arg("-verbose")
        .args(["-background", "transparent"])
        .args(["mapping.svg", "mapping.png"])
        .spawn()
        .expect("Failed to spawn 'magick'")
        .wait()
        .expect("Failed to wait for 'magick'");

    fs::remove_file("mapping.svg").expect("Failed to remove file");

    let output = render_mask(&layout);

    let mut out_file = fs::File::create("mask.svg").expect("Failed to open output file");
    out_file
        .write_all(output.as_bytes())
        .expect("Failed to write output to file");

    Command::new("magick")
        .arg("-verbose")
        .args(["-background", "transparent"])
        .args(["mask.svg", "mask.png"])
        .spawn()
        .expect("Failed to spawn 'magick'")
        .wait()
        .expect("Failed to wait for 'magick'");

    fs::remove_file("mask.svg").expect("Failed to remove file");
}
