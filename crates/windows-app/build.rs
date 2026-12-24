//! Zero-dependency Windows resource build script.
//!
//! Only runs resource compilation when targeting Windows (`CARGO_CFG_TARGET_OS == "windows"`).
//! Generates a valid multi-resolution minimalist white `'V'` `.ico` file inside `OUT_DIR`,
//! invokes `rc.exe` to compile `assets/app.rc` (icon + manifest + `VERSIONINFO`), and passes
//! the resulting `.res` file to the MSVC linker.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/app.rc");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env != "msvc" {
        // Non-MSVC toolchains (e.g. GNU/MinGW) use windres instead of rc.exe; skip gracefully.
        return;
    }

    let Ok(out_dir_str) = env::var("OUT_DIR") else {
        println!("cargo:warning=OUT_DIR not set; skipping Windows resource embedding");
        return;
    };
    let out_dir = PathBuf::from(out_dir_str);

    let Ok(manifest_dir_str) = env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let assets_dir = PathBuf::from(manifest_dir_str).join("assets");
    let rc_file = assets_dir.join("app.rc");
    let ico_file = out_dir.join("vietkey.ico");
    let res_file = out_dir.join("vietkey.res");

    if let Err(err) = write_vietkey_ico(&ico_file) {
        println!("cargo:warning=Failed to generate vietkey.ico: {err}");
        return;
    }

    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe not found; skipping Windows resource embedding");
        return;
    };

    let pkg_ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
    let ver_comma = version_to_comma_quad(&pkg_ver);
    let version_header = out_dir.join("version.h");
    let header_content = format!(
        "#define APP_VER_COMMA {ver_comma}\n#define APP_VER_STR \"{pkg_ver}\"\n"
    );
    if let Err(err) = fs::write(&version_header, header_content) {
        println!("cargo:warning=Failed to generate version.h: {err}");
        return;
    }

    let status = Command::new(&rc_exe)
        .arg("/nologo")
        .arg(format!("/fo{}", res_file.display()))
        .arg(format!("/I{}", out_dir.display()))
        .arg(format!("/I{}", assets_dir.display()))
        .arg(&rc_file)
        .status();

    match status {
        Ok(s) if s.success() && res_file.exists() => {
            // Avoid CVT1100 duplicate manifest error with MSVC default manifest.
            println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
            println!("cargo:rustc-link-arg-bins={}", res_file.display());
        }
        Ok(s) => {
            println!("cargo:warning=rc.exe exited with status {s}; skipping resource embedding");
        }
        Err(err) => {
            println!("cargo:warning=Failed to execute rc.exe: {err}");
        }
    }
}

fn version_to_comma_quad(version: &str) -> String {
    let mut parts = [0u32; 4];
    let clean = version.split(['-', '+']).next().unwrap_or(version);
    for (i, seg) in clean.split('.').take(4).enumerate() {
        parts[i] = seg.parse::<u32>().unwrap_or(0);
    }
    format!("{},{},{},{}", parts[0], parts[1], parts[2], parts[3])
}

