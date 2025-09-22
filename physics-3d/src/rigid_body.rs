//! Rigid body dynamics for 3D physics

use nalgebra::{Vector3, Matrix3, UnitQuaternion};
use serde::{Serialize, Deserialize};
use tpt_core::{Component, Vec3, Quat, Mat3, Mat4};

/// Rigid body component for entities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RigidBody {
    /// Linear position
    pub position: Vec3,
    /// Linear velocity
    pub velocity: Vec3,
    /// Linear acceleration (computed)
    pub acceleration: Vec3,

    /// Angular orientation (quaternion)
    pub orientation: Quat,
    /// Angular velocity
    pub angular_velocity: Vec3,
    /// Angular acceleration (computed)
    pub angular_acceleration: Vec3,

    /// Mass of the rigid body
    pub mass: f64,
    /// Inverse mass (for efficiency)
    pub inv_mass: f64,

    /// Inertia tensor in local space
    pub local_inertia: Mat3,
    /// Inverse inertia tensor in local space
    pub local_inv_inertia: Mat3,
    /// Inertia tensor in world space (computed)
    pub world_inertia: Mat3,
    /// Inverse inertia tensor in world space (computed)
    pub world_inv_inertia: Mat3,

    /// Linear damping (air resistance, etc.)
    pub linear_damping: f64,
    /// Angular damping
    pub angular_damping: f64,

    /// Accumulated force for this frame
    pub force_accumulator: Vec3,
    /// Accumulated torque for this frame
    pub torque_accumulator: Vec3,

    /// Whether this body is kinematic (not affected by forces)
    pub is_kinematic: bool,
    /// Whether this body is static (immovable)
    pub is_static: bool,
}

impl RigidBody {
    /// Create a new rigid body with default properties
    pub fn new(mass: f64) -> Self {
        assert!(mass > 0.0, "Mass must be positive");

        let local_inertia = Matrix3::identity() * mass; // Sphere approximation
        let local_inv_inertia = local_inertia.try_inverse().unwrap_or(Matrix3::zeros());

        Self {
            position: Vec3::zeros(),
            velocity: Vec3::zeros(),
            acceleration: Vec3::zeros(),
            orientation: Quat::identity(),
            angular_velocity: Vec3::zeros(),
            angular_acceleration: Vec3::zeros(),
            mass,
            inv_mass: 1.0 / mass,
            local_inertia,
            local_inv_inertia,
            world_inertia: local_inertia,
            world_inv_inertia: local_inv_inertia,
            linear_damping: 0.99,
            angular_damping: 0.99,
            force_accumulator: Vec3::zeros(),
            torque_accumulator: Vec3::zeros(),
            is_kinematic: false,
            is_static: false,
        }
    }

    /// Create a rigid body with custom inertia tensor
    pub fn with_inertia(mass: f64, local_inertia: Mat3) -> Self {
        let local_inv_inertia = local_inertia.try_inverse().unwrap_or(Matrix3::zeros());

        Self {
            mass,
            inv_mass: 1.0 / mass,
            local_inertia,
            local_inv_inertia,
            world_inertia: local_inertia,
            world_inv_inertia: local_inv_inertia,
            ..Self::new(mass)
        }
    }

    /// Create a static rigid body (immovable)
    pub fn static_body() -> Self {
        Self {
            mass: f64::INFINITY,
            inv_mass: 0.0,
            local_inv_inertia: Matrix3::zeros(),
            world_inv_inertia: Matrix3::zeros(),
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
    pub fn add_force(&mut self, force: Vec3) {
        if !self.is_static {
            self.force_accumulator += force;
        }
    }

    /// Add a force at a specific world point
    pub fn add_force_at_point(&mut self, force: Vec3, point: Vec3) {
        if !self.is_static {
            self.force_accumulator += force;
            let r = point - self.position;
            self.torque_accumulator += r.cross(&force);
        }
    }

    /// Add torque
    pub fn add_torque(&mut self, torque: Vec3) {
        if !self.is_static {
            self.torque_accumulator += torque;
        }
    }

    /// Clear accumulators
    pub fn clear_accumulators(&mut self) {
        self.force_accumulator = Vec3::zeros();
        self.torque_accumulator = Vec3::zeros();
    }

    /// Update world inertia tensors based on current orientation
    pub fn update_inertia_tensors(&mut self) {
        let rotation_matrix = self.orientation.to_rotation_matrix();
        self.world_inertia = rotation_matrix * self.local_inertia * rotation_matrix.transpose();
        self.world_inv_inertia = rotation_matrix * self.local_inv_inertia * rotation_matrix.transpose();
    }

    /// Get the velocity at a specific world point
    pub fn get_velocity_at_point(&self, point: Vec3) -> Vec3 {
        let r = point - self.position;
        self.velocity + self.angular_velocity.cross(&r)
    }

    /// Apply an impulse at the center of mass
    pub fn apply_impulse(&mut self, impulse: Vec3) {
        if !self.is_static && !self.is_kinematic {
            self.velocity += impulse * self.inv_mass;
        }
    }

    /// Apply an impulse at a specific world point
    pub fn apply_impulse_at_point(&mut self, impulse: Vec3, point: Vec3) {
        if !self.is_static && !self.is_kinematic {
            self.velocity += impulse * self.inv_mass;
            let r = point - self.position;
            self.angular_velocity += self.world_inv_inertia * r.cross(&impulse);
        }
    }

    /// Apply angular impulse
    pub fn apply_angular_impulse(&mut self, angular_impulse: Vec3) {
        if !self.is_static && !self.is_kinematic {
            self.angular_velocity += self.world_inv_inertia * angular_impulse;
        }
    }
}



/// Transform component (position and orientation)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transform {
    pub position: Vec3,
    pub orientation: Quat,
    pub scale: Vec3,
}

impl Transform {
    pub fn new(position: Vec3, orientation: Quat, scale: Vec3) -> Self {
        Self {
            position,
            orientation,
            scale,
        }
    }

    pub fn identity() -> Self {
        Self {
            position: Vec3::zeros(),
            orientation: Quat::identity(),
            scale: Vec3::new(1.0, 1.0, 1.0),
        }
    }

    /// Get the transformation matrix
    pub fn matrix(&self) -> Mat4 {
        let mut matrix = Mat4::identity();
        // Translation
        matrix[(0, 3)] = self.position.x;
        matrix[(1, 3)] = self.position.y;
        matrix[(2, 3)] = self.position.z;
        // Rotation (simplified - full implementation would use quaternion to matrix)
        // For now, just identity rotation
        matrix
    }
}

impl Component for Transform {}

impl Default for Transform {
    fn default() -> Self {
        Self::identity()
    }
}
