// Nested modules, `crate` and `super` paths, `use`, and `HashMap`, with the
// types, collections, and control flow from 01.04 through 01.10.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Comment out `use std::collections::{HashMap, HashSet};` and compile again.
// The compiler reports E0433: `HashMap` is not in scope.

use std::collections::{HashMap, HashSet};

mod job {
    pub mod load {
        pub fn name() -> &'static str {
            "daily-load"
        }
    }

    pub fn show() -> &'static str {
        self::load::name()
    }
}

fn label() -> &'static str {
    "root"
}

mod inner {
    pub fn show() -> &'static str {
        super::label()
    }
}

use crate::job::load::name as job_name;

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

    println!("job = {}", job_name());
    println!("crate path = {}", crate::job::load::name());
    println!("relative = {}", job::show());
    println!("super = {}", inner::show());
    println!("label = {}", classify(records));
    println!("first size = {}", sizes[0]);
    println!("batch len = {}", counts.len());
    println!("processed = {:?}", scores.get(job_name()).copied());
    println!("seen = {}", seen.contains(job_name()));
}
