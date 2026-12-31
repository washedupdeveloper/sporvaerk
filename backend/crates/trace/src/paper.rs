//! Paper detection: the sheet in a top-down photo is the largest bright, low-saturation
//! region, closed into a quadrilateral.
//!
//! Paper is *neutral* bright (its saturation is under ~0.2) while most surfaces under it —
//! wood, cloth, a desk mat — are coloured. The mask is brightness above a threshold **and**
//! saturation below one; the largest connected region is closed, its holes filled (a tool
//! lying on the sheet must not split it). Its four sharpest hull turns give a coarse quad,
//! each side is then fitted to the full-resolution mask boundary and adjacent sides are
//! intersected: the corners follow the sheet's edges under perspective, not its bounding
//! rectangle. The bounding rectangle stays as the fallback. The caller can drag those
//! corners; this module only proposes them.

use image::{GrayImage, RgbImage};

/// The sheet's four corners in image pixels, ordered top-left, top-right, bottom-right,
/// bottom-left.
pub type Quad = [[f64; 2]; 4];

/// The brightness floor a paper pixel must exceed (of 255).
const PAPER_MIN_LUMA: f64 = 150.0;
/// The saturation ceiling a paper pixel must stay under (0 = grey, 1 = fully saturated).
const PAPER_MAX_SAT: f64 = 0.20;
/// When each of the frame's four sides is more than this share paper-like, the bright region
/// is the background, not a sheet.
const MAX_PAPER_SIDE: f64 = 0.5;

/// A standard sheet in millimetres (short side, long side).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaperSize {
    A4,
    Letter,
    A3,
    Tabloid,
}

impl PaperSize {
    /// The sheet's size in millimetres: `(short, long)`.
    pub fn mm(self) -> (f64, f64) {
        match self {
            PaperSize::A4 => (210.0, 297.0),
            PaperSize::Letter => (215.9, 279.4),
            PaperSize::A3 => (297.0, 420.0),
            PaperSize::Tabloid => (279.4, 431.8),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PaperSize::A4 => "a4",
            PaperSize::Letter => "letter",
            PaperSize::A3 => "a3",
            PaperSize::Tabloid => "tabloid",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "a4" => Some(PaperSize::A4),
            "letter" => Some(PaperSize::Letter),
            "a3" => Some(PaperSize::A3),
            "tabloid" => Some(PaperSize::Tabloid),
            _ => None,
        }
    }
}

/// Find the sheet's corners: the largest bright, low-saturation region's minimum-area
/// rectangle, after closing its holes.
///
/// Returns None when no region qualifies, it covers under 5 % of the frame, or paper reaches
/// all four sides of the frame (a white background, not a sheet).
pub fn detect_corners(photo: &RgbImage) -> Option<Quad> {
    // downscale: a phone photo is 2000-4000 px on a side, and the sheet's corners do not
    // need that resolution
    let (w, h) = (photo.width(), photo.height());
    let scale = (w.max(h) as f64 / 800.0).max(1.0);
    let sw = (w as f64 / scale).max(8.0) as u32;
    let sh = (h as f64 / scale).max(8.0) as u32;
    let full = paper_mask(photo);
    if paper_fills_frame(&full) {
        return None;
    }
    let mask = downscale(&full, sw, sh);
    let closed = close_and_fill(&mask);
    let (pts, count) = largest_component(&closed)?;
    if pts.len() < 4 {
        return None;
    }
    let frame = (sw as f64) * (sh as f64);
    if (count as f64) < 0.05 * frame {
        return None;
    }
    // the bounding rectangle is the fallback; the edge fit is the answer when it holds
    let rect = min_area_rect(&pts)?;
    let mut fallback = [[0.0; 2]; 4];
    for (i, c) in rect.iter().enumerate() {
        fallback[i] = [c[0] * scale, c[1] * scale];
    }
    let coarse = coarse_quad(&pts).map(|q| {
        let mut out = [[0.0; 2]; 4];
        for (i, c) in q.iter().enumerate() {
            out[i] = [c[0] * scale, c[1] * scale];
        }
        out
    });
    let quad = coarse
        .and_then(|c| edge_quad(&full, &c))
        .unwrap_or(fallback);
    Some(order_corners(quad))
}

