use std::fs;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Options {
    #[serde(default)]
    pub show_labels: bool,
    #[serde(default = "Options::default_output_dir")]
    pub output_dir: String,
    #[serde(default = "Options::default_mapping_file")]
    pub mapping_file: String,
    #[serde(default = "Options::default_mask_file")]
    pub mask_file: String,
}

impl Options {
    fn default_output_dir() -> String {
        ".".into()
    }

    fn default_mapping_file() -> String {
        "mapping.png".into()
    }

    fn default_mask_file() -> String {
        "mask.png".into()
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            show_labels: false,
            output_dir: Self::default_output_dir(),
            mapping_file: Self::default_mapping_file(),
            mask_file: Self::default_mask_file(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Screen {
    #[serde(alias = "title")]
    pub name: Option<String>,
    #[serde(alias = "width")]
    pub size_x: usize,
    #[serde(alias = "height")]
    pub size_y: usize,
    #[serde(alias = "x")]
    pub pos_x: usize,
    #[serde(alias = "y")]
    pub pos_y: usize,
    #[serde(alias = "cab_width")]
    pub cab_size_x: Option<usize>,
    #[serde(alias = "cab_height")]
    pub cab_size_y: Option<usize>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Canvas {
    #[serde(alias = "width")]
    pub size_x: usize,
    #[serde(alias = "height")]
    pub size_y: usize,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Project {
    pub title: String,
    #[serde(default)]
    pub options: Options,
    pub canvas: Canvas,
    pub screens: Vec<Screen>,
}

impl Project {
    pub fn from_file(path: &str) -> Result<Self, String> {
        let contents = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(err) => return Err(err.to_string()),
        };

        let project = match toml::from_str(&contents) {
            Ok(p) => p,
            Err(err) => return Err(err.to_string()),
        };

        Ok(project)
    }

    pub fn gen_svg_mapping(&self) -> String {
        use std::hash::{DefaultHasher, Hash, Hasher};

        use color::{ColorSpace, OpaqueColor, Srgb};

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

        let mut output = String::new();

        output.push_str(&format!(
            r#"<svg version="1.1" width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">"#,
            self.canvas.size_x, self.canvas.size_y
        ));

        for (i, screen) in self.screens.iter().enumerate() {
            let mut color = generate_color(
                &((i as u64)
                    .wrapping_add(calculate_hash(&self.canvas.size_x))
                    .wrapping_add(calculate_hash(&self.canvas.size_y))),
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
                screen.size_x,
                screen.size_y,
                screen.pos_x,
                screen.pos_y,
                color_hex(color)
            ));

            if let (Some(csx), Some(csy)) = (screen.cab_size_x, screen.cab_size_y) {
                for y in 0..(screen.size_y / csy) {
                    for x in 0..(screen.size_x / csx) {
                        if (x + y) % 2 != 0 {
                            output.push_str(&format!(
                                r##"<rect width="{}" height="{}" x="{}" y="{}" fill="{}"/>"##,
                                csx,
                                csy,
                                screen.pos_x + x * csx,
                                screen.pos_y + y * csy,
                                color_hex(color.map_lightness(|l| l - 0.05))
                            ));
                        }
                    }
                }
            }

            output.push_str(&format!(
                r##"<text x="{}" y="{}" fill="#000000" style="font-size:24px;font-weight:bold;font-family:'Open Sans',sans-serif;">({},{})</text>"##,
                screen.pos_x + 6,
                screen.pos_y + 24,
                screen.pos_x,
                screen.pos_y
            ));

            output.push_str(&format!(
                r##"<text x="{}" y="{}" text-anchor="middle" fill="#000000" style="font-size:24px;font-weight:bold;font-family:'Open Sans',sans-serif;white-space:pre-line;">{}{}x{}</text>"##,
                screen.pos_x + screen.size_x / 2,
                screen.pos_y + screen.size_y / 2 - 6,
                if self.options.show_labels {
                    screen.name.clone().unwrap_or(format!("Screen {}", i+1)) + "\n"
                } else {
                    "".into()
                },
                screen.size_x,
                screen.size_y,
            ));

            output.push_str("</g>");
        }

        output.push_str(r#"</svg>"#);

        output
    }

    pub fn gen_svg_mask(&self) -> String {
        let mut output = String::new();

        output.push_str(&format!(
            r#"<svg version="1.1" width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">"#,
            self.canvas.size_x, self.canvas.size_y
        ));

        output.push_str(r#"<mask id="mask">"#);

        output.push_str(r##"<rect width="100%" height="100%" fill="#ffffff" />"##);

        for screen in self.screens.iter() {
            output.push_str(&format!(
                r##"<rect width="{}" height="{}" x="{}" y="{}" fill="#000000" />"##,
                screen.size_x, screen.size_y, screen.pos_x, screen.pos_y
            ));
        }

        output.push_str(r#"</mask>"#);

        output
            .push_str(r##"<rect width="100%" height="100%" fill="#000000" mask="url(#mask)" />"##);

        output.push_str(r#"</svg>"#);

        output
    }
}
