//! Plain text tables.

use crate::sizes::space;

/// Line up rows of text.
pub fn columns<const N: usize>(rows: &[[String; N]]) -> Vec<String> {
    let widths: Vec<usize> = (0..N)
        .map(|i| rows.iter().map(|row| row[i].chars().count()).max().unwrap_or(0))
        .collect();
    rows.iter()
        .map(|row| {
            let cells: Vec<String> = row
                .iter()
                .zip(&widths)
                .map(|(cell, &width)| cell.clone() + &" ".repeat(width - cell.chars().count()))
                .collect();
            cells.join("  ").trim_end_matches(space).to_string()
        })
        .collect()
}
