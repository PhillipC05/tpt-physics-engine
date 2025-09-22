//! 3D Physics Module for TPT Physics Engine
//!
//! This crate provides 3D rigid body dynamics, collision detection,
//! constraints, and other 3D physics simulations.

pub mod rigid_body;
pub mod collision;
pub mod integration;
pub mod forces;
// pub mod constraints; // Temporarily disabled due to compilation issues

pub use rigid_body::*;
pub use collision::*;
pub use integration::*;
pub use forces::*;
// pub use constraints::*;
