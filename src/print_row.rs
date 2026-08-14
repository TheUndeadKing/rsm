use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use crate::security::validate_file;

enum RowOperation {
    Count { skip_empty: bool },
    First(usize),
    Last(usize),
    Line(usize),
    Range(Vec<(usize, usize)>),
}

pub fn print_row(
    file_path: &str,
    count: bool,
    no_skip_empty: bool,
    first: Option<usize>,
    last: Option<usize>,
    line: Option<usize>,
    range: Option<&str>,
) -> Result<(), String> {
    let path_obj = Path::new(file_path);
    validate_file(path_obj)?;

    // Determine operation
    let operation = if count {
        RowOperation::Count { skip_empty: !no_skip_empty }
    } else if let Some(n) = first {
        RowOperation::First(n)
    } else if let Some(n) = last {
        RowOperation::Last(n)
    } else if let Some(n) = line {
        RowOperation::Line(n)
    } else if let Some(r) = range {
        let ranges = parse_ranges(r)?;
        RowOperation::Range(ranges)
    } else {
        return Err("Error: No operation specified. Use --count, --first, --last, --line, or --range".to_string());
    };

    match operation {
        RowOperation::Count { skip_empty } => {
            count_lines(path_obj, skip_empty)
        }
        RowOperation::First(n) => {
            print_first_lines(path_obj, n)
        }
        RowOperation::Last(n) => {
            print_last_lines(path_obj, n)
        }
        RowOperation::Line(n) => {
            print_specific_line(path_obj, n)
        }
        RowOperation::Range(ranges) => {
            print_ranges(path_obj, ranges)
        }
    }
}

fn count_lines(path: &Path, skip_empty: bool) -> Result<(), String> {
    let file = File::open(path)
        .map_err(|e| format!("Error: Cannot open file '{}': {}", path.display(), e))?;
    let reader = BufReader::new(file);

    let mut count = 0;
    for line in reader.lines() {
        let line = line.map_err(|e| format!("Error: Cannot read line: {}", e))?;
        if !skip_empty || !line.trim().is_empty() {
            count += 1;
        }
    }

    println!("Total lines: {}", count);
    Ok(())
}

fn print_first_lines(path: &Path, n: usize) -> Result<(), String> {
    let file = File::open(path)
        .map_err(|e| format!("Error: Cannot open file '{}': {}", path.display(), e))?;
    let reader = BufReader::new(file);

    for (idx, line) in reader.lines().enumerate() {
        if idx >= n {
            break;
        }
        let line = line.map_err(|e| format!("Error: Cannot read line: {}", e))?;
        println!("{}", line);
    }

    Ok(())
}

fn print_last_lines(path: &Path, n: usize) -> Result<(), String> {
    let file = File::open(path)
        .map_err(|e| format!("Error: Cannot open file '{}': {}", path.display(), e))?;
    let reader = BufReader::new(file);

    let lines: Result<Vec<String>, _> = reader.lines().collect();
    let lines = lines.map_err(|e| format!("Error: Cannot read lines: {}", e))?;

    let start = if lines.len() > n { lines.len() - n } else { 0 };

    for line in &lines[start..] {
        println!("{}", line);
    }

    Ok(())
}

fn print_specific_line(path: &Path, line_num: usize) -> Result<(), String> {
    if line_num == 0 {
        return Err("Error: Line numbers start from 1".to_string());
    }

    let file = File::open(path)
        .map_err(|e| format!("Error: Cannot open file '{}': {}", path.display(), e))?;
    let reader = BufReader::new(file);

    let mut total_lines = 0;
    for (idx, line) in reader.lines().enumerate() {
        total_lines = idx + 1;
        if idx + 1 == line_num {
            let line = line.map_err(|e| format!("Error: Cannot read line: {}", e))?;
            println!("{}", line);
            return Ok(());
        }
    }

    Err(format!(
        "Error: Line {} does not exist (file has {} lines)",
        line_num, total_lines
    ))
}

fn print_ranges(path: &Path, ranges: Vec<(usize, usize)>) -> Result<(), String> {
    let file = File::open(path)
        .map_err(|e| format!("Error: Cannot open file '{}': {}", path.display(), e))?;
    let reader = BufReader::new(file);

    let lines: Result<Vec<String>, _> = reader.lines().collect();
    let lines = lines.map_err(|e| format!("Error: Cannot read lines: {}", e))?;

    for (range_idx, (start, end)) in ranges.iter().enumerate() {
        if range_idx > 0 {
            println!("--------------");
        }

        for line_num in *start..=*end {
            if line_num == 0 {
                return Err("Error: Line numbers start from 1".to_string());
            }

            if line_num > lines.len() {
                return Err(format!(
                    "Error: Line {} does not exist (file has {} lines)",
                    line_num,
                    lines.len()
                ));
            }

            println!("{}", lines[line_num - 1]);
        }
    }

    Ok(())
}

fn parse_ranges(range_str: &str) -> Result<Vec<(usize, usize)>, String> {
    let parts: Vec<&str> = range_str.split(',').collect();

    if parts.len() > 5 {
        return Err("Error: Maximum 5 ranges allowed".to_string());
    }

    let mut ranges = Vec::new();

    for part in parts {
        let range_parts: Vec<&str> = part.trim().split('-').collect();

        if range_parts.len() != 2 {
            return Err(format!("Error: Invalid range format '{}'", part));
        }

        let start = range_parts[0]
            .parse::<usize>()
            .map_err(|_| format!("Error: Invalid line number '{}'", range_parts[0]))?;

        let end = range_parts[1]
            .parse::<usize>()
            .map_err(|_| format!("Error: Invalid line number '{}'", range_parts[1]))?;

        if start > end {
            return Err(format!("Error: Invalid range {}-{} (start > end)", start, end));
        }

        ranges.push((start, end));
    }

    Ok(ranges)
}
