// A processed-record count is updated, remaining capacity is tested, and
// status flags are combined with bitwise operators.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Change `processed += RECORDS_PER_BATCH` to `processed++` and compile again.
// Rust has no `++` operator. Increment with `+= 1`.

const RECORDS_PER_BATCH: u32 = 100;
const MAX_RECORDS: u32 = 10_000;
const FLAG_READY: u8 = 0b0001;
const FLAG_FLUSH: u8 = 0b0010;

fn main() {
    let job_name = "daily-load";
    let mut processed = 0u32;
    processed += RECORDS_PER_BATCH;
    processed += RECORDS_PER_BATCH;

    let remaining = MAX_RECORDS - processed;
    let batches = processed / RECORDS_PER_BATCH;
    let leftover = processed % RECORDS_PER_BATCH;
    let full_batches = leftover == 0;
    let can_continue = remaining >= RECORDS_PER_BATCH && processed < MAX_RECORDS;

    let mut flags = FLAG_READY;
    flags |= FLAG_FLUSH;
    let ready = (flags & FLAG_READY) != 0;
    let flush = (flags & FLAG_FLUSH) != 0;

    println!("job {job_name}");
    println!("processed = {processed}");
    println!("remaining = {remaining}");
    println!("batches = {batches}");
    println!("full batches = {full_batches}");
    println!("can continue = {can_continue}");
    println!("flags = {flags:04b}");
    println!("ready = {ready}");
    println!("flush = {flush}");
}
