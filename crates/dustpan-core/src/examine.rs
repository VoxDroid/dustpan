//! What speaks for a find.

/// One thing that speaks for a find, and the file it was seen in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub text: String,
    pub file: Option<String>,
}
