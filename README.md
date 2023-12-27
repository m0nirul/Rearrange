# Rearrange

Rearrange is a fast command-line utility for reordering and selecting columns in delimited text files. It simplifies data preparation by allowing users to easily change the order of columns or drop specific columns from CSV/TSV files, streamlining data transformation workflows.

## Features

*   Reorder columns based on provided 0-indexed numbers or header names.
*   Select a specific subset of columns to include in the output.
*   Supports common delimiters (comma, tab, semicolon) and custom delimiters.
*   Handles files with or without header rows.

## Installation

### Prerequisites

Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed.

### Build from source

1.  Clone the repository:
    ```bash
    git clone https://github.com/your-username/rearrange.git
    cd rearrange
    ```
2.  Build the project (release mode for performance):
    ```bash
    cargo build --release
    ```
    The executable will be located at `target/release/rearrange`.

### Install as a command-line tool (future)

Once published, you'll be able to install it directly:
```bash
cargo install rearrange
```

## Usage

The `rearrange` command takes an input file, a column specification, and optional arguments for delimiter and output.

```bash
rearrange [OPTIONS] --columns <COLS> [INPUT]
```

### Examples

1.  **Reorder columns by 0-indexed position (e.g., make column 1 the first, then column 0, then column 2):**
    ```bash
    # Assuming data.csv:
    # Name,Age,City
    # Alice,30,New York
    # Bob,24,London

    rearrange -i data.csv -o output.csv --columns "1,0,2"
    # output.csv will contain:
    # Age,Name,City
    # 30,Alice,New York
    # 24,Bob,London
    ```

2.  **Select a subset of columns by header name:**
    ```bash
    rearrange -i data.csv --columns "Name,City" -o output.csv
    # output.csv will contain:
    # Name,City
    # Alice,New York
    # Bob,London
    ```

3.  **Use a tab-separated file and output to stdout:**
    ```bash
    # Assuming data.tsv is tab-separated
    rearrange -i data.tsv --delimiter '\t' --columns "1,0"
    ```

4.  **Process data without headers (treating the first row as data):**
    ```bash
    # Assuming data_no_header.csv has no header row
    rearrange -i data_no_header.csv --no-headers --columns "1,0"
    ```

## Development

To run tests:
```bash
cargo test
```