/// The four sharpest turns of the boundary's convex hull, in hull order and at least 5 % of
/// the perimeter apart (a rounded or noisy corner can put two hull vertices on one corner):
/// the coarse quad the edge fit starts from. Fewer than four distinct turns gives None.
fn coarse_quad(pts: &[[f64; 2]]) -> Option<Quad> {
    let hull = convex_hull(pts);
    let n = hull.len();
    if n < 4 {
        return None;
    }
    let mut per = 0.0;
    for i in 0..n {
        let a = hull[i];
        let b = hull[(i + 1) % n];
        per += ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    }
    let min_sep = 0.05 * per;
    let mut turns: Vec<(f64, usize)> = Vec::with_capacity(n);
    for i in 0..n {
        let a = hull[(i + n - 1) % n];
        let b = hull[i];
        let c = hull[(i + 1) % n];
        let (v1x, v1y) = (a[0] - b[0], a[1] - b[1]);
        let (v2x, v2y) = (c[0] - b[0], c[1] - b[1]);
        let l1 = (v1x * v1x + v1y * v1y).sqrt();
        let l2 = (v2x * v2x + v2y * v2y).sqrt();
        if l1 < 1e-9 || l2 < 1e-9 {
            continue;
        }
        // the cos of the interior angle: the four corners of a sheet have the smallest one
        turns.push(((v1x * v2x + v1y * v2y) / (l1 * l2), i));
    }
    turns.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut chosen: Vec<usize> = Vec::new();
    for (_, i) in &turns {
        let far = chosen.iter().all(|&j| {
            let (a, b) = (hull[*i], hull[j]);
            ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() > min_sep
        });
        if far {
            chosen.push(*i);
        }
        if chosen.len() == 4 {
            break;
        }
    }
    if chosen.len() < 4 {
        return None;
    }
    chosen.sort_unstable();
    Some([
        hull[chosen[0]],
        hull[chosen[1]],
        hull[chosen[2]],
        hull[chosen[3]],
    ])
}

/// Fit a total-least-squares line to each side of the coarse quad and intersect adjacent
/// lines: a perspective quad, not a bounding rectangle. Each side is measured by scanning
/// the full-resolution mask along its outward normal at 80 points and taking the OUTERMOST
/// mask pixel — a tool or an object on the sheet cannot pull the edge in.
/// None when a side finds too few edge points or a fitted corner wanders more than 8 % of
/// the frame diagonal from its coarse vertex.
fn edge_quad(mask: &GrayImage, coarse: &Quad) -> Option<Quad> {
    let (w, h) = (mask.width() as f64, mask.height() as f64);
    let cx = (coarse[0][0] + coarse[1][0] + coarse[2][0] + coarse[3][0]) / 4.0;
    let cy = (coarse[0][1] + coarse[1][1] + coarse[2][1] + coarse[3][1]) / 4.0;
    let mut lines: Vec<([f64; 2], [f64; 2])> = Vec::with_capacity(4);
    for i in 0..4 {
        let a = coarse[i];
        let b = coarse[(i + 1) % 4];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-6 {
            return None;
        }
        let (ux, uy) = (dx / len, dy / len);
        // the outward normal: away from the quad's centre
        let (mut nx, mut ny) = (-uy, ux);
        let mid = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
        if (mid.0 - cx) * nx + (mid.1 - cy) * ny < 0.0 {
            nx = -nx;
            ny = -ny;
        }
        let band = 0.03 * len;
        let steps = (2.0 * band / 0.5).ceil() as i64;
        let mut pts: Vec<[f64; 2]> = Vec::new();
        for k in 0..80 {
            let t = 0.08 + 0.84 * (k as f64) / 79.0;
            let (bx, by) = (a[0] + t * dx, a[1] + t * dy);
            let mut found: Option<f64> = None;
            for j in 0..=steps {
                let s = -band + 0.5 * (j as f64);
                let x = (bx + s * nx).round();
                let y = (by + s * ny).round();
                if x < 0.0 || y < 0.0 || x >= w || y >= h {
                    continue;
                }
                if mask.get_pixel(x as u32, y as u32).0[0] >= 128 {
                    found = Some(s);
                }
            }
            if let Some(s) = found {
                pts.push([bx + s * nx, by + s * ny]);
            }
        }
        if pts.len() < 20 {
            return None;
        }
        let mut line = fit_line(&pts)?;
        // a second pass drops the points off the first line (a shadow curl or stray pixel)
        let (m, d) = line;
        let kept: Vec<[f64; 2]> = pts
            .iter()
            .copied()
            .filter(|p| (-(p[0] - m[0]) * d[1] + (p[1] - m[1]) * d[0]).abs() <= 3.0)
            .collect();
        if kept.len() >= 20 {
            line = fit_line(&kept)?;
        }
        lines.push(line);
    }
    let diag = (w * w + h * h).sqrt();
    let mut out: Quad = [[0.0; 2]; 4];
    for i in 0..4 {
        let (p1, d1) = lines[(i + 3) % 4];
        let (p2, d2) = lines[i];
        let det = -d1[0] * d2[1] + d2[0] * d1[1];
        if det.abs() < 1e-9 {
            return None;
        }
        let t = ((p2[0] - p1[0]) * -d2[1] + d2[0] * (p2[1] - p1[1])) / det;
        let c = [p1[0] + t * d1[0], p1[1] + t * d1[1]];
        if ((c[0] - coarse[i][0]).powi(2) + (c[1] - coarse[i][1]).powi(2)).sqrt() > 0.08 * diag {
            return None;
        }
        out[i] = c;
    }
    Some(out)
}

