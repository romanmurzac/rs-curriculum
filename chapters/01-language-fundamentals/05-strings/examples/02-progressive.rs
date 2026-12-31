// UTF-8 length, string slices, raw strings, and byte strings, with the
// primitives, tuples, and ranges from 01.03 and 01.04.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Replace `&cyrillic[0..4]` with `&cyrillic[0..1]` and run again. Byte index
// `1` sits inside the first letter, so the slice panics. `get` returns `None`
// for that range.

fn main() {
    let greeting: &str = "Hola";
    let records: u32 = 42;
    let labeled = (greeting, records);
    println!("labeled = {labeled:?}");

    let cyrillic = "Здравствуйте";
    println!("byte len = {}", cyrillic.len());
    println!("char count = {}", cyrillic.chars().count());
    println!("first char = {:?}", cyrillic.chars().nth(0));
    println!("first byte = {:?}", cyrillic.bytes().nth(0));

    let prefix = &cyrillic[0..4];
    println!("prefix = {prefix}");
    println!("get 0..4 = {:?}", cyrillic.get(0..4));
    println!("get 0..1 = {:?}", cyrillic.get(0..1));

    let quoted = r#"say "hi""#;
    let raw_escape = r"\n stays literal";
    println!("quoted = {quoted}");
    println!("raw escape = {raw_escape}");

    let bytes: &[u8; 5] = b"hello";
    println!("bytes = {bytes:?}");
    println!("from utf8 = {:?}", str::from_utf8(bytes));

    let r#match = 3;
    println!("raw identifier = {}", r#match);
    println!("raw identifier keyword print = {match}");
}
