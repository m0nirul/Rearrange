# Rearrange

A fast command-line utility for reordering and selecting columns in delimited text files.

`rearrange` helps you quickly manipulate structured text data by changing the order of columns or picking out only the columns you need. It's designed to be efficient and flexible, supporting various delimiters and header configurations.

## Features

*   **Reorder columns**: Specify new column order using either 0-based indices or header names.
*   **Select columns**: Include only a specific subset of columns in the output.
*   **Delimiter support**: Handles common delimiters (comma, tab, semicolon) and allows custom characters.
*   **Header awareness**: Works seamlessly with files both with and without header rows.

## Installation

Ensure you have [Rust and Cargo](https://www.rust-lang.org/tools/install) installed.

```bash
cargo install rearrange
```

## Usage

`rearrange` operates by reading from standard input or a specified file and writing to standard output.

```
rearrange [OPTIONS] [FILE]
```

### Options

*   `-o`, `--order <ORDER>`: Specify the new order of columns. Can be a comma-separated list of 0-based indices (e.g., `2,0,1`) or header names (e.g., `"Last Name","First Name"`).
*   `-s`, `--select <SELECT>`: Select a subset of columns to include. Similar to `--order`, takes indices or header names.
*   `-d`, `--delimiter <DELIMITER>`: Set the field delimiter. Defaults to comma (`,`). Can be `comma`, `tab`, `semicolon`, or a custom character.
*   `-H`, `--no-headers`: Treat the first row as data, not headers.
*   `-h`, `--help`: Print help information.
*   `-V`, `--version`: Print version information.

### Examples

Given a `data.csv` file:

```csv
FirstName,LastName,Age,City
John,Doe,30,New York
Jane,Smith,25,London
```

#### 1. Reorder columns by index

Move `Age` (index 2) to the front:

```bash
cat data.csv | rearrange --order 2,0,1,3
# Output:
# Age,FirstName,LastName,City
# 30,John,Doe,New York
# 25,Jane,Smith,London
```

#### 2. Reorder columns by header name

Same reordering, using header names:

```bash
cat data.csv | rearrange --order Age,"FirstName","LastName",City
# Output:
# Age,FirstName,LastName,City
# 30,John,Doe,New York
# 25,Jane,Smith,London
```

#### 3. Select a subset of columns

Only keep `FirstName` and `City`:

```bash
cat data.csv | rearrange --select FirstName,City
# Output:
# FirstName,City
# John,New York
# Jane,London
```

#### 4. Using a custom delimiter

If `data.tsv` uses tabs:

```tsv
FirstName	LastName	Age
Alice	Brown	40
```

```bash
cat data.tsv | rearrange --delimiter tab --order Age,FirstName
# Output:
# Age	FirstName
# 40	Alice
```

#### 5. Handling files without headers

If the file `no_header.csv` doesn't have a header row:

```csv
John,Doe,30
Jane,Smith,25
```

```bash
cat no_header.csv | rearrange --no-headers --order 2,0,1
# Output:
# 30,John,Doe
# 25,Jane,Smith
```
