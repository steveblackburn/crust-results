use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::SlothProgram;

pub fn parse(filepath: &str) -> Result<SlothProgram, String> {
    let file = File::open(filepath).map_err(|e| format!("File could not be opened: {}", e))?;
    let reader = BufReader::new(file);

    let mut byte_code = Vec::new();
    let mut current_code: u8 = 0;
    let mut had_token = false;

    for line_result in reader.lines() {
        let line = line_result.unwrap_or_default();
        let trimmed = line.trim();

        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }

        let mut count = 0;
        let len = line.len();

        while count < len {
            let slice = &line[count..];

            if slice.starts_with('#') {
                break; // Comment starts here
            }

            if slice.starts_with("slothy") {
                byte_code.push(0x1);
                count += 6;
                had_token = true;
            } else if slice.starts_with("sloth") {
                current_code = current_code.wrapping_add(1);
                count += 5;
                had_token = true;
            } else if slice.starts_with("and") {
                byte_code.push(current_code);
                current_code = 0;
                count += 3;
                had_token = true;
            } else if slice.starts_with("nap") {
                byte_code.push(0x0);
                count += 3;
                had_token = true;
            } else {
                count += 1; // Ignore other characters
            }
        }

        if had_token {
            byte_code.push(current_code);
            current_code = 0;
            had_token = false;
        }
    }

    Ok(SlothProgram { codes: byte_code })
}
