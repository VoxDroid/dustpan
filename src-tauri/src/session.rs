//! What the window works on.

use crate::computer::Computer;

pub struct Session {
    pub computer: Computer,
}

impl Session {
    pub fn new(computer: Computer) -> Self {
        Session { computer }
    }
}
