//! ClassCalc ES: the calculator without its window. `calc` holds the keys and
//! modes, `lcd` turns the state into the 96 × 31 dots of the display.
pub mod calc;
pub mod data;
pub mod display;
pub mod engine;
pub mod font;
pub mod keys;
pub mod ink;
pub mod lcd;
pub mod num;
pub mod solvers;
#[cfg(test)]
mod tests;
