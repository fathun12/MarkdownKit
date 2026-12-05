use std::path::Path;

pub fn convert(path: &Path) -> Result<String, String> {
    let html = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    htmd::convert(&html).map_err(|e| e.to_string())
}