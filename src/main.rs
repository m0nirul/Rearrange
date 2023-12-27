use clap::Parser;
use std::path::PathBuf;
use anyhow::{Result, Context};
use std::io::{self, Write};
use std::fs::File;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
/// A fast command-line utility for reordering and selecting columns in delimited text files.
struct Cli {
    /// Input file path. If not provided, reads from stdin.
    #[arg(short, long, value_name = "FILE")]
    input: Option<PathBuf>,

    /// Output file path. If not provided, writes to stdout.
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Delimiter character.
    #[arg(short, long, value_name = "CHAR", default_value = ",")]
    delimiter: char,

    /// Treat the first row as data, not headers.
    #[arg(long)]
    no_headers: bool,

    /// Specifies the desired column order or selection.
    /// Can be comma-separated 0-indexed numbers (e.g., "1,0,2") or header names (e.g., "Name,ID").
    #[arg(short, long, value_name = "COLS")]
    columns: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // For this initial commit, we'll parse arguments and set up the CSV reader/writer.
    // The actual column reordering/selection logic is a placeholder.
    eprintln!("Parsed arguments: {:#?}", cli);
    eprintln!("---");
    eprintln!("Rearranging columns based on specification: \"{}\"", cli.columns);

    // Set up input reader
    let mut reader: Box<dyn io::Read> = match &cli.input {
        Some(path) => {
            eprintln!("Reading from file: {}", path.display());
            Box::new(File::open(path).context("Failed to open input file")?)
        },
        None => {
            eprintln!("Reading from stdin.");
            Box::new(io::stdin())
        },
    };

    // Set up output writer
    let mut writer: Box<dyn io::Write> = match &cli.output {
        Some(path) => {
            eprintln!("Writing to file: {}", path.display());
            Box::new(File::create(path).context("Failed to create output file")?)
        },
        None => {
            eprintln!("Writing to stdout.");
            Box::new(io::stdout())
        },
    };

    // Initialize CSV reader and writer
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(cli.delimiter as u8)
        .has_headers(!cli.no_headers)
        .from_reader(&mut reader);

    let mut wtr = csv::WriterBuilder::new()
        .delimiter(cli.delimiter as u8)
        .from_writer(&mut writer);

    eprintln!("Processing data (placeholder - actual reordering logic to be implemented)...");

    // If headers are present, read and write them (or a reordered version)
    if !cli.no_headers {
        if let Ok(headers) = rdr.headers() {
            eprintln!("Detected headers: {:?}", headers);
            // In a real implementation, 'headers' would be reordered based on cli.columns
            wtr.write_record(headers).context("Failed to write headers")?;
        }
    }

    // Iterate through records, apply placeholder processing, and write.
    for result in rdr.records() {
        let record = result.context("Failed to read CSV record")?;
        // Here, 'record' would be processed (reordered/selected) based on cli.columns
        // For now, we just write the original record to demonstrate basic flow.
        wtr.write_record(&record).context("Failed to write CSV record")?;
    }

    wtr.flush().context("Failed to flush writer")?;
    eprintln!("---");
    eprintln!("Processing complete (placeholder).");

    Ok(())
}
