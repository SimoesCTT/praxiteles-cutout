//! Praxiteles — background remover.
//!
//! Rust CLI. Segmentation runs locally in-process; your photos never
//! leave your machine. `praxiteles setup` fetches the model weights
//! once (183 MB) and checksum-verifies them.
//!
//! Free demo: one image at a time, transparent PNG up to 1024 px on the
//! long side, 3 images a day.
//! Pro (US$9/month): batch folders, full resolution, white/black/colour
//! backgrounds, mask export, no daily limit. Unlock with the monthly
//! code emailed after payment: `praxiteles unlock CODE`.
//! Only SHA-256 hashes of codes ship here.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};
use std::time::{SystemTime, UNIX_EPOCH};

use image::{DynamicImage, GenericImageView, GrayImage, ImageBuffer, Rgba, RgbaImage};

const VERSION: &str = "1.0.0";
const FREE_IMAGES_PER_DAY: u32 = 3;
const FREE_MAX_SIDE: u32 = 1024;
const MODEL_INPUT: u32 = 1024;
const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "gif"];
const MODEL_FILE: &str = "praxiteles-lite.onnx";
const MODEL_BYTES: u64 = 182_853_554;
const MODEL_SHA256: &str = "6f1c156e26077b8189dc7592d3e282c015cf5e33364cbb2adb2d2e14d70bf506";
// Weights mirror named in ATTRIBUTION.md; fetched once by `setup`.
const MODEL_URL: &str = "https://huggingface.co/strangelab/BiRefNet-lite-rembg-ONNX-CPU/resolve/main/birefnet-general-lite.onnx";
const RUNTIME_VERSION: &str = "1.31.0";

// month -> sha256(unlock code)
const CODE_HASHES: &[(&str, &str)] = &[
    ("2026-12", "a503cedb3f94761fa0646a6c9573f87906b98b7520afafd9a04eea9b0e8ef4bb"),
    ("2027-01", "9603e665f00b9eb0ad56ce82232e020a4d98423e822ef39d61414b4dc41eaccb"),
    ("2027-02", "b6adb15f23e8b4831f12033a1dc104ae10d3871b0b2731cde6a5fcde79261f02"),
    ("2027-03", "5b6a7c4bd7398741eb9fe51ed57ad29e7de00716d231965975920673c8bdc0b6"),
    ("2027-04", "1ead6f19d9e527c865d185a8e5090b09e0a38f0f57d6103e13483164036d0f25"),
    ("2027-05", "efcac17a5494854bc7c5f4c684233cc432292d5ca6d61b91eb76d14707fc0f16"),
    ("2027-06", "46913d206d76f499555c331b5e72ebedd92f88372a574e669771d0ce142583dd"),
    ("2027-07", "6d813f45fb908e2689874f3939a161065065385172dc2cf4dd3c59e7a6e005df"),
    ("2027-08", "14b000afda8450dbffa3ca4ab57849700926df4f70a427e37e771ad5b4574dcb"),
    ("2027-09", "e9843fac738a28c654fba970c082357945967b54e93f0ced0349145c74c4f1e7"),
    ("2027-10", "e507100ca0445ac31d7f4ae00acbaf0568152c99ed3f20df996a825fd9a9aa5d"),
    ("2027-11", "eaec2bc3055e669648e1643a5d5ff5d727510d0cccc46c334a4b4fae0e1c6d0a"),
    ("2027-12", "748a0010ca9d6e133f8e15770094c28af6a1c903b86211306ec3a3ecd3d406d3"),
    ("2028-01", "7573ec48608d650a96b735761b7aef8122c02cc689f9bd46fee1e965ebae17d9"),
    ("2028-02", "5bbed78af1deefb18c4f87e65a816283a9d391cac463929199447296975d1025"),
    ("2028-03", "25d1a4078b3ee720c14cd316b32aee2397be8b6d28c8e20d87314ce523d10346"),
    ("2028-04", "7df3b01dda17f3dc2db9ecb68e2e1dd6d0755093389bef9e7825300277b2c9e8"),
    ("2028-05", "fafc98d95bf4adb2e29e3384c83a3f00981643a9b8d1f34e4a5694c15968f6cd"),
    ("2028-06", "514d365f30bf7ab92fbae6376061187b3f9bef5ea9f5270a6a941a48a920e4a4"),
    ("2028-07", "913e5b9cc1a5c5e6b936f9727ad7497449c7c708dcb787c3b669409636b8e0b3"),
    ("2028-08", "d658467dcfc451ef7b549d3cacd4b8f49b05be63d96745e9e233d9e099e791a2"),
    ("2028-09", "4a8ce32c07e436cd30c2c49da172e5ee50264e46d65e24812d60d173c02e82fb"),
    ("2028-10", "324ab440a34b5fa9ebc558602297789e3e64ad622f022af4d9e50941e8ab17a8"),
    ("2028-11", "c609ff9fdb28bd729624400e79cceb42b2dd492eff7e5c9a9f505a8af8c2fbd1"),
    ("2028-12", "0577e7065e6b86ba76293812f8dbdc41944d46ab7a612c695670d43f09f85ac7"),
];