/// Total-least-squares line through points: the mean and the principal axis.
fn fit_line(pts: &[[f64; 2]]) -> Option<([f64; 2], [f64; 2])> {
    if pts.len() < 2 {
        return None;
    }
    let n = pts.len() as f64;
    let mx = pts.iter().map(|p| p[0]).sum::<f64>() / n;
    let my = pts.iter().map(|p| p[1]).sum::<f64>() / n;
    let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
    for p in pts {
        let (dx, dy) = (p[0] - mx, p[1] - my);
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    let theta = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    Some(([mx, my], [theta.cos(), theta.sin()]))
}

/// A paper mask: pixels that are bright (luma above `PAPER_MIN_LUMA`) and close to grey
/// (saturation below `PAPER_MAX_SAT`).
fn paper_mask(photo: &RgbImage) -> GrayImage {
    let mut out = GrayImage::new(photo.width(), photo.height());
    for (x, y, p) in photo.enumerate_pixels() {
        let (r, g, b) = (p[0] as f64, p[1] as f64, p[2] as f64);
        let mx = r.max(g).max(b);
        let mn = r.min(g).min(b);
        let luma = (r + g + b) / 3.0;
        let sat = if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
        let paper = luma >= PAPER_MIN_LUMA && sat <= PAPER_MAX_SAT;
        out.put_pixel(x, y, image::Luma([if paper { 255 } else { 0 }]));
    }
    out
}

/// Nearest-neighbour downscale.
fn downscale(img: &GrayImage, w: u32, h: u32) -> GrayImage {
    let mut out = GrayImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let sx = (x as f64 * img.width() as f64 / w as f64) as u32;
            let sy = (y as f64 * img.height() as f64 / h as f64) as u32;
            out.put_pixel(
                x,
                y,
                *img.get_pixel(sx.min(img.width() - 1), sy.min(img.height() - 1)),
            );
        }
    }
    out
}

/// Whether paper covers most of each of the mask's four outermost sides.
fn paper_fills_frame(mask: &GrayImage) -> bool {
    let (w, h) = mask.dimensions();
    let white = |x, y| mask.get_pixel(x, y).0[0] >= 128;
    let mostly = |len: u32, at: &dyn Fn(u32) -> bool| {
        let count = (0..len).filter(|&i| at(i)).count();
        count as f64 > MAX_PAPER_SIDE * f64::from(len)
    };
    mostly(w, &|x| white(x, 0))
        && mostly(w, &|x| white(x, h - 1))
        && mostly(h, &|y| white(0, y))
        && mostly(h, &|y| white(w - 1, y))
}

