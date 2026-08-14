use std::fs::File;
use std::io::{BufRead, BufReader, stdin};
use std::path::Path;
use crate::security::validate_file;

pub fn get(
    pattern: &str,
    file_path: Option<&str>,
    case_insensitive: bool,
    count_only: bool,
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

    let pattern_lower = if case_insensitive {
        pattern.to_lowercase()
    } else {
        pattern.to_string()
    };

    let mut matching_lines = Vec::new();
    let mut total_count = 0;

    for line in reader.lines() {
        let line = line.map_err(|e| format!("Error: Cannot read line: {}", e))?;

        let matches = if case_insensitive {
            line.to_lowercase().contains(&pattern_lower)
        } else {
            line.contains(pattern)
        };

        if matches {
            total_count += count_occurrences(&line, pattern, case_insensitive);
            if !count_only {
                matching_lines.push(line);
            }
        }
    }

    if count_only {
        let file_name = file_path.unwrap_or("stdin");
        println!("Found \"{}\" {} times in {}", pattern, total_count, file_name);
    } else {
        if matching_lines.is_empty() {
            let file_name = file_path.unwrap_or("stdin");
            eprintln!("No matches found for '{}' in {}", pattern, file_name);
        } else {
            for line in matching_lines {
                println!("{}", line);
            }
        }
    }

    Ok(())
}

fn count_occurrences(line: &str, pattern: &str, case_insensitive: bool) -> usize {
    if case_insensitive {
        let line_lower = line.to_lowercase();
        let pattern_lower = pattern.to_lowercase();
        let mut count = 0;
        let mut start = 0;

        while let Some(pos) = line_lower[start..].find(&pattern_lower) {
            count += 1;
            start += pos + pattern.len();
        }

        count
    } else {
        line.matches(pattern).count()
    }
}