// Filled in once the Singapore Stripe link and Payhip listing are live.
const STRIPE_PRO_URL: &str = "https://buy.stripe.com/00w7sEfL92lH93PfibbbG0A";
const PAYHIP_URL: &str = "https://payhip.com/b/jJzEp";

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bitlen = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn today() -> (i64, u32, u32) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = secs.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn this_month() -> String {
    let (y, m, _) = today();
    format!("{y:04}-{m:02}")
}

fn state_dir() -> PathBuf {
    let base = env::var_os("PRAXITELES_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::var_os("HOME")
                .map(|h| PathBuf::from(h).join(".praxiteles"))
                .unwrap_or_else(|| PathBuf::from(".praxiteles"))
        });
    let _ = fs::create_dir_all(&base);
    base
}

fn model_path() -> PathBuf {
    env::var_os("PRAXITELES_MODEL")
        .map(PathBuf::from)
        .unwrap_or_else(|| state_dir().join("models").join(MODEL_FILE))
}

fn runtime_lib_path() -> PathBuf {
    if let Some(p) = env::var_os("PRAXITELES_RUNTIME_LIB") {
        return PathBuf::from(p);
    }
    let name = if cfg!(target_os = "macos") {
        "libonnxruntime.dylib"
    } else if cfg!(target_os = "windows") {
        "onnxruntime.dll"
    } else {
        "libonnxruntime.so"
    };
    state_dir().join("lib").join(name)
}

/// Official inference-runtime release archive for this platform, if any.
fn runtime_archive_url() -> Option<String> {
    let os = if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        return None;
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86_64") {
        "x64"
    } else {
        return None;
    };
    Some(format!(
        "https://github.com/microsoft/onnxruntime/releases/download/v{RUNTIME_VERSION}/onnxruntime-{os}-{arch}-{RUNTIME_VERSION}.tgz"
    ))
}

fn code_month(code: &str) -> Option<&'static str> {
    let digest = sha256_hex(code.trim().to_uppercase().as_bytes());
    CODE_HASHES
        .iter()
        .find(|(_, hash)| *hash == digest)
        .map(|(month, _)| *month)
}

