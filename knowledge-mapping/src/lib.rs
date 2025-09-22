//! Knowledge Mapping and Gap Analysis System
//!
//! This crate provides tools for mapping the physics knowledge landscape,
//! identifying gaps in understanding, and predicting connections between
//! different branches of physics.

pub mod ontology;
pub mod gap_analysis;
pub mod visualization;
pub mod conjectures;

pub use ontology::*;
pub use gap_analysis::*;
pub use visualization::*;
pub use conjectures::*;
