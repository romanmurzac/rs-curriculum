// A batch of record sizes is walked with `for`. Oversized records are
// skipped. The walk stops at a limit. A missing index is reported with
// `if let`.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Change `break;` inside the `for` loop to `break accepted;` and compile
// again. The compiler reports E0571: `for` cannot `break` with a value.
// Only `loop` returns a value from `break`.

const MAX_RECORD_BYTES: u32 = 200;
const ACCEPT_LIMIT: u32 = 2;
const RECORD_SIZES: [u32; 4] = [128, 256, 64, 512];

fn main() {
    let job_name = "daily-load";
    let mut accepted = 0u32;
    let mut total_bytes = 0u32;
    let mut skipped = 0u32;

    for size in RECORD_SIZES {
        if size > MAX_RECORD_BYTES {
            skipped += 1;
            continue;
        }

        accepted += 1;
        total_bytes += size;

        if accepted == ACCEPT_LIMIT {
            break;
        }
    }

    let status = match accepted {
        0 => "empty",
        1 => "one",
        _ => "batch",
    };

    println!("job {job_name}");
    println!("accepted = {accepted}");
    println!("skipped = {skipped}");
    println!("total bytes = {total_bytes}");
    println!("status = {status}");

    if let Some(size) = RECORD_SIZES.get(9) {
        println!("size at 9 = {size}");
    } else {
        println!("size at 9 = missing");
    }
}