fn json_string_field(text: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\"");
    let at = text.find(&needle)? + needle.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn json_number_field(text: &str, field: &str) -> Option<f64> {
    let needle = format!("\"{field}\"");
    let at = text.find(&needle)? + needle.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn pro_month() -> Option<String> {
    if let Ok(code) = env::var("PRAXITELES_PRO_CODE") {
        if let Some(month) = code_month(&code) {
            if month >= this_month().as_str() {
                return Some(month.to_string());
            }
        }
    }
    let text = fs::read_to_string(state_dir().join("pro.json")).ok()?;
    let month = json_string_field(&text, "month")?;
    if month >= this_month() {
        Some(month)
    } else {
        None
    }
}

fn is_pro() -> bool {
    pro_month().is_some()
}

fn upsell(feature: &str) -> String {
    let mut lines = vec![
        format!("{feature} is a Praxiteles Pro feature (US$9/month)."),
        "Pro unlocks: batch folders, full resolution, white/black/colour backgrounds, mask export, and no daily limit.".to_string(),
    ];
    if !STRIPE_PRO_URL.is_empty() {
        lines.push(format!("Subscribe: {STRIPE_PRO_URL}"));
    }
    if !PAYHIP_URL.is_empty() {
        lines.push(format!("Or buy on Payhip: {PAYHIP_URL}"));
    }
    if STRIPE_PRO_URL.is_empty() && PAYHIP_URL.is_empty() {
        lines.push("To subscribe, email amexsimoes@gmail.com and you will be sent the checkout link and your unlock code.".to_string());
    }
    lines.push("After payment you are emailed a monthly unlock code:  praxiteles unlock CODE".to_string());
    lines.join("\n")
}

fn free_used_today() -> u32 {
    let (y, m, d) = today();
    let date = format!("{y:04}-{m:02}-{d:02}");
    if let Ok(text) = fs::read_to_string(state_dir().join("usage.json")) {
        if json_string_field(&text, "date").as_deref() == Some(date.as_str()) {
            return json_number_field(&text, "images").unwrap_or(0.0) as u32;
        }
    }
    0
}

fn record_free_image() {
    let (y, m, d) = today();
    let used = free_used_today() + 1;
    let _ = fs::write(
        state_dir().join("usage.json"),
        format!("{{\"date\":\"{y:04}-{m:02}-{d:02}\",\"images\":{used}}}"),
    );
}

/// Parse a background choice: transparent, white, black or #RRGGBB.
fn parse_background(s: &str) -> Result<Option<[u8; 3]>, String> {
    match s.to_lowercase().as_str() {
        "transparent" | "none" => Ok(None),
        "white" => Ok(Some([255, 255, 255])),
        "black" => Ok(Some([0, 0, 0])),
        hex if hex.starts_with('#') && hex.len() == 7 => {
            let v = u32::from_str_radix(&hex[1..], 16)
                .map_err(|_| format!("Bad colour: {s} (use #RRGGBB)"))?;
            Ok(Some([
                ((v >> 16) & 0xff) as u8,
                ((v >> 8) & 0xff) as u8,
                (v & 0xff) as u8,
            ]))
        }
        _ => Err(format!(
            "Unknown background '{s}': use transparent, white, black or #RRGGBB"
        )),
    }
}

/// The model returns logits; sigmoid turns them into 0..=1 alpha.
fn sigmoid_mask(raw: &[f32]) -> Vec<f32> {
    raw.iter()
        .map(|v| 1.0 / (1.0 + (-v).exp()))
        .collect()
}

/// Composite one pixel: foreground colour, alpha, optional background.
fn composite_pixel(rgb: [u8; 3], alpha: f32, background: Option<[u8; 3]>) -> Rgba<u8> {
    match background {
        None => Rgba([rgb[0], rgb[1], rgb[2], (alpha * 255.0).round() as u8]),
        Some(bg) => {
            let mix = |fg: u8, bg: u8| {
                (fg as f32 * alpha + bg as f32 * (1.0 - alpha)).round() as u8
            };
            Rgba([mix(rgb[0], bg[0]), mix(rgb[1], bg[1]), mix(rgb[2], bg[2]), 255])
        }
    }
}

fn setup() -> i32 {
    let dest = model_path();
    if dest.exists() {
        match fs::read(&dest) {
            Ok(bytes) if bytes.len() as u64 == MODEL_BYTES && sha256_hex(&bytes) == MODEL_SHA256 => {
                println!("Model already installed and verified: {}", dest.display());
                return ensure_runtime();
            }
            _ => println!("Existing model file failed verification; downloading again."),
        }
    }
    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = dest.with_extension("onnx.part");
    println!("Downloading the Praxiteles model (183 MB, one time)...");
    let have_curl = Command::new("curl")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let fetched = if have_curl {
        Command::new("curl")
            .args(["-fL", "--retry", "5", "-C", "-", "--progress-bar", "-o"])
            .arg(&tmp)
            .arg(MODEL_URL)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    } else {
        Command::new("wget")
            .args(["-c", "-O"])
            .arg(&tmp)
            .arg(MODEL_URL)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };
    if !fetched {
        eprintln!("Download failed. Check your connection and run:  praxiteles setup");
        eprintln!("Support: amexsimoes@gmail.com");
        return 1;
    }
    match fs::read(&tmp) {
        Ok(bytes) if bytes.len() as u64 == MODEL_BYTES && sha256_hex(&bytes) == MODEL_SHA256 => {
            if fs::rename(&tmp, &dest).is_err() {
                eprintln!("Could not move the model into place: {}", dest.display());
                return 1;
            }
            println!("Done. Model verified: {}", dest.display());
            let code = ensure_runtime();
            if code == 0 {
                println!("Try:  praxiteles cutout your-photo.jpg");
            }
            code
        }
        Ok(bytes) => {
            let _ = fs::remove_file(&tmp);
            eprintln!(
                "Downloaded file failed checksum verification ({} bytes). Nothing was installed.",
                bytes.len()
            );
            1
        }
        Err(e) => {
            eprintln!("Could not read the downloaded model: {e}");
            1
        }
    }
}

fn ensure_runtime() -> i32 {
    let lib = runtime_lib_path();
    if lib.exists() {
        println!("Inference runtime already installed: {}", lib.display());
        return 0;
    }
    let Some(url) = runtime_archive_url() else {
        eprintln!("No prebuilt inference runtime is fetched automatically on this platform.");
        eprintln!("Install the ONNX Runtime {RUNTIME_VERSION} shared library and set PRAXITELES_RUNTIME_LIB to its path.");
        eprintln!("Support: amexsimoes@gmail.com");
        return 1;
    };
    if let Some(parent) = lib.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let archive = state_dir().join("lib").join("runtime.tgz");
    println!("Downloading the inference runtime (one time)...");
    let fetched = Command::new("curl")
        .args(["-fL", "--retry", "5", "--progress-bar", "-o"])
        .arg(&archive)
        .arg(&url)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !fetched {
        eprintln!("Runtime download failed from {url}");
        eprintln!("Support: amexsimoes@gmail.com");
        return 1;
    }
    let extract_dir = state_dir().join("lib").join("runtime-extract");
    let _ = fs::create_dir_all(&extract_dir);
    let extracted = Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(&extract_dir)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let _ = fs::remove_file(&archive);
    if !extracted {
        eprintln!("Could not extract the inference runtime archive.");
        return 1;
    }
    // Find libonnxruntime.* inside the extracted tree and move it into place.
    fn find_lib(dir: &Path, want: &str) -> Option<PathBuf> {
        for entry in fs::read_dir(dir).ok()?.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_lib(&path, want) {
                    return Some(found);
                }
            } else if path.file_name().map(|n| n == want).unwrap_or(false) {
                return Some(path);
            }
        }
        None
    }
    let want = lib.file_name().unwrap_or_default().to_string_lossy().to_string();
    match find_lib(&extract_dir, &want) {
        Some(found) => {
            let copied = fs::copy(&found, &lib).is_ok();
            let _ = fs::remove_dir_all(&extract_dir);
            if copied {
                println!("Inference runtime installed: {}", lib.display());
                0
            } else {
                eprintln!("Could not install the inference runtime to {}", lib.display());
                1
            }
        }
        None => {
            eprintln!("The runtime archive did not contain {want}.");
            1
        }
    }
}

