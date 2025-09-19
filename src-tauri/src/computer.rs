//! The computer that is worked on: this one, or a made-up one.
//!
//! Which it is gets decided once, at the start. The made-up one is given nothing that
//! could reach a real disk, so no later mistake can make a demo clean something.

use std::sync::Arc;

use dustpan_core::{examine, Disk, Examiner, Guard, NoPlaces, Places, RealDisk};

use crate::demo;
use crate::view::Drive;

pub struct Computer {
    pub demo: bool,
    pub disk: Arc<dyn Disk>,
    places: Result<Places, NoPlaces>,
    drives: fn() -> Vec<Drive>,
    now: fn() -> f64,
}

impl Computer {
    pub fn real() -> Self {
        let places = Places::from_system();
        Computer {
            demo: false,
            disk: Arc::new(RealDisk::new()),
            places,
            drives: || dustpan_core::drives().into_iter().map(Drive::from).collect(),
            now: examine::now,
        }
    }

    /// `slow` takes as long as a real disk would, to see what happens on the way.
    pub fn made_up(slow: bool) -> Self {
        let demo::Demo { disk, places } = demo::load();
        let disk = Arc::new(demo::Paced::new(disk, slow));
        Computer {
            demo: true,
            disk,
            places: Ok(places),
            drives: demo::drives,
            now: demo::now,
        }
    }

    pub fn places(&self) -> Result<&Places, String> {
        self.places.as_ref().map_err(ToString::to_string)
    }

    pub fn drives(&self) -> Vec<Drive> {
        (self.drives)()
    }

    pub fn now(&self) -> f64 {
        (self.now)()
    }

    /// Looks at things as they are at this moment.
    pub fn examiner(&self) -> Result<Examiner, String> {
        let guard = Guard::new(self.places()?.clone());
        Ok(Examiner::new(self.disk.clone(), guard, self.now()))
    }
}
