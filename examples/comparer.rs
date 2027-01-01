//! Comparaison stricte de deux captures locales, sans tolérance ni redimensionnement.
use std::{fs::File, io::BufReader, process::ExitCode};
fn lire(path: &str) -> Result<(u32, u32, Vec<[u8; 4]>), String> {
    let mut dec = png::Decoder::new(BufReader::new(File::open(path).map_err(|e| e.to_string())?));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| e.to_string())?;
    let size = reader
        .output_buffer_size()
        .filter(|n| *n <= 128 * 1024 * 1024)
        .ok_or("Dimensions excessives")?;
    let mut buf = vec![0; size];
    let frame = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let bytes = &buf[..frame.buffer_size()];
    let pixels = match frame.color_type {
        png::ColorType::Rgb => bytes
            .chunks_exact(3)
            .map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::Rgba => bytes
            .chunks_exact(4)
            .map(|p| [p[0], p[1], p[2], p[3]])
            .collect(),
        _ => return Err("Image RVB ou RVBA attendue".into()),
    };
    Ok((frame.width, frame.height, pixels))
}
fn comparer() -> Result<ExitCode, String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [base, essai] = args.as_slice() else {
        return Err("Utilisation · comparer reference.png essai.png".into());
    };
    let (w, h, a) = lire(base)?;
    let (x, y, b) = lire(essai)?;
    if (w, h) != (x, y) {
        return Err(format!("Dimensions différentes · {w} × {h} et {x} × {y}"));
    }
    let mut diff = 0;
    let mut zone = [w, h, 0, 0];
    for (i, (a, b)) in a.iter().zip(&b).enumerate() {
        if a != b {
            let (x, y) = (i as u32 % w, i as u32 / w);
            diff += 1;
            zone[0] = zone[0].min(x);
            zone[1] = zone[1].min(y);
            zone[2] = zone[2].max(x);
            zone[3] = zone[3].max(y);
        }
    }
    let zone = if diff == 0 {
        "null".to_owned()
    } else {
        format!("{zone:?}")
    };
    println!(
        "{{\"width\":{w},\"height\":{h},\"pixels\":{},\"different\":{diff},\"bounds\":{zone}}}",
        a.len()
    );
    Ok(ExitCode::from(u8::from(diff > 0)))
}
fn main() -> ExitCode {
    comparer().unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })
}
