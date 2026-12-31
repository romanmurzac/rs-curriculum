// A fixed batch of record sizes viewed as a slice, with a window selected by
// range syntax.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Change `&record_sizes[1..3]` to `&record_sizes[1..=4]` and run again. The
// inclusive end `4` is past a batch of length 4, so the slice panics.

const RECORDS_PER_BATCH: usize = 4;

fn main() {
    let record_sizes: [u32; RECORDS_PER_BATCH] = [128, 256, 64, 512];
    let batch: &[u32] = &record_sizes[..];
    let window: &[u32] = &record_sizes[1..3];

    println!("batch len = {}", batch.len());
    println!("batch = {batch:?}");
    println!("first size = {:?}", batch.first());
    println!("window = {window:?}");
    println!("window len = {}", window.len());
    println!("size at 2 = {:?}", batch.get(2));
    println!("size at 4 = {:?}", batch.get(4));
}
