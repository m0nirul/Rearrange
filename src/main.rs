use std::path::PathBuf;
use clap::Parser;

/// A fast command-line utility for reordering and selecting columns in delimited text files.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Specify the input file to process
    #[arg(value_name = "FILE")]
    input_file: PathBuf,

    /// Delimiter character (e.g., ',', '\t', ';'). Defaults to comma.
    #[arg(short, long, value_name = "CHAR")]
    delimiter: Option<char>,

    /// Comma-separated list of column indices (1-based) or header names to include/reorder
    #[arg(short, long, value_name = "COLS")]
    columns: Option<String>,

    /// Treat the first row as data, not as a header
    #[arg(short, long)]
    no_header: bool,
}

fn main() {
    let cli = Cli::parse();

    // For this commit, we just parse and print the arguments.
    // In subsequent commits, this will be replaced with the actual
    // file processing and column manipulation logic.
    println!("Parsed arguments: {:#?}", cli);

    // Placeholder for actual processing logic:
    // let config = Config::from_cli(cli);
    // process_file(&config);
}
