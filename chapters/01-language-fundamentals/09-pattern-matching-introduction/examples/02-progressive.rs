// Tuple and array destructuring, `match` on `Option` and slices, range and
// `@` patterns, and a `for` tuple pattern, with the types and control flow
// from 01.04 through 01.08.
//
// Compile and run:
//   rustc 02-progressive.rs
//   .\02-progressive.exe      # Windows
//   ./02-progressive          # Linux and macOS
//
// Remove the `None =>` arm from the `Option` match and compile again. The
// compiler reports E0004: the `match` is not exhaustive.

fn split_count(total: u32, size: u32) -> (u32, u32) {
    (total / size, total % size)
}

fn describe(counts: &[u32]) -> &'static str {
    match counts {
        [] => "empty",
        [_only] => "one",
        [first, rest @ ..] => {
            println!("slice first = {first}");
            println!("slice rest = {}", rest.len());
            "many"
        }
    }
}

fn main() {
    let record = (42u32, true);
    let (count, ready) = record;
    println!("count = {count}");
    println!("ready = {ready}");

    let counts = [10, 20, 30];
    let [first, second, third] = counts;
    println!("array = {first} {second} {third}");

    let [head, rest @ ..] = counts;
    println!("head = {head}");
    println!("rest len = {}", rest.len());

    let (batches, leftover) = split_count(250, 100);
    println!("batches = {batches}");
    println!("leftover = {leftover}");

    println!("shape = {}", describe(&counts));
    println!("empty = {}", describe(&[]));

    match counts.get(1).copied() {
        Some(value) => println!("found = {value}"),
        None => println!("missing"),
    }

    let label = match count {
        0 => "empty",
        1 | 2 => "small",
        n @ 3..=99 => {
            println!("batch size = {n}");
            "batch"
        }
        _ => "large",
    };
    println!("label = {label}");

    for (index, value) in counts.iter().enumerate() {
        println!("{index} = {value}");
    }
}
