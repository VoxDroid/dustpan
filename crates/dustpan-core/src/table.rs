//! Plain text tables.

use crate::sizes::space;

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
