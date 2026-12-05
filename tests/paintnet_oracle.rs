//! Optional cross-check against a reference flattening of a real Paint.NET file.
//!
//! Set BW_PDN to a .pdn and BW_RAW to a raw RGBA dump of the same canvas produced
//! by another reader (pypdn's `Image.flatten()`), then run:
//!
//! ```sh
//! BW_PDN=file.pdn BW_RAW=file-pypdn.rgba cargo test --test paintnet_oracle -- --nocapture
//! ```
//!
//! Without those variables the test is a no-op, so the repository needs no
//! third-party artwork.

use brushworks::blend;
use brushworks::formats;

#[test]
fn flatten_matches_reference() {
    let (Ok(pdn_path), Ok(raw_path)) = (
        std::env::var("BW_PDN"),
        std::env::var("BW_RAW"),
    ) else {
        eprintln!("skipping: set BW_PDN and BW_RAW to compare against a reference flatten");
        return;
    };

    let loaded = formats::load(std::path::Path::new(&pdn_path)).expect("project loads");
    let ours = blend::composite(&loaded.stack);
    let reference = std::fs::read(&raw_path).expect("reference raw pixels");
    assert_eq!(
        ours.len(),
        reference.len(),
        "reference must be the same canvas size"
    );

    let mut total = 0f64;
    let mut counted = 0usize;
    let mut max = 0i32;
    for (a, b) in ours.chunks_exact(4).zip(reference.chunks_exact(4)) {
        let alpha = a[3] as f64 / 255.0;
        for c in 0..3 {
            // Compare premultiplied so a transparent pixel's colour does not count.
            let lhs = a[c] as f64 * alpha;
            let rhs = b[c] as f64 * alpha;
            let diff = (lhs - rhs).abs();
            total += diff;
            counted += 1;
            max = max.max(diff.round() as i32);
        }
    }
    let mean = total / counted.max(1) as f64;
    println!("mean channel difference {mean:.3}, max {max}");
    for (i, (a, b)) in ours
        .chunks_exact(4)
        .zip(reference.chunks_exact(4))
        .take(4)
        .enumerate()
    {
        println!("  px {i}: ours {a:?} reference {b:?}");
    }
    assert!(mean < 2.0, "mean channel difference is {mean:.3}");
    assert!(max <= 12, "worst channel difference is {max}");
}
