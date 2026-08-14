use std::fs::{File, OpenOptions};
use std::io::{Read, Write, stdin, stdout};
use std::path::Path;
use fs2::FileExt;
use crate::security::validate_file;

pub fn replace(
    from: &str,
    to: &str,
    file_path: Option<&str>,
    output_path: Option<&str>,
    case_insensitive: bool,
) -> Result<(), String> {
    let content = if let Some(path) = file_path {
        // File input
        let path_obj = Path::new(path);
        validate_file(path_obj)?;

        let mut file = OpenOptions::new()
            .read(true)
            .write(output_path.is_none())
            .open(path_obj)
            .map_err(|e| format!("Error: Cannot open file '{}': {}", path, e))?;

        // Acquire exclusive lock
        file.lock_exclusive()
            .map_err(|e| format!("Error: Cannot lock file '{}': {}", path, e))?;

        let mut content = String::new();
        file.read_to_string(&mut content)
            .map_err(|e| format!("Error: Cannot read file '{}': {}", path, e))?;

        content
    } else {
        // Pipe input
        let mut content = String::new();
        stdin()
            .read_to_string(&mut content)
            .map_err(|e| format!("Error: Cannot read from stdin: {}", e))?;
        content
    };

    // Perform replacement
    let replaced_content = if case_insensitive {
        replace_case_insensitive(&content, from, to)
    } else {
        content.replace(from, to)
    };

    // Count matches
    let match_count = if case_insensitive {
        count_case_insensitive(&content, from)
    } else {
        content.matches(from).count()
    };

    if match_count == 0 {
        let file_name = file_path.unwrap_or("stdin");
        eprintln!("No matches found for '{}' in {}", from, file_name);
    }

    // Write output
    if let Some(output) = output_path {
        // Write to different file
        let mut out_file = File::create(output)
            .map_err(|e| format!("Error: Cannot create output file '{}': {}", output, e))?;
        out_file
            .write_all(replaced_content.as_bytes())
            .map_err(|e| format!("Error: Cannot write to '{}': {}", output, e))?;
    } else if let Some(path) = file_path {
        // Write to original file using temp file + rename
        let temp_path = format!("{}.rsm_tmp", path);
        let mut temp_file = File::create(&temp_path)
            .map_err(|e| format!("Error: Cannot create temp file: {}", e))?;

        temp_file
            .write_all(replaced_content.as_bytes())
            .map_err(|e| format!("Error: Cannot write to temp file: {}", e))?;

        // Atomic rename
        std::fs::rename(&temp_path, path)
            .map_err(|e| format!("Error: Cannot rename temp file: {}", e))?;
    } else {
        // Pipe output - write to stdout
        stdout()
            .write_all(replaced_content.as_bytes())
            .map_err(|e| format!("Error: Cannot write to stdout: {}", e))?;
    }

    Ok(())
}

fn replace_case_insensitive(content: &str, from: &str, to: &str) -> String {
    let from_lower = from.to_lowercase();
    let mut result = String::with_capacity(content.len());
    let mut last_end = 0;

    for (idx, _) in content.char_indices() {
        if idx + from.len() <= content.len() {
            let substring = &content[idx..idx + from.len()];
            if substring.to_lowercase() == from_lower {
                result.push_str(&content[last_end..idx]);
                result.push_str(to);
                last_end = idx + from.len();
            }
        }
    }

    result.push_str(&content[last_end..]);
    result
}

fn count_case_insensitive(content: &str, pattern: &str) -> usize {
    let pattern_lower = pattern.to_lowercase();
    let mut count = 0;

    for idx in 0..content.len() {
        if idx + pattern.len() <= content.len() {
            let substring = &content[idx..idx + pattern.len()];
            if substring.to_lowercase() == pattern_lower {
                count += 1;
            }
        }
    }

    count
}