/// Run the segmentation model on one image; returns the alpha mask at
/// the image's own resolution.
fn segment(session: &mut ort::session::Session, img: &DynamicImage) -> Result<GrayImage, String> {
    let (w, h) = img.dimensions();
    let resized = img
        .resize_exact(
            MODEL_INPUT,
            MODEL_INPUT,
            image::imageops::FilterType::Triangle,
        )
        .to_rgb8();
    const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
    const STD: [f32; 3] = [0.229, 0.224, 0.225];
    let plane = (MODEL_INPUT * MODEL_INPUT) as usize;
    let mut input = vec![0f32; plane * 3];
    for (i, px) in resized.pixels().enumerate() {
        for c in 0..3 {
            input[c * plane + i] = (px[c] as f32 / 255.0 - MEAN[c]) / STD[c];
        }
    }
    let tensor = ort::value::Tensor::from_array((
        [1usize, 3, MODEL_INPUT as usize, MODEL_INPUT as usize],
        input,
    ))
    .map_err(|e| format!("Could not build the model input: {e}"))?;
    let outputs = session
        .run(ort::inputs![tensor])
        .map_err(|e| format!("The model failed on this image: {e}"))?;
    let (_shape, raw) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| format!("Could not read the model output: {e}"))?;
    if raw.len() < plane {
        return Err(format!(
            "Unexpected model output size: {} values, expected at least {plane}",
            raw.len()
        ));
    }
    let alpha = sigmoid_mask(&raw[..plane]);
    let mask1024: GrayImage = ImageBuffer::from_fn(MODEL_INPUT, MODEL_INPUT, |x, y| {
        image::Luma([(alpha[(y * MODEL_INPUT + x) as usize] * 255.0).round() as u8])
    });
    Ok(DynamicImage::ImageLuma8(mask1024)
        .resize_exact(w, h, image::imageops::FilterType::Triangle)
        .to_luma8())
}

