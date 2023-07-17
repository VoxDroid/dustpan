//! Plain text tables.

/// Line up rows of text.
pub fn columns(rows: &[Vec<String>]) -> Vec<String> {
    let mut widths = vec![0; rows[0].len()];
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }
    rows.iter()
        .map(|row| {
            let cells: Vec<String> = row
                .iter()
                .zip(&widths)
                .map(|(cell, &width)| cell.clone() + &" ".repeat(width - cell.chars().count()))
                .collect();
            cells.join("  ")
        })
        .collect()
}