fn find_rc_exe() -> Option<PathBuf> {
    // 1. Check PATH first.
    if let Ok(output) = Command::new("rc.exe").arg("/?").output()
        && (output.status.success() || !output.stdout.is_empty() || !output.stderr.is_empty())
    {
        return Some(PathBuf::from("rc.exe"));
    }

    // 2. Search Windows Kits\10\bin\<version>\x64\rc.exe (latest SDK version first).
    let roots = ["ProgramFiles(x86)", "ProgramFiles"];
    for env_key in roots {
        let Some(root) = env::var_os(env_key) else {
            continue;
        };
        let bin_dir = PathBuf::from(root).join("Windows Kits").join("10").join("bin");
        let Ok(entries) = fs::read_dir(&bin_dir) else {
            continue;
        };
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        versions.reverse();
        for dir in versions {
            let candidate = dir.join("x64").join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

/// Writes a valid multi-resolution (16x16, 32x32, 48x48) 32-bit BGRA `.ico` file
/// containing a crisp minimalist white `'V'` on a transparent background.
fn write_vietkey_ico(path: &Path) -> std::io::Result<()> {
    let sizes: &[usize] = &[16, 32, 48];
    let mut images: Vec<(usize, Vec<u8>)> = Vec::with_capacity(sizes.len());

    for &size in sizes {
        images.push((size, build_ico_dib(size)));
    }

    let mut file = Vec::new();
    // ICONDIR header (6 bytes)
    file.extend_from_slice(&0u16.to_le_bytes()); // reserved
    file.extend_from_slice(&1u16.to_le_bytes()); // type: 1 = icon
    file.extend_from_slice(&(images.len() as u16).to_le_bytes());

    let mut offset = 6u32 + (images.len() as u32) * 16u32;
    for (size, dib) in &images {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        file.push(dim); // width
        file.push(dim); // height
        file.push(0); // color count
        file.push(0); // reserved
        file.extend_from_slice(&1u16.to_le_bytes()); // planes
        file.extend_from_slice(&32u16.to_le_bytes()); // bit count
        file.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        file.extend_from_slice(&offset.to_le_bytes());
        offset += dib.len() as u32;
    }

    for (_, dib) in images {
        file.extend_from_slice(&dib);
    }

    fs::write(path, file)
}

fn build_ico_dib(size: usize) -> Vec<u8> {
    let xor_len = size * size * 4;
    let mask_stride = size.div_ceil(32) * 4;
    let mask_len = mask_stride * size;
    let mut dib = Vec::with_capacity(40 + xor_len + mask_len);

    // BITMAPINFOHEADER (40 bytes; biHeight = 2 * size for ICO XOR + AND masks)
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight
    dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression (BI_RGB)
    dib.extend_from_slice(&((xor_len + mask_len) as u32).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    dib.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // Straight BGRA XOR bitmap stored bottom-up.
    const SAMPLES: usize = 4;
    let inv_size = 1.0 / size as f32;
    let inv_samples = 1.0 / (SAMPLES * SAMPLES) as f32;
    let stroke_width = (1.55 / size as f32).clamp(0.048, 0.068);

    for row in (0..size).rev() {
        for col in 0..size {
            let mut cov = 0.0f32;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let u = (col as f32 + (sx as f32 + 0.5) / SAMPLES as f32) * inv_size;
                    let v = (row as f32 + (sy as f32 + 0.5) / SAMPLES as f32) * inv_size;
                    let sd = polygon_sdf(u, v, &V_VERTS);
                    if sd <= 0.0 && sd >= -stroke_width {
                        cov += 1.0;
                    }
                }
            }
            let alpha = (cov * inv_samples).clamp(0.0, 1.0);
            if alpha > 0.0 {
                let a = (alpha * 255.0).round() as u8;
                // Pure white #FFFFFF hollow glyph with smooth anti-aliased alpha.
                dib.extend_from_slice(&[255, 255, 255, a]);
            } else {
                dib.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }

    // AND mask (all zero -> alpha channel controls transparency).
    dib.resize(dib.len() + mask_len, 0);
    dib
}

const V_VERTS: [(f32, f32); 7] = [
    (0.09, 0.12),
    (0.29, 0.12),
    (0.50, 0.62),
    (0.71, 0.12),
    (0.91, 0.12),
    (0.61, 0.88),
    (0.39, 0.88),
];

fn polygon_sdf(px: f32, py: f32, verts: &[(f32, f32)]) -> f32 {
    if verts.is_empty() {
        return f32::INFINITY;
    }
    let mut min_dist_sq = f32::INFINITY;
    let mut inside = false;
    let mut j = verts.len() - 1;

    for (i, &(ax, ay)) in verts.iter().enumerate() {
        let (bx, by) = verts[j];
        let ex = bx - ax;
        let ey = by - ay;
        let wx = px - ax;
        let wy = py - ay;
        let e_len_sq = ex * ex + ey * ey;
        let t = if e_len_sq <= f32::EPSILON {
            0.0
        } else {
            ((wx * ex + wy * ey) / e_len_sq).clamp(0.0, 1.0)
        };
        let dx = wx - ex * t;
        let dy = wy - ey * t;
        let d_sq = dx * dx + dy * dy;
        if d_sq < min_dist_sq {
            min_dist_sq = d_sq;
        }
        if (ay > py) != (by > py) {
            let x_cross = ax + (py - ay) * ex / ey;
            if px < x_cross {
                inside = !inside;
            }
        }
        j = i;
    }

    let dist = min_dist_sq.sqrt();
    if inside { -dist } else { dist }
}
