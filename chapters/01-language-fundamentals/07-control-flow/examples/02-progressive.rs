// `if`, `loop`, `while`, `for`, `match`, and `if let`, with the types from
// 01.03 through 01.06.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Remove the `_ => "many"` arm from the `match` and compile again. The
// compiler reports E0004: the `match` is not exhaustive.

fn main() {
    let records: u32 = 42;
    let ready = records == 42;
    let status = if ready { "ready" } else { "wait" };
    println!("status = {status}");

    let mut remaining = 3;
    while remaining != 0 {
        remaining -= 1;
    }
    println!("remaining = {remaining}");

    let counts = [10, 20, 30];
    let mut sum = 0;
    for count in counts {
        sum += count;
    }
    println!("sum = {sum}");

    let mut seen = 0;
    for n in 1..4 {
        if n == 2 {
            continue;
        }
        seen += n;
    }
    println!("seen = {seen}");

    let mut counter = 0;
    let doubled = loop {
        counter += 1;
        if counter == 3 {
            break counter * 2;
        }
    };
    println!("doubled = {doubled}");

    let label = match records {
        0 => "empty",
        1 => "one",
        _ => "many",
    };
    println!("label = {label}");

    let found = counts.get(1);
    if let Some(value) = found {
        println!("found = {value}");
    } else {
        println!("missing");
    }

    let Some(first) = counts.get(0) else {
        return;
    };
    println!("first = {first}");
}
