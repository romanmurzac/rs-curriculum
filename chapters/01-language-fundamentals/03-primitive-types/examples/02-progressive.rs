// Primitive types with the bindings and printing from 01.01 and 01.02.
// Wrapping, saturating, and checked arithmetic choose an overflow policy.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Replace `count.wrapping_add(1)` with `count + 1`, then run a debug build
// and a release build. Debug panics. Release wraps to 0.

fn main() {
    let records: u32 = 42;
    let ready = true;
    println!("records = {records}");
    println!("ready = {ready}");

    let mut count = 255u8;
    println!("count = {count}");

    let wrapped = count.wrapping_add(1);
    let saturated = count.saturating_add(1);
    let checked = count.checked_add(1);
    let (overflow_value, overflowed) = count.overflowing_add(1);

    println!("wrapped = {wrapped}");
    println!("saturated = {saturated}");
    println!("checked = {checked:?}");
    println!("overflowing = ({overflow_value}, {overflowed})");

    count = wrapped;
    println!("count = {count}");
}
