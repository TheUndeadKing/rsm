use std::fs;
use std::io::Read;
use std::path::Path;

const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024 * 1024; // 100 GiB

pub fn validate_file(path: &Path) -> Result<(), String> {
    let metadata = fs::metadata(path)
        .map_err(|e| format!("Error: Cannot access file '{}': {}", path.display(), e))?;

    // Check 1: Regular file check (filesystem level)
    if !metadata.is_file() {
        return Err(format!(
            "Error: '{}' is not a regular file (might be a directory or device)",
            path.display()
        ));
    }

    // Check 2: Empty file check
    if metadata.len() == 0 {
        return Err(format!("Error: File '{}' is empty", path.display()));
    }

    // Check 3: File size limit (100 GiB)
    if metadata.len() > MAX_FILE_SIZE {
        return Err(format!(
            "Error: File '{}' is too large (max 100 GiB)",
            path.display()
        ));
    }

    // Check 4: Text file validation - UTF-8 check
    let mut file = fs::File::open(path)
        .map_err(|e| format!("Error: Cannot open file for validation: {}", e))?;

    let mut buffer = vec![0; 8192];
    let bytes_read = file.read(&mut buffer)
        .map_err(|e| format!("Error: Cannot read file for validation: {}", e))?;

    // Check if valid UTF-8
    if std::str::from_utf8(&buffer[..bytes_read]).is_err() {
        return Err(format!(
            "Error: '{}' is not a text file (invalid UTF-8)",
            path.display()
        ));
    }

    Ok(())
}
