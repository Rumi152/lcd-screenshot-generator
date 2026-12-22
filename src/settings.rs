use image::Rgb;

#[derive(Clone, Copy)]
pub struct Settings {
    pub border_color: Rgb<u8>,
    pub background_color: Rgb<u8>,
    pub active_color: Rgb<u8>,
    pub inactive_color: Rgb<u8>,
    pub cols: Option<u32>,
    pub rows: Option<u32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            border_color: Rgb([0, 0, 0]),
            background_color: Rgb([0x1f, 0x28, 0xdc]),
            active_color: Rgb([0xff, 0xff, 0xff]),
            inactive_color: Rgb([0x0f, 0x1d, 0x7b]),
            cols: Some(16),
            rows: None,
        }
    }
}
