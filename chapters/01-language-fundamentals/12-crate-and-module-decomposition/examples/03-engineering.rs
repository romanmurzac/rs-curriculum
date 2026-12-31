// Job naming, batch acceptance, and reporting live in separate modules.
// `main` starts the process and prints the public results.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Remove `pub` from `pub fn name` in `mod job` and compile again. The
// compiler reports E0603: function `name` is private.

use std::collections::{HashMap, HashSet};

const MAX_RECORD_BYTES: u32 = 200;
const RECORD_SIZES: [u32; 4] = [128, 256, 64, 512];

mod job {
    pub fn name() -> &'static str {
        "daily-load"
    }

    pub fn len() -> usize {
        name().len()
    }
}

mod batch {
    use crate::MAX_RECORD_BYTES;

    fn accepted_size(size: u32) -> bool {
        size > 0 && size <= MAX_RECORD_BYTES
    }

    pub fn accepted(sizes: &[u32]) -> Vec<u32> {
        let mut batch = Vec::new();
        for size in sizes {
            if accepted_size(*size) {
                batch.push(*size);
            }
        }
        batch
    }

    pub fn skipped(sizes: &[u32]) -> u32 {
        let mut skipped = 0u32;
        for size in sizes {
            if !accepted_size(*size) {
                skipped += 1;
            }
        }
        skipped
    }

    pub fn total_bytes(sizes: &[u32]) -> u32 {
        let mut total = 0u32;
        for size in sizes {
            total += size;
        }
        total
    }
}

mod report {
    pub fn summary(job_name: &str, accepted: usize, skipped: u32, bytes: u32) {
        println!("job {job_name}");
        println!("accepted = {accepted}");
        println!("skipped = {skipped}");
        println!("total bytes = {bytes}");
    }
}

use crate::batch::{accepted, skipped, total_bytes};
use crate::job::{len as job_len, name as job_name};
use crate::report::summary;

fn main() {
    let batch = accepted(&RECORD_SIZES);
    let skipped_count = skipped(&RECORD_SIZES);
    let bytes = total_bytes(&batch);

    let mut counts = HashMap::new();
    let processed = counts.entry(job_name()).or_insert(0);
    *processed += batch.len() as u32;

    let mut seen = HashSet::new();
    let first_seen = seen.insert(job_name());
    let second_seen = seen.insert(job_name());

    summary(job_name(), batch.len(), skipped_count, bytes);
    println!("job len = {}", job_len());
    println!("processed = {:?}", counts.get(job_name()).copied());
    println!("first seen = {first_seen}");
    println!("second seen = {second_seen}");
    println!("seen count = {}", seen.len());
    println!("size at 9 = {:?}", batch.get(9).copied());
}
