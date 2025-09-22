//! TPT Physics Engine Core
//!
//! This crate provides the core ECS (Entity Component System) framework
//! and common utilities for the physics engine.

pub mod ecs;
pub mod events;
pub mod math;
pub mod spatial;
pub mod time;

pub use ecs::*;
pub use events::*;
pub use math::*;
pub use spatial::*;
pub use time::*;

// Re-export Result type for convenience
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
