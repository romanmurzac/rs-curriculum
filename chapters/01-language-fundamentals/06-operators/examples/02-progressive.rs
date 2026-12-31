// Arithmetic, remainder, comparison, logical and bitwise operators, and
// compound assignment, with the types from 01.03, 01.04, and 01.05.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Replace `false &&` with `false &` and run again. `&` evaluates the right
// operand, so `seen` becomes `1`. `&&` skips that operand.

fn main() {
    let records: u32 = 42;
    let truncated = 5 / 2;
    let fraction = 5.0 / 2.0;
    let remainder = 43 % 5;
    println!("truncated = {truncated}");
    println!("fraction = {fraction}");
    println!("remainder = {remainder}");

    let ready = true;
    let complete = records == 42;
    let accepted = ready && complete;
    println!("accepted = {accepted}");

    let mut seen = 0;
    let skipped = false && {
        seen = 1;
        true
    };
    println!("skipped = {skipped}");
    println!("seen = {seen}");

    let flags = 0b1010u32;
    let mask = 0b1100u32;
    println!("and = {:04b}", flags & mask);
    println!("or = {:04b}", flags | mask);
    println!("xor = {:04b}", flags ^ mask);
    println!("shifted = {}", 1u32 << 3);

    let labeled = ("daily-load", records);
    println!("labeled = {labeled:?}");
    println!("same label = {}", labeled.0 == "daily-load");

    let mut processed = 40u32;
    processed += 2;
    println!("processed = {processed}");

    let status = String::from(labeled.0) + ":ready";
    println!("status = {status}");
}
