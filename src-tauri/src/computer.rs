//! The computer that is worked on.

use std::sync::Arc;

use dustpan_core::{examine, Disk, Examiner, Guard, NoPlaces, Places, RealDisk};

pub struct Computer {
    pub disk: Arc<dyn Disk>,
    places: Result<Places, NoPlaces>,
}

impl Computer {
    pub fn real() -> Self {
        let places = Places::from_system();
        Computer {
            disk: Arc::new(RealDisk::new()),
            places,
        }
    }

    pub fn places(&self) -> Result<&Places, String> {
        self.places.as_ref().map_err(ToString::to_string)
    }

    /// Looks at things as they are at this moment.
    pub fn examiner(&self) -> Result<Examiner, String> {
        let guard = Guard::new(self.places()?.clone());
        Ok(Examiner::new(self.disk.clone(), guard, examine::now()))
    }
}