/// Close small gaps (dilate, erode) and fill enclosed holes so a shadow or a tool lying on
/// the sheet does not split or dent it.
fn close_and_fill(mask: &GrayImage) -> GrayImage {
    let (w, h) = (mask.width() as i64, mask.height() as i64);
    let get = |x: i64, y: i64| -> bool {
        x >= 0 && y >= 0 && x < w && y < h && mask.get_pixel(x as u32, y as u32).0[0] >= 128
    };
    // dilate then erode with a 3×3 kernel
    let mut dil = vec![false; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut on = false;
            'd: for dy in -1..=1 {
                for dx in -1..=1 {
                    if get(x + dx, y + dy) {
                        on = true;
                        break 'd;
                    }
                }
            }
            dil[(y * w + x) as usize] = on;
        }
    }
    let dilated = |x: i64, y: i64| -> bool {
        x >= 0 && y >= 0 && x < w && y < h && dil[(y * w + x) as usize]
    };
    let mut closed = vec![false; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut on = true;
            'e: for dy in -1..=1 {
                for dx in -1..=1 {
                    if !dilated(x + dx, y + dy) {
                        on = false;
                        break 'e;
                    }
                }
            }
            closed[(y * w + x) as usize] = on;
        }
    }
    // fill holes: flood the background from the frame's border; whatever background the flood
    // cannot reach is enclosed, so it becomes paper
    let mut reachable = vec![false; (w * h) as usize];
    let mut stack: Vec<(i64, i64)> = Vec::new();
    for x in 0..w {
        stack.push((x, 0));
        stack.push((x, h - 1));
    }
    for y in 0..h {
        stack.push((0, y));
        stack.push((w - 1, y));
    }
    while let Some((x, y)) = stack.pop() {
        if x < 0 || y < 0 || x >= w || y >= h {
            continue;
        }
        let idx = (y * w + x) as usize;
        if reachable[idx] || closed[idx] {
            continue;
        }
        reachable[idx] = true;
        stack.push((x - 1, y));
        stack.push((x + 1, y));
        stack.push((x, y - 1));
        stack.push((x, y + 1));
    }
    let mut out = GrayImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as usize;
            let paper = closed[idx] || !reachable[idx];
            out.put_pixel(
                x as u32,
                y as u32,
                image::Luma([if paper { 255 } else { 0 }]),
            );
        }
    }
    out
}

/// The boundary points of the largest connected white component, by flood fill. Returns the
/// boundary pixels and the component's pixel count.
fn largest_component(mask: &GrayImage) -> Option<(Vec<[f64; 2]>, usize)> {
    let (w, h) = (mask.width() as usize, mask.height() as usize);
    let mut seen = vec![false; w * h];
    let mut best: Vec<[f64; 2]> = Vec::new();
    let mut best_count = 0usize;
    let step = 4.max(w / 64).max(h / 64);
    let mut stack = Vec::new();
    for y in (0..h).step_by(step) {
        for x in (0..w).step_by(step) {
            if seen[y * w + x] || mask.get_pixel(x as u32, y as u32).0[0] < 128 {
                continue;
            }
            stack.clear();
            stack.push((x, y));
            seen[y * w + x] = true;
            let mut pts: Vec<[f64; 2]> = Vec::new();
            let mut count = 0usize;
            while let Some((cx, cy)) = stack.pop() {
                count += 1;
                let on_edge = cx == 0
                    || cy == 0
                    || cx == w - 1
                    || cy == h - 1
                    || mask.get_pixel((cx - 1) as u32, cy as u32).0[0] < 128
                    || mask.get_pixel((cx + 1) as u32, cy as u32).0[0] < 128
                    || mask.get_pixel(cx as u32, (cy - 1) as u32).0[0] < 128
                    || mask.get_pixel(cx as u32, (cy + 1) as u32).0[0] < 128;
                if on_edge {
                    pts.push([cx as f64, cy as f64]);
                }
                for (nx, ny) in [
                    (cx.wrapping_sub(1), cy),
                    (cx + 1, cy),
                    (cx, cy.wrapping_sub(1)),
                    (cx, cy + 1),
                ] {
                    if nx >= w || ny >= h || seen[ny * w + nx] {
                        continue;
                    }
                    if mask.get_pixel(nx as u32, ny as u32).0[0] >= 128 {
                        seen[ny * w + nx] = true;
                        stack.push((nx, ny));
                    }
                }
            }
            if count > best_count {
                best_count = count;
                best = pts;
            }
        }
    }
    if best.is_empty() {
        None
    } else {
        Some((best, best_count))
    }
}

