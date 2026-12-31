// Tuples, arrays, slices, and ranges with the primitives and bindings from
// 01.02 and 01.03.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Replace `counts.get(3)` with `counts[3]` and compile again. Index `3` is
// outside an array of length 3, so `unconditional_panic` rejects the program.
// `get` returns `None` for that index.

fn main() {
    let record: (u32, f64, bool) = (42, 2.5, true);
    println!("id = {}", record.0);
    println!("ratio = {}", record.1);
    println!("ready = {}", record.2);

    let mut counts: [u32; 3] = [10, 20, 30];
    counts[1] = 25;
    println!("counts = {counts:?}");
    println!("len = {}", counts.len());

    let half_open = 1..3;
    let inclusive = 1..=2;
    println!("half-open = {half_open:?}");
    println!("inclusive = {inclusive:?}");
    println!("half-open start = {}", half_open.start);
    println!("half-open end = {}", half_open.end);
    println!("inclusive start = {}", inclusive.start());
    println!("inclusive end = {}", inclusive.end());

    let middle = &counts[1..3];
    println!("middle = {middle:?}");
    println!("middle len = {}", middle.len());

    println!("get 1 = {:?}", counts.get(1));
    println!("get 3 = {:?}", counts.get(3));
}
