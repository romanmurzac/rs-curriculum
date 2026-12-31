// `Vec` push, `get`, and `for`, with `HashMap` insert and `get`, `HashSet`
// membership, and the types and control flow from 01.04 through 01.09.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Comment out `use std::collections::HashMap;` and compile again. The
// compiler reports E0433: `HashMap` is not in scope.

use std::collections::HashMap;
use std::collections::HashSet;

fn sum(counts: &[u32]) -> u32 {
    let mut total = 0;
    for count in counts {
        total += count;
    }
    total
}

fn main() {
    let mut counts = vec![10, 20];
    counts.push(30);

    println!("len = {}", counts.len());
    println!("sum = {}", sum(&counts));
    println!("second = {:?}", counts.get(1).copied());
    println!("missing = {:?}", counts.get(9).copied());

    for (index, value) in counts.iter().enumerate() {
        println!("{index} = {value}");
    }

    let mut scores = HashMap::new();
    scores.insert("daily-load", 2);
    scores.insert("replay", 1);
    println!("daily-load = {:?}", scores.get("daily-load").copied());
    println!("jobs = {}", scores.len());
    println!("missing job = {}", scores.contains_key("archive"));

    let mut seen = HashSet::new();
    println!("first insert = {}", seen.insert("daily-load"));
    println!("second insert = {}", seen.insert("daily-load"));
    println!("seen daily-load = {}", seen.contains("daily-load"));
    println!("seen count = {}", seen.len());
}
