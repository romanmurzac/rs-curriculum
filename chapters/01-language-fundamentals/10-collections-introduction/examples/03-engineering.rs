// A batch of record sizes is collected in a `Vec`. Job counts are stored
// in a `HashMap`. Seen job names are recorded in a `HashSet`.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Change `println!("size at 9 = {:?}", batch.get(9).copied());` to
// `println!("size at 9 = {}", batch[9]);` and run again. The program
// panics: the index is out of bounds.

use std::collections::HashMap;
use std::collections::HashSet;

const MAX_RECORD_BYTES: u32 = 200;
const RECORD_SIZES: [u32; 4] = [128, 256, 64, 512];

fn accepted_size(size: u32) -> bool {
    size > 0 && size <= MAX_RECORD_BYTES
}

fn main() {
    let job_name = "daily-load";
    let mut batch = Vec::new();
    let mut skipped = 0u32;

    for size in RECORD_SIZES {
        if accepted_size(size) {
            batch.push(size);
        } else {
            skipped += 1;
        }
    }

    let mut total_bytes = 0u32;
    for size in &batch {
        total_bytes += size;
    }

    let mut counts = HashMap::new();
    let processed = counts.entry(job_name).or_insert(0);
    *processed += batch.len() as u32;

    let mut seen = HashSet::new();
    let first_seen = seen.insert(job_name);
    let second_seen = seen.insert(job_name);

    println!("job {job_name}");
    println!("accepted = {}", batch.len());
    println!("skipped = {skipped}");
    println!("total bytes = {total_bytes}");
    println!("processed = {:?}", counts.get(job_name).copied());
    println!("first seen = {first_seen}");
    println!("second seen = {second_seen}");
    println!("seen count = {}", seen.len());
    println!("size at 9 = {:?}", batch.get(9).copied());
}
