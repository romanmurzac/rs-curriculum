// User-facing Display output stays on stdout. Debug diagnostics go to stderr.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Redirect the streams to see the split:
//   .\03-engineering.exe > out.txt
//   .\03-engineering.exe 2> err.txt

#[derive(Debug)]
struct Job {
    name: &'static str,
    records: u32,
}

fn main() {
    let job = Job {
        name: "daily-load",
        records: 42,
    };

    // `{}` asks for Display. Strings and integers implement it.
    println!("job {} processed {} records", job.name, job.records);

    // `Job` does not implement Display. `{:?}` and `{:#?}` use Debug.
    eprintln!("debug: {job:?}");
    eprintln!("pretty debug: {job:#?}");

    // `dbg!` writes file, line, and Debug value to stderr, then returns the value.
    let doubled = dbg!(job.records * 2);
    println!("doubled record count: {doubled}");
}
