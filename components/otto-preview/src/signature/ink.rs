//! Lifting a signature off a photo: the ink kept, the paper made clear.
//!
//! Grey first, then the paper evened out (shading and uneven light become
//! white), then stretched so the darkest ink is black. What is darker than a
//! threshold is ink; the threshold starts where Otsu's method splits the
//! picture in two. Specks too small to be writing are dropped, and the
//! picture is cut to the ink with a little room around it.
//!
//! Pure functions over pixels, so they are tested on pictures made up in
//! the tests.

// Rust guideline compliant 2026-02-21

/// A grey picture, a byte a pixel, rows packed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gray {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Ink on nothing: RGBA, unpremultiplied, rows packed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InkImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// How far either side of the threshold the ink's edge fades, in grey
/// levels, so it stays smooth rather than stepped.
const EDGE: f32 = 40.0;
/// The paper is estimated in this many blocks across the longer side.
const BLOCKS: u32 = 24;

/// Luma of an RGB pixel, in the weights video uses.
fn luma(r: u8, g: u8, b: u8) -> u8 {
    ((77 * u32::from(r) + 150 * u32::from(g) + 29 * u32::from(b)) >> 8) as u8
}

impl Gray {
    /// From 4-byte pixels with the colour first (RGBx or RGBA). Alpha, when
    /// `alpha` says there is one, is laid over white paper.
    pub fn from_rgb4(width: u32, height: u32, data: &[u8], alpha: bool) -> Option<Self> {
        let count = width as usize * height as usize;
        if count == 0 || data.len() < count * 4 {
            return None;
        }
        let pixels = data
            .chunks_exact(4)
            .take(count)
            .map(|pixel| {
                let value = u32::from(luma(pixel[0], pixel[1], pixel[2]));
                if alpha {
                    let a = u32::from(pixel[3]);
                    ((value * a + 255 * (255 - a)) / 255) as u8
                } else {
                    value as u8
                }
            })
            .collect();
        Some(Self {
            width,
            height,
            pixels,
        })
    }

    fn at(&self, x: u32, y: u32) -> u8 {
        self.pixels[(y * self.width + x) as usize]
    }

    /// Shrunk by a whole factor, averaging, until neither side is over
    /// `max_side`.
    pub fn shrunk(&self, max_side: u32) -> Self {
        let factor = self.width.max(self.height).div_ceil(max_side.max(1)).max(1);
        if factor == 1 {
            return self.clone();
        }
        let (width, height) = ((self.width / factor).max(1), (self.height / factor).max(1));
        let mut pixels = Vec::with_capacity((width * height) as usize);
        for y in 0..height {
            for x in 0..width {
                let mut sum = 0u32;
                let mut count = 0u32;
                for dy in 0..factor {
                    for dx in 0..factor {
                        let (sx, sy) = (x * factor + dx, y * factor + dy);
                        if sx < self.width && sy < self.height {
                            sum += u32::from(self.at(sx, sy));
                            count += 1;
                        }
                    }
                }
                pixels.push((sum / count.max(1)) as u8);
            }
        }
        Self {
            width,
            height,
            pixels,
        }
    }
}

/// The paper evened out and the ink stretched to black: what [`otsu`] and
/// [`extract`] work on.
pub fn prepare(gray: &Gray) -> Gray {
    level(&flatten(gray))
}

