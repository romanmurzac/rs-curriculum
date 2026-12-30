// Record counts and byte sizes converted with `as`, `From`, and `TryFrom`.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Change `u8::try_from(record_bytes)` to `record_bytes as u8` and compile
// again. The cast truncates. `TryFrom` reports that 300 does not fit in `u8`.

fn main() {
    let records: u32 = 42;
    let record_bytes: u32 = 300;

    // Widening a `u32` count to `u64` preserves the value.
    let records_wide = u64::from(records);

    // `usize` is the length type. The conversion is explicit.
    let record_len = records as usize;

    // A narrowing conversion that must fit uses `TryFrom`.
    let byte_width = u8::try_from(record_bytes);

    // `as` always produces a value. This truncates 300 to 44.
    let truncated = record_bytes as u8;

    println!("records = {records}");
    println!("records as u64 = {records_wide}");
    println!("records as usize = {record_len}");
    println!("byte width = {byte_width:?}");
    println!("truncated byte = {truncated}");
}
