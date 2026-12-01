//! Geometric tray mark. This is drawn in code so the repo has no sample photo.

pub fn tray_rgba() -> Vec<u8> {
    const N: usize = 32;
    let mut pixels = vec![0u8; N * N * 4];
    let cx = 18.6f32;
    let cy = 16.4f32;
    let rx = 9.0f32;
    let ry = 5.5f32;
    for y in 0..N {
        for x in 0..N {
            let xf = x as f32 + 0.5;
            let yf = y as f32 + 0.5;
            let nx = (xf - cx) / rx;
            let ny = (yf - cy) / ry;
            let body = nx * nx + ny * ny <= 1.0;
            let mut tail = false;
            let tail_root = cx - rx * 0.1;
            if xf < tail_root {
                let t = (tail_root - xf) / (rx * 1.2);
                if (0.0..=1.0).contains(&t) && xf > cx - rx * 1.5 {
                    tail = (yf - cy).abs() <= ry * (0.18 + 0.95 * t);
                }
            }
            if !(body || tail) {
                continue;
            }
            let rgb = if body && nx > 0.48 && (ny + 0.02).abs() < 0.12 {
                [18, 36, 44]
            } else if body && nx > 0.34 && ny.abs() < 0.28 {
                [236, 246, 248]
            } else if body && ny > 0.28 {
                [78, 182, 184]
            } else {
                [26, 128, 146]
            };
            let index = (y * N + x) * 4;
            pixels[index] = rgb[0];
            pixels[index + 1] = rgb[1];
            pixels[index + 2] = rgb[2];
            pixels[index + 3] = 255;
        }
    }
    pixels
}
