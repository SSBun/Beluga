use flate2::read::ZlibDecoder;
use std::{collections::HashMap, io::Read, sync::LazyLock};

// Only the fixed manifest is addressable. No caller-supplied filesystem paths.
const DATA: &[u8] = include_bytes!("../../specs/specs.bin");
type Entry = (usize, usize, usize, serde::de::IgnoredAny);
static FILES: LazyLock<HashMap<&'static str, Entry>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../specs/manifest.json"))
        .expect("Invalid embedded completion manifest")
});

pub(super) fn read(path: &str) -> Result<String, String> {
    let &(offset, length, size, _) = FILES.get(path).ok_or("Missing bundled completion spec")?;
    let bytes = DATA
        .get(offset..offset.saturating_add(length))
        .ok_or("Invalid bundled completion range")?;
    let mut text = String::with_capacity(size);
    ZlibDecoder::new(bytes)
        .take(size as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() != size {
        return Err("Invalid bundled completion size".into());
    }
    Ok(text)
}
