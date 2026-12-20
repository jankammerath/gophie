//! Cross-platform discovery and loading of installed system TrueType/OpenType fonts.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Registry of installed system fonts (`.ttf` / `.otf`) discovered from standard OS directories.
#[derive(Debug, Clone, Default)]
pub struct SystemFonts {
    fonts: BTreeMap<String, PathBuf>,
}

impl SystemFonts {
    /// Scans standard OS font directories on macOS, Windows, and Linux.
    pub fn discover() -> Self {
        let mut fonts = BTreeMap::new();
        for dir in Self::font_directories() {
            if dir.is_dir() {
                Self::scan_dir(&dir, 0, &mut fonts);
            }
        }
        Self { fonts }
    }

    /// Returns all discovered font display names in alphabetical order.
    pub fn names(&self) -> Vec<&str> {
        self.fonts.keys().map(String::as_str).collect()
    }

    /// Loads the raw `.ttf`/`.otf` bytes for `font_name` (case-insensitive exact or prefix match).
    pub fn load_bytes(&self, font_name: &str) -> Option<Vec<u8>> {
        let query = font_name.trim();
        if query.is_empty() {
            return None;
        }

        let path = self.find_path(query)?;
        fs::read(path).ok()
    }

    fn find_path(&self, query: &str) -> Option<&Path> {
        if let Some(p) = self.fonts.get(query) {
            return Some(p.as_path());
        }
        let lower = query.to_ascii_lowercase();
        // Exact case-insensitive match first.
        if let Some((_, p)) = self
            .fonts
            .iter()
            .find(|(name, _)| name.to_ascii_lowercase() == lower)
        {
            return Some(p.as_path());
        }
        // Fallback: prefix match (e.g. "Menlo" -> "Menlo Regular").
        self.fonts
            .iter()
            .find(|(name, _)| name.to_ascii_lowercase().starts_with(&lower))
            .map(|(_, p)| p.as_path())
    }

    fn font_directories() -> Vec<PathBuf> {
        let mut dirs_list = Vec::new();

        #[cfg(target_os = "macos")]
        {
            dirs_list.push(PathBuf::from("/System/Library/Fonts"));
            dirs_list.push(PathBuf::from("/System/Library/Fonts/Supplemental"));
            dirs_list.push(PathBuf::from("/Library/Fonts"));
            if let Some(home) = dirs::home_dir() {
                dirs_list.push(home.join("Library/Fonts"));
            }
        }

        #[cfg(target_os = "windows")]
        {
            if let Ok(windir) = std::env::var("WINDIR") {
                dirs_list.push(PathBuf::from(windir).join("Fonts"));
            } else {
                dirs_list.push(PathBuf::from(r"C:\Windows\Fonts"));
            }
            if let Some(local_data) = dirs::data_local_dir() {
                dirs_list.push(local_data.join(r"Microsoft\Windows\Fonts"));
            }
        }

        #[cfg(all(unix, not(target_os = "macos")))]
        {
            dirs_list.push(PathBuf::from("/usr/share/fonts"));
            dirs_list.push(PathBuf::from("/usr/local/share/fonts"));
            if let Some(home) = dirs::home_dir() {
                dirs_list.push(home.join(".local/share/fonts"));
                dirs_list.push(home.join(".fonts"));
            }
        }

        dirs_list
    }

    fn scan_dir(dir: &Path, depth: usize, out: &mut BTreeMap<String, PathBuf>) {
        if depth > 3 {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                Self::scan_dir(&path, depth + 1, out);
                continue;
            }

            let is_supported = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf")
                });
            if !is_supported {
                continue;
            }

            // Skip hidden/system-internal dot-prefixed macOS fonts (e.g. ".SFNS...").
            let file_stem = match path.file_stem().and_then(|s| s.to_str()) {
                Some(s) if !s.starts_with('.') => s,
                _ => continue,
            };

            let display_name = read_sfnt_full_name(&path)
                .filter(|n| !n.is_empty() && !n.starts_with('.'))
                .unwrap_or_else(|| file_stem.replace(['-', '_'], " "));

            out.entry(display_name).or_insert(path);
        }
    }
}

