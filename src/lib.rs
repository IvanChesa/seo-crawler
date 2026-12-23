//! An SEO crawler for the command line.
//!
//! The crate is split in three stages:
//!
//! 1. [`crawler`] fetches every URL in scope and records what it saw
//!    ([`model::Page`], [`model::Edge`]).
//! 2. [`checks`] turns that record into a list of [`checks::Issue`]s.
//! 3. [`report`] prints the summary and writes the HTML, CSV and JSON files.
//!
//! [`explanations`] says what each rule means and how to fix it.

pub mod checks;
pub mod config;
pub mod crawler;
pub mod detail;
pub mod explanations;
pub mod model;
pub mod parse;
pub mod report;
pub mod robots;
pub mod sitemap;
pub mod urls;

/// The name of the program, as in `Cargo.toml`.
pub const NAME: &str = env!("CARGO_PKG_NAME");
