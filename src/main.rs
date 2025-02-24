use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use clap::Parser;

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    #[clap(help = "Input file")]
    input: String,

    #[clap(short, long, help = "Output file (default: stdout)")]
    output: Option<String>,

    #[clap(short, long, help = "Delimiter character (default: ',')")]
    delimiter: Option<char>,

    #[clap(short, long, help = "Columns to select/reorder (e.g., '0,2,1' for 0-indexed)")]
    columns: String,

    #[clap(short, long, help = "Input has a header row")]
    header: bool,
}

// Helper to parse column indices (assuming 0-indexed numeric for this commit)
fn parse_column_indices(columns_str: &str) -> Result<Vec<usize>, String> {
    columns_str
        .split(',')
        .map(|s| {
            s.trim()
                .parse::<usize>()
                .map_err(|e| format!("Invalid column index '{}': {}", s, e))
        })
        .collect()
}

// Core logic, returns a Result for error handling
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let delimiter = args.delimiter.unwrap_or(',');
    let delimiter_str = delimiter.to_string();

    let input_file = File::open(&args.input)
        .map_err(|e| format!("Failed to open input file '{}': {}", args.input, e))?;
    let reader = BufReader::new(input_file);

    let mut writer: Box<dyn Write> = if let Some(output_path) = &args.output {
        let output_file = File::create(output_path)
            .map_err(|e| format!("Failed to create output file '{}': {}", output_path, e))?;
        Box::new(BufWriter::new(output_file))
    } else {
        Box::new(BufWriter::new(io::stdout()))
    };

    let mut lines = reader.lines();

    // Parse column indices. Assume 0-indexed numeric indices for now.
    let target_column_indices = parse_column_indices(&args.columns)?;
    if target_column_indices.is_empty() {
        return Err("No column indices provided. Please specify columns to select/reorder.".into());
    }

    // Process header row if present
    if args.header {
        if let Some(header_line_result) = lines.next() {
            let header_line = header_line_result
                .map_err(|e| format!("Failed to read header line from input file: {}", e))?;
            
            let header_parts: Vec<&str> = header_line.split(delimiter).collect();
            let reordered_header = reorder_line(&header_parts, &target_column_indices);
            
            writeln!(writer, "{}", reordered_header.join(&delimiter_str))
                .map_err(|e| format!("Failed to write reordered header: {}", e))?;
        } else {
            // Handle case where header is expected but file is empty
            eprintln!("Warning: --header specified, but input file is empty.");
        }
    }

    // Process data rows
    for line_result in lines {
        let line = line_result
            .map_err(|e| format!("Failed to read line from input file: {}", e))?;
        
        // Skip empty lines or lines consisting only of whitespace
        if line.trim().is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split(delimiter).collect();
        let reordered_parts = reorder_line(&parts, &target_column_indices);
        
        writeln!(writer, "{}", reordered_parts.join(&delimiter_str))
            .map_err(|e| format!("Failed to write line to output: {}", e))?;
    }

    // Ensure all buffered output is written
    writer.flush()
        .map_err(|e| format!("Failed to flush output: {}", e).into())?;

    Ok(())
}

/// Reorders parts of a line based on provided indices.
/// Handles out-of-bounds indices by replacing them with empty strings and printing a warning.
fn reorder_line<'a>(parts: &[&'a str], indices: &[usize]) -> Vec<&'a str> {
    let mut reordered = Vec::with_capacity(indices.len());
    let max_idx = parts.len(); // Number of columns in the current line

    for &idx in indices {
        if idx < max_idx {
            reordered.push(parts[idx]);
        } else {
            eprintln!(
                "Warning: Column index {} is out of bounds for line with {} columns. Using empty string.",
                idx, max_idx
            );
            reordered.push(""); // Replace out-of-bounds column with an empty string
        }
    }
    reordered
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