/// Divide out the paper's light: each pixel over the paper's brightness
/// around it, estimated as the brightest in blocks of the picture (the ink
/// is thin, so every block has some paper), smoothed, then spread back over
/// the pixels.
fn flatten(gray: &Gray) -> Gray {
    let (w, h) = (gray.width, gray.height);
    let block = (w.max(h) / BLOCKS).max(4);
    let (gw, gh) = (w.div_ceil(block), h.div_ceil(block));
    let mut grid = vec![0f32; (gw * gh) as usize];
    for y in 0..h {
        for x in 0..w {
            let cell = &mut grid[((y / block) * gw + x / block) as usize];
            *cell = cell.max(f32::from(gray.at(x, y)));
        }
    }
    // A block that is all ink (a thick stroke filling it) takes its
    // neighbours' paper, then the steps between blocks are softened.
    let around = |grid: &[f32], x: u32, y: u32, pick: fn(f32, f32) -> f32, start: f32| {
        let mut out = start;
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx >= 0 && ny >= 0 && (nx as u32) < gw && (ny as u32) < gh {
                    out = pick(out, grid[(ny as u32 * gw + nx as u32) as usize]);
                }
            }
        }
        out
    };
    let closed: Vec<f32> = (0..gh)
        .flat_map(|y| (0..gw).map(move |x| (x, y)))
        .map(|(x, y)| around(&grid, x, y, f32::max, 0.0))
        .collect();
    let smooth: Vec<f32> = (0..gh)
        .flat_map(|y| (0..gw).map(move |x| (x, y)))
        .map(|(x, y)| {
            let mut sum = 0.0;
            let mut count = 0.0;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx >= 0 && ny >= 0 && (nx as u32) < gw && (ny as u32) < gh {
                        sum += closed[(ny as u32 * gw + nx as u32) as usize];
                        count += 1.0;
                    }
                }
            }
            sum / count
        })
        .collect();
    let paper = |x: u32, y: u32| -> f32 {
        // Bilinear between block centres.
        let fx = ((x as f32 + 0.5) / block as f32 - 0.5).clamp(0.0, (gw - 1) as f32);
        let fy = ((y as f32 + 0.5) / block as f32 - 0.5).clamp(0.0, (gh - 1) as f32);
        let (x0, y0) = (fx.floor() as u32, fy.floor() as u32);
        let (x1, y1) = ((x0 + 1).min(gw - 1), (y0 + 1).min(gh - 1));
        let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
        let cell = |x: u32, y: u32| smooth[(y * gw + x) as usize];
        let top = cell(x0, y0) * (1.0 - tx) + cell(x1, y0) * tx;
        let bottom = cell(x0, y1) * (1.0 - tx) + cell(x1, y1) * tx;
        top * (1.0 - ty) + bottom * ty
    };
    let mut pixels = Vec::with_capacity(gray.pixels.len());
    for y in 0..h {
        for x in 0..w {
            let value = f32::from(gray.at(x, y)) * 255.0 / paper(x, y).max(1.0);
            pixels.push(value.round().clamp(0.0, 255.0) as u8);
        }
    }
    Gray {
        width: w,
        height: h,
        pixels,
    }
}

/// Stretch the levels so the darkest ink is black and the paper stays
/// white. The darkest tenth of a percent of the pixels is taken as the
/// ink's darkest, so a few black specks don't set it.
fn level(gray: &Gray) -> Gray {
    let mut histogram = [0usize; 256];
    for &value in &gray.pixels {
        histogram[value as usize] += 1;
    }
    let target = gray.pixels.len() / 1000;
    let mut seen = 0;
    let mut dark = 0u8;
    for (value, count) in histogram.iter().enumerate() {
        seen += count;
        if seen > target {
            dark = value as u8;
            break;
        }
    }
    // A page with no ink to speak of is left as it is.
    if dark > 200 {
        return gray.clone();
    }
    let span = f32::from(255 - dark);
    let pixels = gray
        .pixels
        .iter()
        .map(|&value| {
            let stretched = f32::from(value.saturating_sub(dark)) * 255.0 / span;
            stretched.round().clamp(0.0, 255.0) as u8
        })
        .collect();
    Gray {
        width: gray.width,
        height: gray.height,
        pixels,
    }
}

/// Otsu's threshold: the grey level that best splits the picture into a
/// dark and a light group. Ink is darker than it.
pub fn otsu(gray: &Gray) -> u8 {
    let mut histogram = [0f64; 256];
    for &value in &gray.pixels {
        histogram[value as usize] += 1.0;
    }
    let total = gray.pixels.len() as f64;
    let sum: f64 = histogram
        .iter()
        .enumerate()
        .map(|(value, count)| value as f64 * count)
        .sum();
    let (mut weight_dark, mut sum_dark) = (0.0, 0.0);
    // Ink and paper far apart leave a run of levels nothing has, every one
    // splitting them as well as the next: the split is the middle of that
    // run, not its dark end.
    let (mut low, mut high, mut best_between) = (128u8, 128u8, -1.0);
    for (value, count) in histogram.iter().enumerate() {
        weight_dark += count;
        if weight_dark == 0.0 {
            continue;
        }
        let weight_light = total - weight_dark;
        if weight_light == 0.0 {
            break;
        }
        sum_dark += value as f64 * count;
        let mean_dark = sum_dark / weight_dark;
        let mean_light = (sum - sum_dark) / weight_light;
        let between = weight_dark * weight_light * (mean_dark - mean_light).powi(2);
        if between > best_between * (1.0 + 1e-9) {
            best_between = between;
            (low, high) = (value as u8, value as u8);
        } else if between >= best_between * (1.0 - 1e-9) {
            high = value as u8;
        }
    }
    ((u16::from(low) + u16::from(high)) / 2) as u8
}