fn cutout_one(
    session: &mut ort::session::Session,
    file: &Path,
    dest: &Path,
    background: Option<[u8; 3]>,
    mask_dest: Option<&Path>,
    max_side: Option<u32>,
) -> Result<(), String> {
    let img = image::ImageReader::open(file)
        .map_err(|e| format!("Cannot open {}: {e}", file.display()))?
        .with_guessed_format()
        .map_err(|e| format!("Cannot read {}: {e}", file.display()))?
        .decode()
        .map_err(|e| format!("Cannot decode {}: {e}", file.display()))?;
    let mask = segment(session, &img)?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out: RgbaImage = ImageBuffer::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let px = rgba.get_pixel(x, y);
            let alpha = mask.get_pixel(x, y)[0] as f32 / 255.0;
            out.put_pixel(x, y, composite_pixel([px[0], px[1], px[2]], alpha, background));
        }
    }
    let mut final_img = DynamicImage::ImageRgba8(out);
    if let Some(limit) = max_side {
        let (fw, fh) = final_img.dimensions();
        if fw.max(fh) > limit {
            final_img = final_img.resize(limit, limit, image::imageops::FilterType::Triangle);
        }
    }
    final_img
        .save(dest)
        .map_err(|e| format!("Cannot write {}: {e}", dest.display()))?;
    if let Some(md) = mask_dest {
        mask.save(md)
            .map_err(|e| format!("Cannot write mask {}: {e}", md.display()))?;
    }
    Ok(())
}

fn collect_inputs(inputs: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for raw in inputs {
        let p = PathBuf::from(raw);
        if p.is_dir() {
            let mut entries: Vec<PathBuf> = fs::read_dir(&p)
                .map_err(|e| format!("Cannot read folder {raw}: {e}"))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|f| {
                    f.extension()
                        .and_then(|x| x.to_str())
                        .map(|x| IMAGE_EXTS.contains(&x.to_lowercase().as_str()))
                        .unwrap_or(false)
                })
                .collect();
            entries.sort();
            files.extend(entries);
        } else if p.exists() {
            files.push(p);
        } else {
            return Err(format!("No such file: {raw}"));
        }
    }
    Ok(files)
}

fn default_output(file: &Path, background: Option<[u8; 3]>) -> PathBuf {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let suffix = match background {
        None => "cutout",
        Some([255, 255, 255]) => "white",
        Some([0, 0, 0]) => "black",
        Some(_) => "bg",
    };
    file.with_file_name(format!("{stem}-{suffix}.png"))
}

