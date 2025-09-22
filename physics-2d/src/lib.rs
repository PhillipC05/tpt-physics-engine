//! 2D Physics Module for TPT Physics Engine
//!
//! This crate provides 2D rigid body dynamics, collision detection,
//! constraints, and other 2D physics simulations.

pub mod rigid_body;
pub mod collision;
pub mod integration;
pub mod forces;
pub mod debug;
pub mod particle;
pub mod soft_body;
pub mod fluid;
pub mod electromagnetism;
pub mod plasma;
pub mod nuclear;
pub mod astrophysics;
pub mod aerospace;

pub use rigid_body::*;
pub use collision::*;
pub use integration::*;
pub use forces::*;
pub use debug::*;
pub use particle::*;
pub use soft_body::*;
pub use fluid::*;
pub use electromagnetism::*;
pub use plasma::*;
pub use nuclear::*;
pub use astrophysics::*;
pub use aerospace::*;
