use std::io::Read;
use std::path::Path;

/// Formats decoded by the built-in pure-Rust decoders.
pub const IMAGE_EXT: &[&str] = &[
    "jpg", "jpeg", "jpe", "jfif", "jif", "png", "apng", "gif", "webp", "bmp", "dib", "tif", "tiff", "ico",
    "jxl", "svg", "svgz", "tga", "qoi", "avif",
];

/// Formats that are listed and thumbnailed but need a codec that is not built in yet.
pub const PENDING_EXT: &[&str] = &[
    "heic", "heif", "jxr", "wdp", "hdp", "dng", "cr2", "cr3", "nef", "nrw", "arw", "orf",
    "rw2", "raf", "pef", "srw",
];

pub const VIDEO_EXT: &[&str] = &[
    "mp4", "m4v", "mkv", "mts", "m2ts", "avi", "mov", "webm", "wmv", "mpg", "mpeg", "mpe",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Image,
    Pending,
    Video,
}

pub fn ext_of(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default()
}

pub fn kind_of(path: &Path) -> Option<Kind> {
    let ext = ext_of(path);
    let e = ext.as_str();
    if IMAGE_EXT.contains(&e) {
        Some(Kind::Image)
    } else if PENDING_EXT.contains(&e) {
        Some(Kind::Pending)
    } else if VIDEO_EXT.contains(&e) {
        Some(Kind::Video)
    } else {
        None
    }
}

pub fn is_svg(path: &Path) -> bool {
    matches!(ext_of(path).as_str(), "svg" | "svgz")
}

/// Detects AVIF by its ISO-BMFF brands, not only by the file extension.
pub fn is_avif(path: &Path) -> bool {
    if ext_of(path) == "avif" {
        return true;
    }
    let mut header = [0u8; 64];
    let n = std::fs::File::open(path)
        .and_then(|mut f| f.read(&mut header))
        .unwrap_or(0);
    is_avif_header(&header[..n])
}

fn is_avif_header(data: &[u8]) -> bool {
    if data.len() < 12 || &data[4..8] != b"ftyp" {
        return false;
    }
    let box_size = u32::from_be_bytes(data[..4].try_into().unwrap()) as usize;
    let end = if box_size == 0 { data.len() } else { box_size.min(data.len()) };
    end >= 12 && data[8..end]
        .chunks_exact(4)
        .any(|brand| brand == b"avif" || brand == b"avis")
}

pub fn is_session(path: &Path) -> bool {
    ext_of(path) == "ivsession"
}

#[cfg(test)]
mod tests {
    use super::is_avif_header;

    #[test]
    fn detects_avif_regardless_of_major_brand() {
        let avif = b"\0\0\0\x1cftypavif\0\0\0\0avifmif1miaf";
        let compatible = b"\0\0\0\x18ftypmif1\0\0\0\0avifmiaf";
        assert!(is_avif_header(avif));
        assert!(is_avif_header(compatible));
    }

    #[test]
    fn rejects_non_avif_signatures() {
        assert!(!is_avif_header(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"));
        assert!(!is_avif_header(b"\0\0\0\x18ftypheic\0\0\0\0mif1heic"));
        assert!(!is_avif_header(b"short"));
    }
}
