mod performance;
// The core has a few helpers (len, is_empty, ...) that only the tests use.
#[allow(dead_code)]
mod pins;
mod pins_view;
mod processes;
mod system;
mod utils;

#[cfg(test)]
mod tests;

pub use crate::app::tabs::{performance::*, pins_view::*, processes::*, system::*};
