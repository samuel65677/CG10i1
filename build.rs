use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use image::imageops::FilterType;

const RES_MAGIC: &[u8; 8] = b"CG10RES\0";
const RES_VERSION: u32 = 1;

fn normalize_key(rel: &str) -> String {
    rel.replace('\\', "/").to_ascii_lowercase()
}

fn collect_assets(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) -> io::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_assets(&path, base, out)?;
        } else if path.is_file() {
            if let Ok(rel) = path.strip_prefix(base) {
                let rel_str = rel.to_string_lossy().to_string();
                let key = normalize_key(&rel_str);
                println!("cargo:rerun-if-changed={}", path.display());
                out.push((key, path));
            }
        }
    }
    Ok(())
}

fn pack_resources(assets_dir: &Path, out_path: &Path) -> io::Result<()> {
    let mut entries = Vec::new();
    collect_assets(assets_dir, assets_dir, &mut entries)?;
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut payloads = Vec::with_capacity(entries.len());
    for (key, path) in &entries {
        let data = fs::read(path)?;
        payloads.push((key.as_bytes().to_vec(), data));
    }

    // Header: magic (8) + version (4) + count (4)
    let mut header_size: u64 = 8 + 4 + 4;
    for (key_bytes, _) in &payloads {
        // name_len (4) + name + offset (8) + size (8)
        header_size += 4 + key_bytes.len() as u64 + 8 + 8;
    }

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = File::create(out_path)?;
    file.write_all(RES_MAGIC)?;
    file.write_all(&RES_VERSION.to_le_bytes())?;
    file.write_all(&(payloads.len() as u32).to_le_bytes())?;

    let mut cursor = header_size;
    for (key_bytes, data) in &payloads {
        let size = data.len() as u64;
        file.write_all(&(key_bytes.len() as u32).to_le_bytes())?;
        file.write_all(key_bytes)?;
        file.write_all(&cursor.to_le_bytes())?;
        file.write_all(&size.to_le_bytes())?;
        cursor += size;
    }
    for (_, data) in &payloads {
        file.write_all(data)?;
    }
    file.flush()?;
    Ok(())
}

fn profile_dir_from_out_dir(out_dir: &Path) -> Option<PathBuf> {
    // Typical layout: <target_dir>/<profile>/build/<pkg-hash>/out
    let build_pkg = out_dir.parent()?;
    let build_dir = build_pkg.parent()?;
    let profile_dir = build_dir.parent()?;
    Some(profile_dir.to_path_buf())
}

fn main() {
    println!("cargo:rerun-if-changed=Assets");
    println!("cargo:rerun-if-changed=Assets/Icon.png");
    println!("cargo:rerun-if-changed=c/gamejolt_bridge.h");
    println!("cargo:rerun-if-changed=c/gamejolt_bridge.c");

    // Compile the C bridge for Game Jolt API integration
    cc::Build::new()
        .file("c/gamejolt_bridge.c")
        .include("c")
        .compile("gamejolt_bridge");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let assets_dir = if Path::new("Assets").is_dir() {
        PathBuf::from("Assets")
    } else {
        PathBuf::from("assets")
    };

    // Pack all assets into resources.d right next to the compiled executable
    if let Some(profile_dir) = profile_dir_from_out_dir(&out_dir) {
        let res_path = profile_dir.join("resources.d");
        pack_resources(&assets_dir, &res_path)
            .unwrap_or_else(|e| panic!("Failed to pack {}: {}", res_path.display(), e));
    }

    let img = image::open(assets_dir.join("Icon.png")).expect("Failed to open Assets/Icon.png");

    // Raw RGBA icons for desktop window icon (Windows, Linux, macOS)
    for (size, filename) in [
        (16u32, "icon_16.rgba"),
        (32u32, "icon_32.rgba"),
        (64u32, "icon_64.rgba"),
    ] {
        let rgba = img
            .resize_exact(size, size, FilterType::Lanczos3)
            .to_rgba8()
            .into_raw();
        fs::write(out_dir.join(filename), rgba)
            .unwrap_or_else(|e| panic!("Failed to write {}: {}", filename, e));
    }

    #[cfg(target_os = "windows")]
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let ico_path = out_dir.join("icon.ico");
        img.resize_exact(256, 256, FilterType::Lanczos3)
            .save_with_format(&ico_path, image::ImageFormat::Ico)
            .expect("Failed to generate icon.ico from Assets/Icon.png");

        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().expect("Invalid icon.ico path"));
        res.compile().expect("Failed to compile Windows icon resource");

        println!("cargo:rustc-link-lib=winhttp");
        println!("cargo:rustc-link-lib=bcrypt");
    }
}