/// Reads Name ID 4 (Full Font Name) from an OpenType/TrueType `name` table using targeted seeks.
fn read_sfnt_full_name(path: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};

    let mut file = fs::File::open(path).ok()?;
    let mut header = [0u8; 12];
    file.read_exact(&mut header).ok()?;
    let num_tables = u16::from_be_bytes([header[4], header[5]]) as usize;
    if num_tables == 0 || num_tables > 128 {
        return None;
    }

    let mut dir = vec![0u8; num_tables * 16];
    file.read_exact(&mut dir).ok()?;

    for i in 0..num_tables {
        let rec = i * 16;
        if &dir[rec..rec + 4] == b"name" {
            let offset = u32::from_be_bytes([
                dir[rec + 8],
                dir[rec + 9],
                dir[rec + 10],
                dir[rec + 11],
            ]) as u64;
            let len = u32::from_be_bytes([
                dir[rec + 12],
                dir[rec + 13],
                dir[rec + 14],
                dir[rec + 15],
            ]) as usize;
            if !(6..=512 * 1024).contains(&len) {
                return None;
            }
            file.seek(SeekFrom::Start(offset)).ok()?;
            let mut table = vec![0u8; len];
            file.read_exact(&mut table).ok()?;
            return parse_name_table(&table);
        }
    }
    None
}

#[cfg(test)]
fn parse_sfnt_full_name(data: &[u8]) -> Option<String> {
    if data.len() < 12 {
        return None;
    }
    let num_tables = u16::from_be_bytes([data[4], data[5]]) as usize;
    if data.len() < 12 + num_tables * 16 {
        return None;
    }

    for i in 0..num_tables {
        let rec = 12 + i * 16;
        if &data[rec..rec + 4] == b"name" {
            let start = u32::from_be_bytes([
                data[rec + 8],
                data[rec + 9],
                data[rec + 10],
                data[rec + 11],
            ]) as usize;
            let len = u32::from_be_bytes([
                data[rec + 12],
                data[rec + 13],
                data[rec + 14],
                data[rec + 15],
            ]) as usize;
            let end = start.checked_add(len)?;
            if end <= data.len() {
                return parse_name_table(&data[start..end]);
            }
        }
    }
    None
}

fn parse_name_table(table: &[u8]) -> Option<String> {
    if table.len() < 6 {
        return None;
    }
    let count = u16::from_be_bytes([table[2], table[3]]) as usize;
    let string_offset = u16::from_be_bytes([table[4], table[5]]) as usize;
    if table.len() < 6 + count * 12 {
        return None;
    }

    let mut fallback_ascii: Option<String> = None;

    for i in 0..count {
        let rec = 6 + i * 12;
        let platform_id = u16::from_be_bytes([table[rec], table[rec + 1]]);
        let name_id = u16::from_be_bytes([table[rec + 6], table[rec + 7]]);
        if name_id != 4 {
            continue;
        }
        let len = u16::from_be_bytes([table[rec + 8], table[rec + 9]]) as usize;
        let offset = u16::from_be_bytes([table[rec + 10], table[rec + 11]]) as usize;
        let start = string_offset.checked_add(offset)?;
        let end = start.checked_add(len)?;
        if end > table.len() {
            continue;
        }
        let raw = &table[start..end];

        // Platform 3 (Windows) or 0 (Unicode) uses UTF-16BE.
        if (platform_id == 3 || platform_id == 0) && len.is_multiple_of(2) {
            let units: Vec<u16> = raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes(*c))
                .collect();
            if let Ok(decoded) = String::from_utf16(&units) {
                let trimmed = decoded.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        } else if platform_id == 1 {
            // Platform 1 (Macintosh Roman)
            let decoded: String = raw
                .iter()
                .filter(|&&b| (0x20..0x7F).contains(&b))
                .map(|&b| b as char)
                .collect();
            let trimmed = decoded.trim();
            if !trimmed.is_empty() {
                fallback_ascii = Some(trimmed.to_string());
            }
        }
    }

    fallback_ascii
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_embedded_inconsolata_name() {
        let bytes = include_bytes!("../../res/Inconsolata-Regular.ttf");
        let name = parse_sfnt_full_name(bytes).expect("should read full name from TTF");
        assert!(name.contains("Inconsolata"), "unexpected name: {}", name);
    }
}
