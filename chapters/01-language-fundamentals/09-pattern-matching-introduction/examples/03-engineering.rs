// A job record is classified with tuple and string patterns. A batch of
// sizes is walked with a `for` tuple pattern. A missing size is reported
// from `get`.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Replace the `if let Some(size) = RECORD_SIZES.get(9)` block with
// `let Some(size) = RECORD_SIZES.get(9);` and compile again. The compiler
// reports E0005: the pattern `None` is not covered.

const MAX_RECORD_BYTES: u32 = 200;
const RECORD_SIZES: [u32; 4] = [128, 256, 64, 512];

fn job_status(name: &str, ready: bool) -> &'static str {
    match (name, ready) {
        ("", _) => "unnamed",
        (_, false) => "stopped",
        ("daily-load", true) => "ready",
        (_other, true) => "named",
    }
}

fn size_label(size: u32) -> &'static str {
    match size {
        0 => "empty",
        1..=MAX_RECORD_BYTES => "accepted",
        _ => "oversized",
    }
}

fn main() {
    let job = ("daily-load", 2u32, true);
    let (name, processed, ready) = job;
    let owned = String::from(name);

    println!("job {}", owned.as_str());
    println!("processed = {processed}");
    println!("status = {}", job_status(owned.as_str(), ready));

    let mut accepted = 0u32;
    let mut skipped = 0u32;

    for (index, size) in RECORD_SIZES.iter().enumerate() {
        let label = size_label(*size);
        println!("slot {index} = {size} ({label})");
        match label {
            "accepted" => accepted += 1,
            _ => skipped += 1,
        }
    }

    println!("accepted = {accepted}");
    println!("skipped = {skipped}");

    match RECORD_SIZES[0] {
        n @ 1..=MAX_RECORD_BYTES => println!("first accepted size = {n}"),
        _ => println!("first size is not accepted"),
    }

    if let Some(size) = RECORD_SIZES.get(9) {
        println!("size at 9 = {size}");
    } else {
        println!("size at 9 = missing");
    }
}