fn usage() {
    println!(
        "Praxiteles {VERSION} — background remover, offline on your own machine

USAGE:
  praxiteles setup                    download + verify the model (183 MB, once)
  praxiteles cutout PHOTO.jpg         free demo: transparent PNG, 1024 px, 3/day
  praxiteles cutout PHOTO.jpg -o out.png
  praxiteles unlock CODE              unlock Pro (US$9/month)
  praxiteles status

PRO:
  praxiteles cutout photos/ --output-dir cutouts/     batch a whole folder
  praxiteles cutout product.jpg --background white    white/black/#RRGGBB
  praxiteles cutout portrait.png --mask               also save the alpha mask
  (Pro output is full resolution, with no daily limit.)

Input: png, jpg, webp, bmp, gif. Output: PNG.
Pro is US$9/month. Support: amexsimoes@gmail.com"
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    exit(run(&args));
}

fn run(args: &[String]) -> i32 {
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("-V") => {
            println!("praxiteles {VERSION}");
            0
        }
        Some("setup") => setup(),
        Some("unlock") => {
            let Some(code) = args.get(1) else {
                eprintln!("Usage: praxiteles unlock CODE");
                return 2;
            };
            match code_month(code) {
                None => {
                    eprintln!("That code is not recognised.");
                    2
                }
                Some(month) if month < this_month().as_str() => {
                    eprintln!("That code expired at the end of {month}.");
                    2
                }
                Some(month) => {
                    let _ = fs::write(
                        state_dir().join("pro.json"),
                        format!(
                            "{{\"month\":\"{month}\",\"code_sha256\":\"{}\"}}",
                            sha256_hex(code.trim().to_uppercase().as_bytes())
                        ),
                    );
                    println!("Praxiteles Pro unlocked through the end of {month}. Thank you.");
                    0
                }
            }
        }
        Some("status") => {
            let model = model_path();
            println!(
                "Model: {}",
                if model.exists() {
                    format!("installed ({})", model.display())
                } else {
                    "not installed — run: praxiteles setup".to_string()
                }
            );
            match pro_month() {
                Some(month) => println!("Pro: unlocked through the end of {month}."),
                None => {
                    println!(
                        "Free demo: {}/{FREE_IMAGES_PER_DAY} images used today. Pro is US$9/month (batch, full resolution, backgrounds, mask export, no daily limit).",
                        free_used_today()
                    );
                    println!("{}", upsell("Pro"));
                }
            }
            0
        }
        Some("cutout") => cutout(&args[1..]),
        _ => {
            usage();
            0
        }
    }
}

