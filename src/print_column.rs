use std::fs::File;
use std::io::{BufRead, BufReader, stdin};
use std::path::Path;
use crate::security::validate_file;

enum ColumnSelector {
    Single(usize),
    Multiple(Vec<usize>),
    Range(usize, usize),
}

pub fn print_column(
    selector: &str,
    file_path: Option<&str>,
    delimiter: &str,
    output_delimiter: &str,
) -> Result<(), String> {
    let reader: Box<dyn BufRead> = if let Some(path) = file_path {
        // File input
        let path_obj = Path::new(path);
        validate_file(path_obj)?;

        let file = File::open(path_obj)
            .map_err(|e| format!("Error: Cannot open file '{}': {}", path, e))?;
        Box::new(BufReader::new(file))
    } else {
        // Pipe input
        Box::new(BufReader::new(stdin()))
    };

    let column_sel = parse_selector(selector)?;

    for line in reader.lines() {
        let line = line.map_err(|e| format!("Error: Cannot read line: {}", e))?;
        let columns: Vec<&str> = line.split(delimiter).collect();

        let selected_values: Vec<String> = match &column_sel {
            ColumnSelector::Single(col) => {
                vec![get_column(&columns, *col)]
            }
            ColumnSelector::Multiple(cols) => {
                cols.iter().map(|&col| get_column(&columns, col)).collect()
            }
            ColumnSelector::Range(start, end) => {
                (*start..=*end).map(|col| get_column(&columns, col)).collect()
            }
        };

        println!("{}", selected_values.join(output_delimiter));
    }

    Ok(())
}

fn parse_selector(selector: &str) -> Result<ColumnSelector, String> {
    // Check for range (e.g., "2-4")
    if selector.contains('-') {
        let parts: Vec<&str> = selector.split('-').collect();
        if parts.len() != 2 {
            return Err(format!("Error: Invalid range format '{}'", selector));
        }

        let start = parts[0]
            .parse::<usize>()
            .map_err(|_| format!("Error: Invalid column number '{}'", parts[0]))?;
        let end = parts[1]
            .parse::<usize>()
            .map_err(|_| format!("Error: Invalid column number '{}'", parts[1]))?;

        if start == 0 || end == 0 {
            return Err("Error: Column numbers start from 1".to_string());
        }

        if start > end {
            return Err(format!("Error: Invalid range {}-{} (start > end)", start, end));
        }

        return Ok(ColumnSelector::Range(start, end));
    }

    // Check for multiple columns (e.g., "1,3,5")
    if selector.contains(',') {
        let parts: Vec<&str> = selector.split(',').collect();
        let mut columns = Vec::new();

        for part in parts {
            let col = part
                .trim()
                .parse::<usize>()
                .map_err(|_| format!("Error: Invalid column number '{}'", part))?;

            if col == 0 {
                return Err("Error: Column numbers start from 1".to_string());
            }

            columns.push(col);
        }

        return Ok(ColumnSelector::Multiple(columns));
    }

    // Single column
    let col = selector
        .parse::<usize>()
        .map_err(|_| format!("Error: Invalid column number '{}'", selector))?;

    if col == 0 {
        return Err("Error: Column numbers start from 1".to_string());
    }

    Ok(ColumnSelector::Single(col))
}

fn get_column(columns: &[&str], col_num: usize) -> String {
    if col_num > columns.len() || col_num == 0 {
        "[no value]".to_string()
    } else {
        columns[col_num - 1].to_string()
    }
}
