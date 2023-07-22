//! Plain text tables.

use crate::sizes::space;

/// Cut the middle out of a long path, keeping its end readable.
pub fn shorten(path: &str, width: usize) -> String {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= width {
        return path.to_string();
    }
    let head = 3.max(width.saturating_sub(3) / 3);
    let tail = width.saturating_sub(3 + head);
    let start: String = chars[..head.min(chars.len())].iter().collect();
    let end: String = chars[chars.len() - tail.min(chars.len())..].iter().collect();
    format!("{start}...{end}")
}

/// Line up rows of text. Columns in `right` are pushed to the right.
pub fn columns<const N: usize>(rows: &[[String; N]], right: &[usize]) -> Vec<String> {
    let widths: Vec<usize> = (0..N)
        .map(|i| rows.iter().map(|row| row[i].chars().count()).max().unwrap_or(0))
        .collect();
    rows.iter()
        .map(|row| {
            let cells: Vec<String> = row
                .iter()
                .zip(&widths)
                .enumerate()
                .map(|(i, (cell, &width))| {
                    let fill = " ".repeat(width - cell.chars().count());
                    if right.contains(&i) {
                        fill + cell
                    } else {
                        cell.clone() + &fill
                    }
                })
                .collect();
            cells.join("  ").trim_end_matches(space).to_string()
        })
        .collect()
}
