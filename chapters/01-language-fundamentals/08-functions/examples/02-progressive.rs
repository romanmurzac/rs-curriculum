// Parameters, return values, early returns, `&str`, slices, and tuples, with
// the types and control flow from 01.03 through 01.07.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Change `split_count(250, 100)` to `split_count(250)` and compile again. The
// compiler reports E0061: the function takes 2 arguments, and 1 was supplied.

fn classify(records: u32) -> &'static str {
    if records == 0 {
        return "empty";
    }
    if records == 1 {
        return "one";
    }
    "many"
}

fn label_len(label: &str) -> usize {
    label.len()
}

fn sum(counts: &[u32]) -> u32 {
    let mut total = 0;
    for count in counts {
        total += count;
    }
    total
}

fn split_count(total: u32, size: u32) -> (u32, u32) {
    (total / size, total % size)
}

fn first(counts: &[u32]) -> Option<u32> {
    counts.get(0).copied()
}

fn main() {
    let records: u32 = 42;
    println!("label = {}", classify(records));
    println!("empty = {}", classify(0));

    let owned = String::from("daily-load");
    println!("literal len = {}", label_len("daily-load"));
    println!("owned len = {}", label_len(&owned));
    println!("owned = {owned}");

    let counts = [10, 20, 30];
    println!("sum = {}", sum(&counts));
    println!("first = {:?}", first(&counts));
    println!("missing = {:?}", first(&[]));
    println!("counts[0] = {}", counts[0]);

    let pair = split_count(250, 100);
    println!("batches = {}", pair.0);
    println!("leftover = {}", pair.1);

    let ready = records == 42;
    let status = if ready { classify(records) } else { "wait" };
    println!("status = {status}");
}
