// Expressions, a trailing block value, and formatted printing.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Change `left + right` to `left + right;` and compile again. The block then
// produces `()`, and the `let` binding no longer receives an integer.

fn main() {
    // `2`, `3`, and `left + right` are expressions. The block returns the
    // trailing expression because that line has no semicolon.
    let total = {
        let left = 2;
        let right = 3;
        left + right
    };

    println!("total = {total}");
    println!("total = {}", total);
    println!("{:>5}", total);
    println!("hex = {total:x}");

    // `format!` uses the same format language and returns the text.
    let line = format!("ready: {total}");
    println!("{line}");
}
