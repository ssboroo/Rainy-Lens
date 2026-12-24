use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let data = icons();
    let assets = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(assets.join("welcome.bmp"), banner()).unwrap();
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("rainy.ico");
    fs::write(&path, data).unwrap();
    let mut r = winresource::WindowsResource::new();
    r.set_icon(path.to_str().unwrap())
        .set("ProductName", "RAINY LENS")
        .set("CompanyName", "RAINY STUDIO")
        .set("Comments", "business@rainy.studio   90220101")
        .set("FileDescription", "RAINY LENS • Монгол орчуулга");
    if env::var("HOST").unwrap().contains("linux") {
        let arch = env::var("TARGET")
            .unwrap()
            .split('-')
            .next()
            .unwrap()
            .to_owned();
        r.set_windres_path(&format!("{arch}-w64-mingw32-windres"))
            .set_ar_path(&format!("{arch}-w64-mingw32-ar"));
    }
    r.compile().unwrap();
}
fn lens(x: f32, y: f32) -> bool {
    let d = x * x + y * y;
    ((0.418..=1.).contains(&d) && (x + y - 1.0).abs() > 0.059)
        || (x - 0.2).powi(2) + (y + 0.23).powi(2) < 0.018
}
fn icons() -> Vec<u8> {
    let sizes = [16usize, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut data = vec![0u8; 6 + 16 * sizes.len()];
    data[2] = 1;
    data[4] = sizes.len() as u8;
    for (i, n) in sizes.into_iter().enumerate() {
        let p = 6 + 16 * i;
        let off = data.len();
        let len = 40 + n * n * 4 + n * n.div_ceil(32) * 4;
        data[p] = n as u8;
        data[p + 1] = n as u8;
        data[p + 4] = 1;
        data[p + 6] = 32;
        data[p + 8..p + 12].copy_from_slice(&(len as u32).to_le_bytes());
        data[p + 12..p + 16].copy_from_slice(&(off as u32).to_le_bytes());
        data.resize(off + len, 0);
        data[off] = 40;
        data[off + 4..off + 8].copy_from_slice(&(n as u32).to_le_bytes());
        data[off + 8..off + 12].copy_from_slice(&(2 * n as u32).to_le_bytes());
        data[off + 12] = 1;
        data[off + 14] = 32;
        for y in 0..n {
            for x in 0..n {
                let mut sum = [0u32; 4];
                for k in 0..16 {
                    let u = (x as f32 + ((k % 4) as f32 + 0.5) / 4.) / n as f32;
                    let v = (y as f32 + ((k / 4) as f32 + 0.5) / 4.) / n as f32;
                    let a = u - 0.5;
                    let b = v - 0.5;
                    if (a.abs() - 0.267).max(0.).powi(2) + (b.abs() - 0.267).max(0.).powi(2)
                        > 0.232 * 0.232
                    {
                        continue;
                    }
                    let c = if lens(a / 0.337, b / 0.337) {
                        [255, 255, 255]
                    } else {
                        [255, (142. - 67. * v) as u32, (44. - 39. * u) as u32]
                    };
                    for j in 0..3 {
                        sum[j] += c[j]
                    }
                    sum[3] += 1;
                }
                let index = off + 40 + ((n - 1 - y) * n + x) * 4;
                for j in 0..3 {
                    data[index + j] = (sum[j] / sum[3].max(1)) as u8
                }
                data[index + 3] = (sum[3] * 255 / 16) as u8;
                if sum[3] == 0 {
                    data[off + 40 + n * n * 4 + (n - 1 - y) * n.div_ceil(32) * 4 + x / 8] |=
                        128 >> (x % 8);
                }
            }
        }
    }
    data
}
fn banner() -> Vec<u8> {
    let (w, h) = (492usize, 942usize);
    let len = 54 + w * h * 3;
    let mut d = vec![0u8; len];
    d[..2].copy_from_slice(b"BM");
    for (i, n) in [
        (2, len),
        (10, 54),
        (14, 40),
        (18, w),
        (22, h),
        (34, len - 54),
    ] {
        d[i..i + 4].copy_from_slice(&(n as u32).to_le_bytes());
    }
    d[26] = 1;
    d[28] = 24;
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let a = u - 0.5;
            let b = (v - 0.357) * 1.915;
            let radius = a.hypot(b);
            let wave = ((a + 0.54).hypot(b - 0.98) * 49.).sin();
            let glow = (-radius * 3.).exp();
            let color = if lens(a / 0.268, b / 0.268) {
                [255.; 3]
            } else {
                let light = (wave * 0.5 + 0.5).powi(12) * v * 19.
                    + glow * 45.
                    + if (radius - 0.406).abs() < 0.0015 || (radius - 0.437).abs() < 0.001 {
                        44.
                    } else {
                        0.
                    };
                [
                    255. - v * 86. + light,
                    141. - v * 104. + light,
                    7. + light * 0.8,
                ]
            };
            let p = 54 + ((h - y - 1) * w + x) * 3;
            for j in 0..3 {
                d[p + j] = color[j] as u8
            }
        }
    }
    d
}
