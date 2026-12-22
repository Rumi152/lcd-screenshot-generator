use image::{GenericImage, RgbImage, imageops};

use crate::{
    charset::{CellPixels, Glyph},
    settings::Settings,
};

pub type CellTable = Vec<Vec<Glyph>>;

const PIXEL_SIZE: (u32, u32) = (6, 6);
const CHARACTER_SPACING: (u32, u32) = (6, 5);
const PIXEL_SPACING: (u32, u32) = (1, 1);
const CELL_SIZE: (u32, u32) = (
    5 * PIXEL_SIZE.0 + 4 * PIXEL_SPACING.0,
    8 * PIXEL_SIZE.1 + 7 * PIXEL_SPACING.1,
);
const MARGIN: (u32, u32) = (10, 10);
const PADDING: (u32, u32) = (15, 15);

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

fn fill_rect<I>(img: &mut I, r: Rect, color: I::Pixel)
where
    I: GenericImage,
{
    let x_end = (r.x + r.w).min(img.width());
    let y_end = (r.y + r.h).min(img.height());

    for y in r.y..y_end {
        for x in r.x..x_end {
            img.put_pixel(x, y, color);
        }
    }
}

fn generate_cell(cell_pixels: &CellPixels, settings: Settings) -> RgbImage {
    let mut img = RgbImage::from_pixel(CELL_SIZE.0, CELL_SIZE.1, settings.background_color);

    cell_pixels
        .iter()
        .enumerate()
        .flat_map(|(x, col)| col.iter().enumerate().map(move |(y, &val)| (x, y, val)))
        .map(|(x, y, val)| {
            let rect = Rect {
                x: x as u32 * (PIXEL_SIZE.0 + PIXEL_SPACING.0),
                y: y as u32 * (PIXEL_SIZE.1 + PIXEL_SPACING.1),
                w: PIXEL_SIZE.0,
                h: PIXEL_SIZE.1,
            };
            (rect, val)
        })
        .for_each(|(rect, val)| {
            fill_rect(
                &mut img,
                rect,
                if val {
                    settings.active_color
                } else {
                    settings.inactive_color
                },
            );
        });

    img
}

fn generate_background(dimensions: (u32, u32), settings: Settings) -> RgbImage {
    const RADIUS: f32 = 8.0;
    RgbImage::from_fn(dimensions.0, dimensions.1, |x: u32, y: u32| {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let (w, h) = (dimensions.0 as f32, dimensions.1 as f32);
        let (mx, my) = (MARGIN.0 as f32, MARGIN.1 as f32);

        let dx = (mx + RADIUS - px).max(px - (w - mx - RADIUS)).max(0.0);
        let dy = (my + RADIUS - py).max(py - (h - my - RADIUS)).max(0.0);

        let inside = dx * dx + dy * dy <= RADIUS * RADIUS;
        if inside {
            settings.background_color
        } else {
            settings.border_color
        }
    })
}

pub fn generate_image(mut cell_table: CellTable, settings: Settings) -> RgbImage {
    let (cols, rows) = (
        settings
            .cols
            .unwrap_or_else(|| cell_table.iter().map(|row| row.len()).max().unwrap_or(0) as u32),
        settings.rows.unwrap_or_else(|| cell_table.len() as u32),
    );

    let image_dimensions: (u32, u32) = (
        2 * MARGIN.0
            + 2 * PADDING.0
            + cols.saturating_sub(1) * CHARACTER_SPACING.0
            + cols * CELL_SIZE.0,
        2 * MARGIN.1
            + 2 * PADDING.1
            + rows.saturating_sub(1) * CHARACTER_SPACING.1
            + rows * CELL_SIZE.1,
    );

    cell_table.resize(rows as usize, vec![]);
    cell_table
        .iter_mut()
        .for_each(|row| row.resize(cols as usize, Glyph::blank()));

    let mut img = generate_background(image_dimensions, settings);

    for (y, row) in cell_table.iter().enumerate() {
        for (x, glyph) in row.iter().enumerate() {
            const OFFSET: (i64, i64) =
                ((MARGIN.0 + PADDING.0) as i64, (MARGIN.1 + PADDING.1) as i64);
            const INTERVAL: (i64, i64) = (
                (CELL_SIZE.0 + CHARACTER_SPACING.0) as i64,
                (CELL_SIZE.1 + CHARACTER_SPACING.1) as i64,
            );

            let cell = generate_cell(&glyph.0, settings);
            imageops::replace(
                &mut img,
                &cell,
                OFFSET.0 + x as i64 * INTERVAL.0,
                OFFSET.1 + y as i64 * INTERVAL.1,
            );
        }
    }

    img
}
