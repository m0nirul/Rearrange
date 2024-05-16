use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    // If no arguments are provided (only the program name), print usage info.
    if args.len() < 2 {
        eprintln!("Rearrange: A fast command-line utility for reordering and selecting columns.");
        eprintln!("");
        eprintln!("Usage: {} <file> [options]", args[0]);
        eprintln!("Try `{} --help` for more information.", args[0]);
        std::process::exit(1);
    }

    // For now, acknowledge the arguments received.
    // In future commits, these will be parsed and used.
    println!("Arguments received: {:?}", &args[1..]);

    // TODO: Implement argument parsing and file processing.
}