fn cutout(args: &[String]) -> i32 {
    let mut inputs: Vec<String> = Vec::new();
    let mut output: Option<String> = None;
    let mut output_dir: Option<String> = None;
    let mut background: Option<Option<[u8; 3]>> = None;
    let mut want_mask = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                output = args.get(i).cloned();
            }
            "--output-dir" => {
                i += 1;
                output_dir = args.get(i).cloned();
            }
            "--background" => {
                i += 1;
                match args.get(i).map(|s| parse_background(s)) {
                    Some(Ok(bg)) => background = Some(bg),
                    Some(Err(e)) => {
                        eprintln!("{e}");
                        return 2;
                    }
                    None => {
                        eprintln!("--background needs transparent, white, black or #RRGGBB");
                        return 2;
                    }
                }
            }
            "--mask" => want_mask = true,
            other => inputs.push(other.to_string()),
        }
        i += 1;
    }
    if inputs.is_empty() {
        eprintln!("Usage: praxiteles cutout PHOTO.jpg [-o out.png]");
        return 2;
    }
    let files = match collect_inputs(&inputs) {
        Ok(f) if !f.is_empty() => f,
        Ok(_) => {
            eprintln!("No images found (png, jpg, webp, bmp, gif).");
            return 2;
        }
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    let pro = is_pro();
    let bg = background.unwrap_or(None);
    if !pro {
        if files.len() > 1 || output_dir.is_some() {
            eprintln!("{}", upsell("Batch cutouts"));
            return 3;
        }
        if bg.is_some() {
            eprintln!("{}", upsell("Coloured backgrounds"));
            return 3;
        }
        if want_mask {
            eprintln!("{}", upsell("Mask export"));
            return 3;
        }
        if free_used_today() >= FREE_IMAGES_PER_DAY {
            eprintln!("Free demo limit reached: {FREE_IMAGES_PER_DAY} images a day.");
            eprintln!("{}", upsell("Unlimited cutouts"));
            return 3;
        }
    }

    let model = model_path();
    if !model.exists() {
        eprintln!("The model is not installed yet. Run:  praxiteles setup");
        eprintln!("(One-time 183 MB download, checksum-verified. After that Praxiteles works fully offline.)");
        return 1;
    }
    let lib = runtime_lib_path();
    let environment = if lib.exists() {
        match ort::init_from(&lib)
            .map_err(|e| e.to_string())
            .and_then(|b| b.with_name("praxiteles").build().map_err(|e| e.to_string()))
        {
            Ok(env) => env,
            Err(e) => {
                eprintln!("Could not load the inference runtime at {}: {e}", lib.display());
                eprintln!("Try re-running:  praxiteles setup");
                return 1;
            }
        }
    } else {
        eprintln!("The inference runtime is not installed yet. Run:  praxiteles setup");
        return 1;
    };
    // Cap threads and disable the memory pattern: the 1024x1024 model
    // is activation-heavy, and this keeps peak RAM down on small
    // machines at a modest speed cost. PRAXITELES_THREADS overrides.
    let threads = env::var("PRAXITELES_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n >= 1)
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get().min(4))
                .unwrap_or(2)
        });
    let session_result = ort::session::Session::builder(&environment)
        .map_err(|e| e.to_string())
        .and_then(|b| b.with_intra_threads(threads).map_err(|e| e.to_string()))
        .and_then(|b| b.with_memory_pattern(false).map_err(|e| e.to_string()))
        .and_then(|b| {
            b.with_config_entry("session.disable_prepacking", "1")
                .map_err(|e| e.to_string())
        })
        .and_then(|b| {
            b.with_config_entry("session.arena_extend_strategy", "1")
                .map_err(|e| e.to_string())
        })
        .and_then(|mut b| b.commit_from_file(&model).map_err(|e| e.to_string()));
    let mut session = match session_result {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Could not load the model at {}: {e}", model.display());
            eprintln!("Try re-running:  praxiteles setup");
            return 1;
        }
    };

    if let Some(dir) = &output_dir {
        let _ = fs::create_dir_all(dir);
    }
    for file in &files {
        let dest = if let Some(dir) = &output_dir {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            Path::new(dir).join(format!("{stem}-cutout.png"))
        } else if let Some(out) = &output {
            PathBuf::from(out)
        } else {
            default_output(file, bg)
        };
        let mask_dest = if want_mask {
            let stem = dest.file_stem().unwrap_or_default().to_string_lossy().to_string();
            Some(dest.with_file_name(format!("{stem}-mask.png")))
        } else {
            None
        };
        let max_side = if pro { None } else { Some(FREE_MAX_SIDE) };
        match cutout_one(&mut session, file, &dest, bg, mask_dest.as_deref(), max_side) {
            Ok(()) => {
                println!("{} -> {}", file.display(), dest.display());
                if let Some(md) = &mask_dest {
                    println!("mask -> {}", md.display());
                }
                if !pro {
                    record_free_image();
                }
            }
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn unknown_code_rejected() {
        assert!(code_month("PRAX-NOPE-NOPE-NOPE").is_none());
    }

    #[test]
    fn code_hashes_cover_2026_12_to_2028_12() {
        assert_eq!(CODE_HASHES.len(), 25);
        assert_eq!(CODE_HASHES[0].0, "2026-12");
        assert_eq!(CODE_HASHES[24].0, "2028-12");
        assert!(CODE_HASHES.iter().all(|(_, h)| h.len() == 64));
    }

    #[test]
    fn upsell_names_price_and_support() {
        let text = upsell("Batch cutouts");
        assert!(text.contains("US$9/month"));
        assert!(text.contains("amexsimoes@gmail.com"));
    }

    #[test]
    fn background_parsing() {
        assert_eq!(parse_background("transparent").unwrap(), None);
        assert_eq!(parse_background("white").unwrap(), Some([255, 255, 255]));
        assert_eq!(parse_background("#d4af37").unwrap(), Some([0xd4, 0xaf, 0x37]));
        assert!(parse_background("gold").is_err());
        assert!(parse_background("#xyz").is_err());
    }

    #[test]
    fn mask_sigmoid() {
        let out = sigmoid_mask(&[-20.0, 0.0, 20.0]);
        assert!(out[0] < 0.001);
        assert_eq!(out[1], 0.5);
        assert!(out[2] > 0.999);
        assert!(sigmoid_mask(&[]).is_empty());
    }

    #[test]
    fn compositing() {
        assert_eq!(composite_pixel([10, 20, 30], 0.5, None), Rgba([10, 20, 30, 128]));
        assert_eq!(
            composite_pixel([0, 0, 0], 0.0, Some([255, 255, 255])),
            Rgba([255, 255, 255, 255])
        );
        assert_eq!(
            composite_pixel([200, 100, 0], 1.0, Some([255, 255, 255])),
            Rgba([200, 100, 0, 255])
        );
    }

    #[test]
    fn default_output_names() {
        assert_eq!(
            default_output(Path::new("photo.jpg"), None),
            PathBuf::from("photo-cutout.png")
        );
        assert_eq!(
            default_output(Path::new("a/b.png"), Some([255, 255, 255])),
            PathBuf::from("a/b-white.png")
        );
    }
}
