// Compile-time limits for a small record-count check. Constants name the
// batch size. A static names the process-wide ceiling.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Delete `: u32` from `RECORDS_PER_BATCH` and compile again. A constant
// requires an explicit type.

const RECORDS_PER_BATCH: u32 = 100;
static MAX_RECORDS: u32 = 10_000;

fn main() {
    let job_name = "daily-load";
    let mut processed = 0;

    processed = processed + RECORDS_PER_BATCH;
    processed = processed + RECORDS_PER_BATCH;

    let remaining = MAX_RECORDS - processed;

    println!("job {job_name}");
    println!("batch size = {RECORDS_PER_BATCH}");
    println!("processed = {processed}");
    println!("limit = {MAX_RECORDS}");
    println!("remaining = {remaining}");

    // The constant is in scope for the whole block, including above its
    // declaration later in this function.
    println!("report width = {REPORT_WIDTH}");
    const REPORT_WIDTH: u32 = 5;
}