/// The ink of a [`prepare`]d picture as `ink`-coloured pixels on nothing:
/// darker than `threshold` is ink, fading over a few levels either side so
/// the edges stay smooth. Specks too small to be writing go, and the picture
/// is cut to the ink with a margin. `None` when no ink is left.
pub fn extract(gray: &Gray, threshold: u8, ink: [u8; 3]) -> Option<InkImage> {
    let (w, h) = (gray.width as usize, gray.height as usize);
    let solid: Vec<bool> = gray.pixels.iter().map(|&v| v < threshold).collect();
    let kept = despeckle(&solid, w, h);

    let (mut left, mut top, mut right, mut bottom) = (w, h, 0usize, 0usize);
    for y in 0..h {
        for x in 0..w {
            if kept[y * w + x] {
                left = left.min(x);
                right = right.max(x);
                top = top.min(y);
                bottom = bottom.max(y);
            }
        }
    }
    if left > right {
        return None;
    }
    let margin = ((right - left).max(bottom - top) / 40).max(4);
    let (left, top) = (left.saturating_sub(margin), top.saturating_sub(margin));
    let (right, bottom) = ((right + margin).min(w - 1), (bottom + margin).min(h - 1));
    let (out_w, out_h) = (right - left + 1, bottom - top + 1);

    // A pixel keeps its soft edge only beside ink that stayed, so a dropped
    // speck leaves no halo.
    let near_kept = |x: usize, y: usize| {
        (y.saturating_sub(1)..=(y + 1).min(h - 1))
            .any(|ny| (x.saturating_sub(1)..=(x + 1).min(w - 1)).any(|nx| kept[ny * w + nx]))
    };
    let mut rgba = Vec::with_capacity(out_w * out_h * 4);
    for y in top..=bottom {
        for x in left..=right {
            let value = f32::from(gray.pixels[y * w + x]);
            let alpha = if near_kept(x, y) {
                ((f32::from(threshold) - value) / EDGE + 0.5).clamp(0.0, 1.0)
            } else {
                0.0
            };
            rgba.extend_from_slice(&[ink[0], ink[1], ink[2], (alpha * 255.0).round() as u8]);
        }
    }
    Some(InkImage {
        width: out_w as u32,
        height: out_h as u32,
        rgba,
    })
}