/// The minimum-area enclosing rectangle of a point set, as its four corners. Rotating calipers
/// over the convex hull's edge directions.
fn min_area_rect(pts: &[[f64; 2]]) -> Option<Quad> {
    let hull = convex_hull(pts);
    if hull.len() < 3 {
        return None;
    }
    let mut best_area = f64::INFINITY;
    let mut best: Quad = [[0.0; 2]; 4];
    for i in 0..hull.len() {
        let a = hull[i];
        let b = hull[(i + 1) % hull.len()];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-9 {
            continue;
        }
        let (ux, uy) = (dx / len, dy / len);
        let mut min_u = f64::INFINITY;
        let mut max_u = f64::NEG_INFINITY;
        let mut min_v = f64::INFINITY;
        let mut max_v = f64::NEG_INFINITY;
        for p in &hull {
            let u = p[0] * ux + p[1] * uy;
            let v = -p[0] * uy + p[1] * ux;
            min_u = min_u.min(u);
            max_u = max_u.max(u);
            min_v = min_v.min(v);
            max_v = max_v.max(v);
        }
        let area = (max_u - min_u) * (max_v - min_v);
        if area < best_area {
            best_area = area;
            let corners = [
                [min_u * ux - min_v * uy, min_u * uy + min_v * ux],
                [max_u * ux - min_v * uy, max_u * uy + min_v * ux],
                [max_u * ux - max_v * uy, max_u * uy + max_v * ux],
                [min_u * ux - max_v * uy, min_u * uy + max_v * ux],
            ];
            best = corners;
        }
    }
    if best_area.is_finite() {
        Some(best)
    } else {
        None
    }
}

/// The convex hull by Andrew's monotone chain.
fn convex_hull(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = points.to_vec();
    pts.sort_by(|a, b| {
        a[0].partial_cmp(&b[0])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a[1].partial_cmp(&b[1]).unwrap_or(std::cmp::Ordering::Equal))
    });
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
    if pts.len() <= 2 {
        return pts;
    }
    let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut lower: Vec<[f64; 2]> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<[f64; 2]> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Order four corners top-left, top-right, bottom-right, bottom-left.
pub fn order_corners(c: Quad) -> Quad {
    // top-left has the smallest x+y, bottom-right the largest; top-right the largest x-y
    // and bottom-left the smallest x-y.
    let (mut tl, mut br, mut tr, mut bl) = (0usize, 0usize, 0usize, 0usize);
    for i in 0..4 {
        if c[i][0] + c[i][1] < c[tl][0] + c[tl][1] {
            tl = i;
        }
        if c[i][0] + c[i][1] > c[br][0] + c[br][1] {
            br = i;
        }
        if c[i][0] - c[i][1] > c[tr][0] - c[tr][1] {
            tr = i;
        }
        if c[i][0] - c[i][1] < c[bl][0] - c[bl][1] {
            bl = i;
        }
    }
    let idx = [tl, tr, br, bl];
    if idx[1] == idx[0] || idx[2] == idx[1] || idx[3] == idx[2] || idx[0] == idx[3] {
        // degenerate (two corners coincide): sort cyclically around the centroid
        let cx = c.iter().map(|p| p[0]).sum::<f64>() / 4.0;
        let cy = c.iter().map(|p| p[1]).sum::<f64>() / 4.0;
        let mut v: Vec<[f64; 2]> = c.to_vec();
        v.sort_by(|a, b| {
            (a[0] - cx)
                .atan2(cy - a[1])
                .total_cmp(&(b[0] - cx).atan2(cy - b[1]))
        });
        let start = v
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1[0] + a.1[1]).total_cmp(&(b.1[0] + b.1[1])))
            .map(|(i, _)| i)
            .unwrap_or(0);
        let mut out: Quad = [[0.0; 2]; 4];
        for i in 0..4 {
            out[i] = v[(start + i) % 4];
        }
        return out;
    }
    [c[idx[0]], c[idx[1]], c[idx[2]], c[idx[3]]]
}

