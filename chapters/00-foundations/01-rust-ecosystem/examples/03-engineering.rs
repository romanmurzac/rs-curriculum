// A small command-line shape: required input, a usage line, and a failing exit
// when that input is missing. Later project tools follow the same outer form.
//
// Compile and run after the toolchain is installed (Chapter 00.02):
//   rustc 03-engineering.rs
//   .\03-engineering.exe
//   .\03-engineering.exe records.csv
//
// On Linux and macOS, run `./03-engineering` and `./03-engineering records.csv`.

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("usage: {} <input>", args[0]);
        std::process::exit(1);
    }

    let input = &args[1];
    println!("ready to process {input}");
}