/// The groups of touching pixels in `solid`, each as its pixels' indices.
fn groups(solid: &[bool], w: usize, h: usize) -> Vec<Vec<usize>> {
    let mut seen = vec![false; solid.len()];
    let mut stack = Vec::new();
    let mut groups = Vec::new();
    for start in 0..solid.len() {
        if !solid[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let mut group = Vec::new();
        while let Some(at) = stack.pop() {
            group.push(at);
            let (x, y) = (at % w, at / w);
            for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                    let next = ny * w + nx;
                    if solid[next] && !seen[next] {
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }
        }
        groups.push(group);
    }
    groups
}

/// `solid` with the specks taken out. A group of a few pixels is noise; a
/// small one (a dot, a short tick) stays when it is among the writing, the
/// dot of an i, and goes when it is off on its own, a fleck of dust.
fn despeckle(solid: &[bool], w: usize, h: usize) -> Vec<bool> {
    /// Fewer pixels than this is noise wherever it is.
    const NOISE: usize = 3;
    let groups = groups(solid, w, h);
    // Writing: a stroke rather than a dot, for the picture's size and for
    // the longest stroke in it.
    let longest = groups.iter().map(Vec::len).max().unwrap_or(0);
    let writing = (w * h / 20_000).max(longest / 50).max(8);
    let mut bounds: Option<(usize, usize, usize, usize)> = None;
    for group in groups.iter().filter(|group| group.len() >= writing) {
        for &at in group {
            let (x, y) = (at % w, at / w);
            bounds = Some(match bounds {
                None => (x, y, x, y),
                Some((l, t, r, b)) => (l.min(x), t.min(y), r.max(x), b.max(y)),
            });
        }
    }
    // Room around the writing a dot may be in: a little of the picture's size.
    let reach = (w.max(h) / 12).max(2);
    let among = |group: &[usize]| {
        let Some((l, t, r, b)) = bounds else {
            // No writing to be among: every group of more than noise stays.
            return true;
        };
        let (sx, sy) = group
            .iter()
            .fold((0, 0), |(sx, sy), &at| (sx + at % w, sy + at / w));
        let (cx, cy) = (sx / group.len(), sy / group.len());
        cx + reach >= l && cx <= r + reach && cy + reach >= t && cy <= b + reach
    };
    let mut kept = vec![false; solid.len()];
    for group in &groups {
        if group.len() >= writing || (group.len() >= NOISE && among(group)) {
            for &at in group {
                kept[at] = true;
            }
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A photo of a signature: paper lit unevenly from the left, a little
    /// noise, a wavy stroke with a dot over it, and dust.
    fn photo() -> Gray {
        let (width, height) = (400u32, 200u32);
        let mut seed = 7u32;
        let mut noise = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as i32 % 9 - 4
        };
        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                // From 170 on the left to 245 on the right, darker down.
                let paper =
                    170.0 + 75.0 * x as f32 / width as f32 - 10.0 * y as f32 / height as f32;
                let wave = 100.0 + 30.0 * ((x as f32 - 60.0) / 30.0).sin();
                let on_stroke = (60..340).contains(&x) && (y as f32 - wave).abs() < 3.0;
                // Two loose specks of dust, and a dot over the writing.
                let speck = (x, y) == (20, 20)
                    || ((376..380).contains(&x) && (176..180).contains(&y))
                    || ((150..154).contains(&x) && (50..54).contains(&y));
                let value = if on_stroke || speck { 40.0 } else { paper };
                pixels.push((value as i32 + noise()).clamp(0, 255) as u8);
            }
        }
        Gray {
            width,
            height,
            pixels,
        }
    }

    #[test]
    fn otsu_splits_ink_from_shaded_paper() {
        let prepared = prepare(&photo());
        let threshold = otsu(&prepared);
        assert!((60..=220).contains(&threshold), "{threshold}");
        // Shading is gone: the paper's dark and light ends both read white.
        assert!(prepared.at(5, 100) > 230 && prepared.at(395, 100) > 230);
    }

    #[test]
    fn the_ink_is_kept_the_paper_cleared_and_the_specks_dropped() {
        let prepared = prepare(&photo());
        let ink = extract(&prepared, otsu(&prepared), [20, 20, 25]).expect("ink");
        // Cut to the stroke (x 60..340, y 70..130) and the dot over it (y
        // 50), with a small margin; the dust is gone.
        assert!((280..=310).contains(&ink.width), "{}", ink.width);
        assert!((80..=110).contains(&ink.height), "{}", ink.height);
        let alpha = |x: u32, y: u32| ink.rgba[((y * ink.width + x) * 4 + 3) as usize];
        // The corners are paper; somewhere along the middle row is ink.
        assert_eq!(alpha(0, 0), 0);
        assert_eq!(alpha(ink.width - 1, ink.height - 1), 0);
        assert!((0..ink.height).any(|y| alpha(ink.width / 2, y) == 255));
        assert_eq!(&ink.rgba[..3], &[20, 20, 25]);
    }

    #[test]
    fn a_blank_page_has_no_ink() {
        let blank = Gray {
            width: 64,
            height: 32,
            pixels: vec![230; 64 * 32],
        };
        let prepared = prepare(&blank);
        assert_eq!(extract(&prepared, 128, [0, 0, 0]), None);
    }

    #[test]
    fn colour_and_alpha_become_grey_over_white_and_a_big_photo_shrinks() {
        let rgba = [255, 0, 0, 255, 0, 0, 0, 0];
        let gray = Gray::from_rgb4(2, 1, &rgba, true).unwrap();
        assert_eq!(gray.pixels, vec![76, 255]);
        let big = Gray {
            width: 1000,
            height: 500,
            pixels: vec![9; 500_000],
        };
        let small = big.shrunk(400);
        assert_eq!((small.width, small.height), (333, 166));
        assert!(small.pixels.iter().all(|&v| v == 9));
    }
}
