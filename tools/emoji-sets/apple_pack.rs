//! Builds Quill's "Apple" emoji sprite pack (`emoji-set-apple.zip`) from
//! the `emoji-datasource-apple` npm tarball: 64 px images, packed into
//! 16x16-cell lossless WebP sheets with a `config.json` index keyed by the
//! emoji without U+FE0F, plus the 4-face row preview (176x44 PNG).
//! Usage: apple-pack <emoji-datasource-apple.tgz> <out dir>

use image::{ImageEncoder, RgbaImage, imageops};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};

const CELL: u32 = 64;
const COLUMNS: u32 = 16;
const ROWS: u32 = 16;
const PER_SHEET: usize = (COLUMNS * ROWS) as usize;

fn key_of(stem: &str) -> Option<String> {
    stem.split('-')
        .map(|hex| u32::from_str_radix(hex, 16).ok().and_then(char::from_u32))
        .collect::<Option<Vec<char>>>()
        .map(|chars| chars.into_iter().filter(|c| *c != '\u{fe0f}').collect())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (tgz, out) = (&args[1], std::path::Path::new(&args[2]));
    std::fs::create_dir_all(out).unwrap();

    let mut images: BTreeMap<String, RgbaImage> = BTreeMap::new();
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(
        std::fs::File::open(tgz).unwrap(),
    ));
    for entry in archive.entries().unwrap() {
        let mut entry = entry.unwrap();
        let path = entry.path().unwrap().to_string_lossy().into_owned();
        let Some(name) = path.strip_prefix("package/img/apple/64/") else { continue };
        let Some(stem) = name.strip_suffix(".png") else { continue };
        let Some(key) = key_of(stem) else { continue };
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        let img = image::load_from_memory(&bytes).unwrap().to_rgba8();
        let img = if img.dimensions() == (CELL, CELL) {
            img
        } else {
            imageops::resize(&img, CELL, CELL, imageops::FilterType::Lanczos3)
        };
        images.entry(key).or_insert(img);
    }
    println!("emoji: {}", images.len());

    let sheets = images.len().div_ceil(PER_SHEET);
    let mut index = serde_json::Map::new();
    let mut zip_entries: Vec<(String, Vec<u8>)> = Vec::new();
    let keys: Vec<&String> = images.keys().collect();
    for sheet in 0..sheets {
        let mut canvas = RgbaImage::new(COLUMNS * CELL, ROWS * CELL);
        for (cell, key) in keys.iter().skip(sheet * PER_SHEET).take(PER_SHEET).enumerate() {
            let (x, y) = ((cell as u32 % COLUMNS) * CELL, (cell as u32 / COLUMNS) * CELL);
            imageops::replace(&mut canvas, &images[*key], x as i64, y as i64);
            index.insert((*key).clone(), serde_json::json!([sheet, cell]));
        }
        let mut webp = Vec::new();
        image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
            .write_image(canvas.as_raw(), canvas.width(), canvas.height(), image::ExtendedColorType::Rgba8)
            .unwrap();
        zip_entries.push((format!("emoji_{sheet}.webp"), webp));
    }
    let config = serde_json::json!({
        "version": 1, "cell": CELL, "columns": COLUMNS, "rows": ROWS,
        "sheets": sheets, "unicode": "16.0", "index": index,
    });
    zip_entries.insert(0, ("config.json".into(), serde_json::to_vec(&config).unwrap()));
    zip_entries.push((
        "LICENSE.txt".into(),
        b"Apple Color Emoji images (c) Apple Inc., taken from the emoji-datasource-apple\n\
npm package (iamcal/emoji-data, 16.0.0). The images are not covered by that\n\
package's MIT license; they remain Apple's. Quill packed them unchanged in\n\
pixels into 64 px lossless WebP sprite sheets for personal use.\n"
            .to_vec(),
    ));

    let mut zip_bytes = Vec::new();
    {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut zip_bytes));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, data) in &zip_entries {
            zip.start_file(name.as_str(), opts).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
    }
    std::fs::write(out.join("emoji-set-apple.zip"), &zip_bytes).unwrap();
    println!("sheets: {sheets}");
    println!("bytes: {}", zip_bytes.len());
    println!("sha256: {}", Sha256::digest(&zip_bytes).iter().map(|b| format!("{b:02x}")).collect::<String>());

    // The row preview: tdesktop's four faces, 44 px each.
    let mut preview = RgbaImage::new(176, 44);
    for (i, face) in ["😃", "😉", "😔", "😰"].iter().enumerate() {
        let img = imageops::resize(&images[*face], 44, 44, imageops::FilterType::Lanczos3);
        imageops::replace(&mut preview, &img, (i * 44) as i64, 0);
    }
    preview.save(out.join("emoji-set-apple-preview.png")).unwrap();
}
