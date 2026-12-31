// Sibling modules, a private helper, `use`, and `HashMap`, with the types,
// collections, and module paths from 01.04 through 01.11.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Change `println!("accepted 128 = {}", accepted(128));` to
// `println!("accepted 128 = {}", batch::accepted_size(128));` and compile
// again. The compiler reports E0603: function `accepted_size` is private.

use std::collections::{HashMap, HashSet};

const MAX_RECORD_BYTES: u32 = 200;

mod job {
    pub fn name() -> &'static str {
        "daily-load"
    }
}

mod batch {
    use crate::MAX_RECORD_BYTES;

    fn accepted_size(size: u32) -> bool {
        size > 0 && size <= MAX_RECORD_BYTES
    }

    pub fn accepted(size: u32) -> bool {
        accepted_size(size)
    }

    pub fn show_job() {
        println!("sibling job = {}", crate::job::name());
    }
}

use crate::batch::{accepted, show_job};
use crate::job::name as job_name;

fn classify(records: u32) -> &'static str {
    if records == 0 {
        return "empty";
    }
    "many"
}

fn main() {
    let records = 2u32;
    let sizes = [128u32, 256, 64];
    let mut counts = vec![10, 20];
    counts.push(30);

    let mut scores = HashMap::new();
    scores.insert(job_name(), counts.len());

    let mut seen = HashSet::new();
    seen.insert(job_name());

    show_job();
    println!("job = {}", job_name());
    println!("label = {}", classify(records));
    println!("first size = {}", sizes[0]);
    println!("accepted 128 = {}", accepted(128));
    println!("accepted 256 = {}", accepted(256));
    println!("batch len = {}", counts.len());
    println!("processed = {:?}", scores.get(job_name()).copied());
    println!("seen = {}", seen.contains(job_name()));
}
