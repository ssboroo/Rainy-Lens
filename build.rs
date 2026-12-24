use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    // BGRA icon with a transparent rounded square and a cut lens ring.
    let mut data = vec![0u8; 62 + 64 * 64 * 4 + 64 * 8];
    data[2] = 1;
    data[4] = 1;
    data[6] = 64;
    data[7] = 64;
    data[10] = 1;
    data[12] = 32;
    let len = (data.len() - 22) as u32;
    data[14..18].copy_from_slice(&len.to_le_bytes());
    data[18] = 22;
    data[22] = 40;
    data[26] = 64;
    data[30] = 128;
    data[34] = 1;
    data[36] = 32;
    for y in 0..64 {
        for x in 0..64 {
            let a = x as f32 - 31.5;
            let b = 31.5 - y as f32;
            let d = a * a + b * b;
            let i = 62 + (y * 64 + x) * 4;
            if (a.abs() - 17.).max(0.).powi(2) + (b.abs() - 17.).max(0.).powi(2) > 225. {
                continue;
            }
            let white = ((195.0..=460.).contains(&d) && (a + b - 21.).abs() > 1.4)
                || (a - 4.).powi(2) + (b + 5.).powi(2) < 10.;
            data[i..i + 4].copy_from_slice(if white {
                &[255; 4]
            } else {
                &[255, 101, 5, 255]
            });
        }
    }
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("rainy.ico");
    fs::write(&path, data).unwrap();
    let mut r = winresource::WindowsResource::new();
    r.set_icon(path.to_str().unwrap())
        .set("ProductName", "RAINY LENS")
        .set("FileDescription", "Rainy Lens • English to Mongolian");
    if env::var("HOST").unwrap().contains("linux") {
        r.set_windres_path("x86_64-w64-mingw32-windres")
            .set_ar_path("x86_64-w64-mingw32-ar");
    }
    r.compile().unwrap();
}
