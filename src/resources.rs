use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const RES_MAGIC: &[u8; 8] = b"CG10RES\0";
const RES_VERSION: u32 = 1;

struct ResourceEntry {
    offset: u64,
    size: u64,
}

struct ResourcePack {
    path: PathBuf,
    entries: HashMap<String, ResourceEntry>,
}

static PACK: OnceLock<Option<ResourcePack>> = OnceLock::new();

fn normalize_key(path: &str) -> String {
    let s = path.replace('\\', "/").to_ascii_lowercase();
    s.strip_prefix("assets/").unwrap_or(&s).to_string()
}

fn find_pack_path() -> Option<PathBuf> {
    let direct = Path::new("resources.d");
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent();
        for _ in 0..4 {
            if let Some(d) = dir {
                let candidate = d.join("resources.d");
                if candidate.is_file() {
                    return Some(candidate);
                }
                dir = d.parent();
            } else {
                break;
            }
        }
    }
    None
}

fn read_u32_le(file: &mut File) -> Option<u32> {
    let mut buf = [0u8; 4];
    file.read_exact(&mut buf).ok()?;
    Some(u32::from_le_bytes(buf))
}

fn read_u64_le(file: &mut File) -> Option<u64> {
    let mut buf = [0u8; 8];
    file.read_exact(&mut buf).ok()?;
    Some(u64::from_le_bytes(buf))
}

fn load_pack() -> Option<ResourcePack> {
    let path = find_pack_path()?;
    let mut file = File::open(&path).ok()?;

    let mut magic = [0u8; 8];
    file.read_exact(&mut magic).ok()?;
    if &magic != RES_MAGIC {
        return None;
    }

    let version = read_u32_le(&mut file)?;
    if version != RES_VERSION {
        return None;
    }

    let count = read_u32_le(&mut file)? as usize;
    let mut entries = HashMap::with_capacity(count);
    for _ in 0..count {
        let name_len = read_u32_le(&mut file)? as usize;
        let mut name_buf = vec![0u8; name_len];
        file.read_exact(&mut name_buf).ok()?;
        let key = String::from_utf8(name_buf).ok()?;
        let offset = read_u64_le(&mut file)?;
        let size = read_u64_le(&mut file)?;
        entries.insert(key, ResourceEntry { offset, size });
    }

    Some(ResourcePack { path, entries })
}

fn pack() -> Option<&'static ResourcePack> {
    PACK.get_or_init(load_pack).as_ref()
}

pub fn has_resources() -> bool {
    pack().is_some()
}

pub fn read_asset(path: &str) -> Option<Vec<u8>> {
    // 1. Try packed resources.d first
    if let Some(p) = pack() {
        let key = normalize_key(path);
        if let Some(entry) = p.entries.get(&key) {
            if let Ok(mut file) = File::open(&p.path) {
                if file.seek(SeekFrom::Start(entry.offset)).is_ok() {
                    let mut data = vec![0u8; entry.size as usize];
                    if file.read_exact(&mut data).is_ok() {
                        return Some(data);
                    }
                }
            }
        }
    }

    // 2. Fallback to loose files on disk (for dev or unbundled Assets/)
    #[cfg(not(target_os = "android"))]
    {
        if let Ok(bytes) = std::fs::read(path) {
            return Some(bytes);
        }
        if let Ok(exe) = std::env::current_exe() {
            let mut dir = exe.parent();
            for _ in 0..4 {
                if let Some(d) = dir {
                    let candidate = d.join(path);
                    if let Ok(bytes) = std::fs::read(&candidate) {
                        return Some(bytes);
                    }
                    dir = d.parent();
                } else {
                    break;
                }
            }
        }
    }

    None
}