/// The paper size whose proportions best match a detected quad: the average edge aspect
/// against each sheet's long/short ratio.
pub fn suggest_sheet(corners: &Quad) -> PaperSize {
    let dist = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let w = 0.5 * (dist(corners[0], corners[1]) + dist(corners[3], corners[2]));
    let h = 0.5 * (dist(corners[0], corners[3]) + dist(corners[1], corners[2]));
    let (long, short) = if w >= h { (w, h) } else { (h, w) };
    let est = if short > 1e-9 { long / short } else { 1.0 };
    let mut best = PaperSize::A4;
    let mut best_err = f64::INFINITY;
    // A4 and A3 share the ISO aspect ratio (sqrt 2), so the aspect alone cannot tell them
    // apart: the smaller sheet wins unless the other is clearly closer (a 1 % margin).
    for p in [
        PaperSize::A4,
        PaperSize::Letter,
        PaperSize::A3,
        PaperSize::Tabloid,
    ] {
        let (s, l) = p.mm();
        let err = (est - l / s).abs();
        if err < best_err - 0.01 {
            best_err = err;
            best = p;
        }
    }
    best
}

#[cfg(test)]
mod suggest_tests {
    use super::*;

    #[test]
    fn an_a4_proportion_suggests_a4() {
        // 1704 x 2445 px: 2445 / 1704 = 1.435, A4's 297 / 210 = 1.414
        let c: Quad = [[0.0, 0.0], [1704.0, 0.0], [1704.0, 2445.0], [0.0, 2445.0]];
        assert_eq!(suggest_sheet(&c), PaperSize::A4);
        // Letter's 279.4 / 215.9 = 1.294: a 1294 x 1000 quad is Letter, not A4
        let l: Quad = [[0.0, 0.0], [1000.0, 0.0], [1000.0, 1294.0], [0.0, 1294.0]];
        assert_eq!(suggest_sheet(&l), PaperSize::Letter);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_white_background_is_not_a_sheet() {
        let img = RgbImage::from_pixel(600, 800, image::Rgb([250, 250, 250]));
        assert_eq!(detect_corners(&img), None);
    }

    /// A white A4 sheet on a dark blue-grey surface: the sheet is found, oriented TL/TR/BR/BL.
    #[test]
    fn an_a4_sheet_is_found_as_a_quad() {
        let mut img = RgbImage::new(600, 800);
        for (x, y, p) in img.enumerate_pixels_mut() {
            let inside = (60..540).contains(&x) && (40..760).contains(&y);
            *p = if inside {
                image::Rgb([250, 250, 250])
            } else {
                image::Rgb([30, 40, 55])
            };
        }
        let quad = detect_corners(&img).expect("sheet found");
        let xs: Vec<f64> = quad.iter().map(|c| c[0]).collect();
        let ys: Vec<f64> = quad.iter().map(|c| c[1]).collect();
        assert!((xs.iter().cloned().fold(f64::INFINITY, f64::min) - 60.0).abs() < 8.0);
        assert!((xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - 540.0).abs() < 8.0);
        assert!((ys.iter().cloned().fold(f64::INFINITY, f64::min) - 40.0).abs() < 8.0);
        assert!((ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - 760.0).abs() < 8.0);
        assert!(quad[0][1] < quad[3][1], "TL is above BL");
        assert!(quad[1][0] > quad[0][0], "TR is right of TL");
    }

    /// A dark tool lying on the sheet does not split it: the mask closes over the tool.
    #[test]
    fn a_dark_tool_on_the_sheet_does_not_split_it() {
        let mut img = RgbImage::new(600, 800);
        for (x, y, p) in img.enumerate_pixels_mut() {
            let sheet = (60..540).contains(&x) && (40..760).contains(&y);
            let tool = (150..200).contains(&x) && (100..700).contains(&y);
            *p = if sheet && !tool {
                image::Rgb([250, 250, 250])
            } else if tool {
                image::Rgb([35, 35, 38])
            } else {
                image::Rgb([70, 45, 20])
            };
        }
        let quad = detect_corners(&img).expect("sheet still found around the tool");
        let xs: Vec<f64> = quad.iter().map(|c| c[0]).collect();
        assert!((xs.iter().cloned().fold(f64::INFINITY, f64::min) - 60.0).abs() < 10.0);
        assert!((xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - 540.0).abs() < 10.0);
    }

    /// A warm brown wood surface is not paper: saturation excludes it.
    #[test]
    fn a_wooden_surface_is_not_paper() {
        let mut img = RgbImage::new(400, 400);
        for (x, y, p) in img.enumerate_pixels_mut() {
            let sheet = (120..280).contains(&x) && (80..320).contains(&y);
            *p = if sheet {
                image::Rgb([205, 198, 190])
            } else {
                image::Rgb([180, 120, 80])
            };
        }
        let quad = detect_corners(&img).expect("sheet found among wood");
        let xs: Vec<f64> = quad.iter().map(|c| c[0]).collect();
        assert!((xs.iter().cloned().fold(f64::INFINITY, f64::min) - 120.0).abs() < 10.0);
        assert!((xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - 280.0).abs() < 10.0);
    }

    #[test]
    fn a_dark_frame_has_no_sheet() {
        let img = RgbImage::from_pixel(100, 100, image::Rgb([20, 20, 20]));
        assert!(detect_corners(&img).is_none());
    }

    #[test]
    fn paper_sizes_round_trip_by_name() {
        for p in [
            PaperSize::A4,
            PaperSize::Letter,
            PaperSize::A3,
            PaperSize::Tabloid,
        ] {
            assert_eq!(PaperSize::from_name(p.name()), Some(p));
        }
        assert_eq!(PaperSize::A4.mm(), (210.0, 297.0));
        assert_eq!(PaperSize::from_name("nope"), None);
    }

    /// A sheet photographed as a trapezoid: the edge fit follows the sloping sides to the
    /// true corners, where the bounding rectangle cuts straight across them.
    #[test]
    fn a_perspective_sheet_gets_its_true_corners_not_the_bounding_rectangle() {
        let (w, h) = (600u32, 800u32);
        let mut img = RgbImage::new(w, h);
        let (tl, tr, br, bl) = ([120.0, 80.0], [480.0, 80.0], [560.0, 720.0], [40.0, 720.0]);
        for (x, y, p) in img.enumerate_pixels_mut() {
            let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
            let t = (fy - tl[1]) / (bl[1] - tl[1]);
            let xl = tl[0] + t * (bl[0] - tl[0]);
            let xr = tr[0] + t * (br[0] - tr[0]);
            let inside = fy >= tl[1] && fy <= bl[1] && fx >= xl && fx <= xr;
            *p = if inside {
                image::Rgb([250, 250, 250])
            } else {
                image::Rgb([60, 45, 30])
            };
        }
        let quad = detect_corners(&img).expect("sheet found");
        for t in [tl, tr, br, bl] {
            let d = quad
                .iter()
                .map(|c| ((c[0] - t[0]).powi(2) + (c[1] - t[1]).powi(2)).sqrt())
                .fold(f64::INFINITY, f64::min);
            assert!(d < 4.0, "corner {t:?} is {d:.1} px from the quad {quad:?}");
        }
    }

    #[test]
    fn corners_are_ordered_clockwise_from_top_left() {
        let c = [[100.0, 100.0], [10.0, 90.0], [20.0, 10.0], [110.0, 20.0]];
        let ordered = order_corners(c);
        assert!((ordered[0][0] - 20.0).abs() < 1e-6 && (ordered[0][1] - 10.0).abs() < 1e-6);
        assert!((ordered[1][0] - 110.0).abs() < 1e-6 && (ordered[1][1] - 20.0).abs() < 1e-6);
        assert!((ordered[2][0] - 100.0).abs() < 1e-6 && (ordered[2][1] - 100.0).abs() < 1e-6);
        assert!((ordered[3][0] - 10.0).abs() < 1e-6 && (ordered[3][1] - 90.0).abs() < 1e-6);
    }
}
