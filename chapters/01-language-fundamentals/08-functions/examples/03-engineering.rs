// Functions classify a record size, sum a batch, and report remaining
// capacity for a named job.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Change `fn bump(mut processed: u32)` to `fn bump(processed: u32)` and
// compile again. The compiler reports E0384: cannot assign to immutable
// argument `processed`.

const MAX_RECORD_BYTES: u32 = 200;
const MAX_RECORDS: u32 = 10_000;
const RECORD_SIZES: [u32; 4] = [128, 256, 64, 512];

fn job_len(name: &str) -> usize {
    name.len()
}

fn accepted_size(size: u32) -> bool {
    size <= MAX_RECORD_BYTES
}

fn sum_accepted(sizes: &[u32]) -> u32 {
    let mut total = 0;
    for size in sizes {
        if accepted_size(*size) {
            total += size;
        }
    }
    total
}

fn remaining(processed: u32, limit: u32) -> u32 {
    if processed >= limit {
        return 0;
    }
    limit - processed
}

fn bump(mut processed: u32) -> u32 {
    processed += 1;
    processed
}

fn main() {
    let job_name = "daily-load";
    let processed = 2u32;
    let accepted_bytes = sum_accepted(&RECORD_SIZES);
    let left = remaining(processed, MAX_RECORDS);
    let next = bump(processed);

    println!("job {job_name}");
    println!("job len = {}", job_len(job_name));
    println!("accepted bytes = {accepted_bytes}");
    println!("processed = {processed}");
    println!("remaining = {left}");
    println!("next = {next}");
    println!("first oversized = {}", !accepted_size(RECORD_SIZES[1]));
}
