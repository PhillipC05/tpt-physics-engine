//! Rigid body dynamics for 2D physics

use serde::{Serialize, Deserialize};
use tpt_core::{Vec2, Mat2};

/// Rigid body component for entities
#[derive(Debug, Clone)]
pub struct RigidBody {
    /// Linear position
    pub position: Vec2,
    /// Linear velocity
    pub velocity: Vec2,
    /// Linear acceleration (computed)
    pub acceleration: Vec2,

    /// Angular orientation (angle in radians)
    pub orientation: f64,
    /// Angular velocity (radians per second)
    pub angular_velocity: f64,
    /// Angular acceleration (computed)
    pub angular_acceleration: f64,

    /// Mass of the rigid body
    pub mass: f64,
    /// Inverse mass (for efficiency)
    pub inv_mass: f64,

    /// Moment of inertia in local space
    pub local_inertia: f64,
    /// Inverse moment of inertia in local space
    pub inv_local_inertia: f64,

    /// Linear damping (air resistance, etc.)
    pub linear_damping: f64,
    /// Angular damping
    pub angular_damping: f64,

    /// Accumulated force for this frame
    pub force_accumulator: Vec2,
    /// Accumulated torque for this frame
    pub torque_accumulator: f64,

    /// Whether this body is kinematic (not affected by forces)
    pub is_kinematic: bool,
    /// Whether this body is static (immovable)
    pub is_static: bool,
}

impl RigidBody {
    /// Create a new rigid body with default properties
    pub fn new(mass: f64) -> Self {
        assert!(mass > 0.0, "Mass must be positive");

        // Default to unit square for inertia calculation
        let local_inertia = mass * (1.0 * 1.0 + 1.0 * 1.0) / 12.0;
        let inv_local_inertia = 1.0 / local_inertia;

        Self {
            position: Vec2::zeros(),
            velocity: Vec2::zeros(),
            acceleration: Vec2::zeros(),
            orientation: 0.0,
            angular_velocity: 0.0,
            angular_acceleration: 0.0,
            mass,
            inv_mass: 1.0 / mass,
            local_inertia,
            inv_local_inertia,
            linear_damping: 0.99,
            angular_damping: 0.99,
            force_accumulator: Vec2::zeros(),
            torque_accumulator: 0.0,
            is_kinematic: false,
            is_static: false,
        }
    }

    /// Create a rigid body with custom moment of inertia
    pub fn with_inertia(mass: f64, local_inertia: f64) -> Self {
        let inv_local_inertia = 1.0 / local_inertia;

        Self {
            mass,
            inv_mass: 1.0 / mass,
            local_inertia,
            inv_local_inertia,
            ..Self::new(mass)
        }
    }

    /// Create a static rigid body (immovable)
    pub fn static_body() -> Self {
        Self {
            mass: f64::INFINITY,
            inv_mass: 0.0,
            local_inertia: f64::INFINITY,
            inv_local_inertia: 0.0,
            is_static: true,
            ..Self::new(1.0)
        }
    }

    /// Create a kinematic rigid body (moved by code, not physics)
    pub fn kinematic_body(mass: f64) -> Self {
        Self {
            is_kinematic: true,
            ..Self::new(mass)
        }
    }

    /// Add a force at the center of mass
    pub fn add_force(&mut self, force: Vec2) {
        if !self.is_static {
            self.force_accumulator += force;
        }
    }

    /// Add a force at a specific world point
    pub fn add_force_at_point(&mut self, force: Vec2, point: Vec2) {
        if !self.is_static {
            self.force_accumulator += force;
            let r = point - self.position;
            self.torque_accumulator += r.x * force.y - r.y * force.x; // 2D cross product
        }
    }

    /// Add torque
    pub fn add_torque(&mut self, torque: f64) {
        if !self.is_static {
            self.torque_accumulator += torque;
        }
    }

    /// Clear accumulators
    pub fn clear_accumulators(&mut self) {
        self.force_accumulator = Vec2::zeros();
        self.torque_accumulator = 0.0;
    }

    /// Get the velocity at a specific world point
    pub fn get_velocity_at_point(&self, point: Vec2) -> Vec2 {
        let r = point - self.position;
        // Velocity = linear velocity + angular velocity × r (2D cross product)
        Vec2::new(
            self.velocity.x - self.angular_velocity * r.y,
            self.velocity.y + self.angular_velocity * r.x,
        )
    }

    /// Apply an impulse at the center of mass
    pub fn apply_impulse(&mut self, impulse: Vec2) {
        if !self.is_static && !self.is_kinematic {
            self.velocity += impulse * self.inv_mass;
        }
    }

    /// Apply an impulse at a specific world point
    pub fn apply_impulse_at_point(&mut self, impulse: Vec2, point: Vec2) {
        if !self.is_static && !self.is_kinematic {
            self.velocity += impulse * self.inv_mass;
            let r = point - self.position;
            self.angular_velocity += self.inv_local_inertia * (r.x * impulse.y - r.y * impulse.x);
        }
    }

    /// Apply angular impulse
    pub fn apply_angular_impulse(&mut self, angular_impulse: f64) {
        if !self.is_static && !self.is_kinematic {
            self.angular_velocity += angular_impulse * self.inv_local_inertia;
        }
    }
}

/// Transform component (position and orientation)
#[derive(Debug, Clone)]
pub struct Transform {
    pub position: Vec2,
    pub orientation: f64,
    pub scale: Vec2,
}

impl Transform {
    pub fn new(position: Vec2, orientation: f64, scale: Vec2) -> Self {
        Self {
            position,
            orientation,
            scale,
        }
    }

    pub fn identity() -> Self {
        Self {
            position: Vec2::zeros(),
            orientation: 0.0,
            scale: Vec2::new(1.0, 1.0),
        }
    }

    /// Get the transformation matrix (2x2 rotation + translation)
    pub fn matrix(&self) -> Mat2 {
        // For 2D, we return the rotation matrix
        // Full 3x3 transformation would be handled elsewhere if needed
        let cos = self.orientation.cos();
        let sin = self.orientation.sin();
        // Create rotation matrix: [cos, -sin; sin, cos]
        // Since Mat2 is actually Matrix3 in nalgebra, we need to create it properly
        let mut matrix = Mat2::identity();
        matrix[(0, 0)] = cos;
        matrix[(0, 1)] = -sin;
        matrix[(1, 0)] = sin;
        matrix[(1, 1)] = cos;
        matrix
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}
