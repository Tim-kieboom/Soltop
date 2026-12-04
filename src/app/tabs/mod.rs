mod performance;
// Not wired into the UI yet.
#[allow(dead_code)]
mod pins;
mod processes;
mod system;
mod utils;

#[cfg(test)]
mod tests;

pub use crate::app::tabs::{performance::*, processes::*, system::*};
