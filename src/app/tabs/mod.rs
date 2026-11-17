mod performance;
mod processes;
mod system;
mod utils;

#[cfg(test)]
mod tests;

pub use crate::app::tabs::{performance::*, processes::*, system::*};
