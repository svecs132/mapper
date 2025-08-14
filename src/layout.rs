use super::Screen;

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

#[derive(Default, Clone)]
pub(crate) struct NoSize;

#[derive(Default, Clone)]
pub(crate) struct Size {
    w: usize,
    h: usize,
}

#[derive(Default, Clone)]
pub(crate) struct LayoutBuilder<S> {
    size: S,
    screens: Vec<Screen>,
}

impl<S> LayoutBuilder<S> {
    pub fn screen(mut self, w: usize, h: usize, x: usize, y: usize) -> Self {
        self.screens.push(Screen::new(w, h, x, y));
        self
    }
}

impl LayoutBuilder<NoSize> {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(dead_code)]
    pub fn size(self, w: usize, h: usize) -> LayoutBuilder<Size> {
        LayoutBuilder {
            size: Size { w, h },
            screens: self.screens,
        }
    }

    #[allow(dead_code)]
    pub fn autosize(self) -> LayoutBuilder<Size> {
        let (mut max_x, mut max_y) = (0, 0);

        for screen in self.screens.iter() {
            max_x = max_x.max(screen.x + screen.w);
            max_y = max_y.max(screen.y + screen.h);
        }

        LayoutBuilder {
            size: Size { w: max_x, h: max_y },
            screens: self.screens,
        }
    }
}

impl LayoutBuilder<Size> {
    pub fn build(self) -> Layout {
        Layout {
            w: self.size.w,
            h: self.size.h,
            screens: self.screens,
        }
    }
}

pub struct Layout {
    w: usize,
    h: usize,
    screens: Vec<Screen>,
}

impl Layout {
    pub fn builder() -> LayoutBuilder<NoSize> {
        LayoutBuilder::new()
    }

    pub fn render_mapping(&self) -> String {
        let mut output = String::new();

        output.push_str(&format!(
            r#"<svg version="1.1" width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">"#,
            self.w, self.h
        ));

        for (i, screen) in self.screens.iter().enumerate() {
            let mut color = generate_color(
                &((i as u64)
                    .wrapping_add(calculate_hash(&self.w))
                    .wrapping_add(calculate_hash(&self.h))),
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

    pub fn render_mask(&self) -> String {
        let mut output = String::new();

        output.push_str(&format!(
            r#"<svg version="1.1" width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">"#,
            self.w, self.h
        ));

        output.push_str(r#"<mask id="mask">"#);

        output.push_str(r##"<rect width="100%" height="100%" fill="#ffffff" />"##);

        for screen in self.screens.iter() {
            output.push_str(&format!(
                r##"<rect width="{}" height="{}" x="{}" y="{}" fill="#000000" />"##,
                screen.w, screen.h, screen.x, screen.y
            ));
        }

        output.push_str(r#"</mask>"#);

        output
            .push_str(r##"<rect width="100%" height="100%" fill="#000000" mask="url(#mask)" />"##);

        output.push_str(r#"</svg>"#);

        output
    }
}
