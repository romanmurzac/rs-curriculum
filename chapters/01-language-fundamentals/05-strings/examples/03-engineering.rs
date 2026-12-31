// A record label is trimmed, a prefix is viewed as `&str`, and a byte buffer
// is checked with `from_utf8`.
//
// Compile and run:
//   rustc 03-engineering.rs
//   .\03-engineering.exe      # Windows
//   ./03-engineering          # Linux and macOS
//
// Replace the `invalid` setup with
// `let invalid: [u8; 2] = [0xff, 0xfe];` and compile again. The conversion
// still returns `Err`. The compiler also warns `invalid_from_utf8`, because
// that literal is known to be invalid UTF-8.

const DEFAULT_LABEL: &str = "  daily-load  ";

fn main() {
    let label = DEFAULT_LABEL.trim();
    let prefix = &label[0..5];

    let mut status = String::from(label);
    status.push_str(":ready");

    let payload: [u8; 7] = *b"records";
    let mut invalid = [0u8; 2];
    invalid[0] = 0xff;
    invalid[1] = 0xfe;
    let text = str::from_utf8(&payload);

    println!("label = {label}");
    println!("prefix = {prefix}");
    println!("status = {status}");
    println!("starts with daily = {}", label.starts_with("daily"));
    println!("payload bytes = {}", payload.len());
    println!("payload text = {text:?}");
    println!("invalid bytes = {:?}", str::from_utf8(&invalid));
}
