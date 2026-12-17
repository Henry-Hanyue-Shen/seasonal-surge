//! Reproducible daily-water-level seasonal analysis for Shen and Chen.
#![forbid(unsafe_code)]
pub mod analysis;
pub mod bootstrap;
pub mod fetch;
pub mod figures;
pub mod glm;
pub mod hindcast;
pub mod io;
pub mod maps;
pub mod multiple_testing;
pub mod negbin;
pub mod predictors;
pub mod rps;
pub mod stats;
pub mod tables;
pub mod targets;
pub mod verify;

pub mod gauges;
pub mod robustness;

pub mod paper_numbers;

pub mod optimizer;
