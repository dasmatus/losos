//! Column letters and cell references, `A1` to `IV50000`.

use super::limits::ExcelLimit;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A sheet's columns, counted from 0 and named by letters.
pub struct Column;

impl Column {
    /// The letters of the column at `index`: 0 is `A`, 26 is `AA`.
    #[must_use]
    pub fn name(mut index: usize) -> String {
        let mut out = Vec::new();
        loop {
            out.push(char::from(b'A' + u8::try_from(index % 26).unwrap_or(0)));
            index /= 26;
            if index == 0 {
                break;
            }
            index -= 1;
        }
        out.into_iter().rev().collect()
    }

    /// The place of the column with these letters.
    /// # Errors
    /// When they are not capital letters, or name a column past the last.
    pub fn index(letters: &str) -> Result<usize, String> {
        let mut number = 0usize;
        for letter in letters.bytes() {
            if !letter.is_ascii_uppercase() {
                return Err("not a column reference".to_string());
            }
            number = number * 26 + (letter - b'A' + 1) as usize;
        }
        if number == 0 || number > ExcelLimit::Cols.count() {
            return Err("column out of range".to_string());
        }
        Ok(number - 1)
    }

    /// The column, from 0, and the row, from 1, of a reference like `B7`.
    /// # Errors
    /// When it is not a reference to a cell the grid can hold.
    pub fn reference(cell: &str) -> Result<(usize, usize), String> {
        let digits = cell
            .trim_start_matches(|letter: char| letter.is_ascii_alphabetic())
            .parse::<usize>()
            .map_err(|_| "bad cell reference".to_string())?;
        let letters = &cell[..cell.len() - digits.to_string().len()];
        Ok((Self::index(letters)?, digits))
    }
}

#[cfg(test)]
mod tests {
    use super::Column;

    #[test]
    fn names_and_places_agree() {
        for index in 0..256 {
            assert_eq!(Column::index(&Column::name(index)), Ok(index));
        }
        assert_eq!(Column::name(25), "Z");
        assert_eq!(Column::name(26), "AA");
        assert_eq!(Column::name(702), "AAA");
        assert!(Column::index("IW").is_err());
        assert!(Column::index("").is_err());
    }

    #[test]
    fn a_reference_is_letters_and_a_row() {
        assert_eq!(Column::reference("B7"), Ok((1, 7)));
        assert!(Column::reference("b7").is_err());
        assert!(Column::reference("B").is_err());
        assert!(Column::reference("7").is_err());
    }
}
