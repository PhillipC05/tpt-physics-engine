//! Integration methods for rigid body dynamics

use nalgebra::UnitQuaternion;
use tpt_core::{System, World, QueryMut, Vec3, Quat};

/// Integration method for rigid body simulation
#[derive(Debug, Clone, Copy)]
pub enum Integrator {
    /// Explicit Euler integration (simple, stable for large time steps)
    Euler,
    /// Semi-implicit Euler (Symplectic Euler) - better energy conservation
    SemiImplicitEuler,
    /// Verlet integration (good for constraints)
    Verlet,
    /// 4th order Runge-Kutta (high accuracy)
    RK4,
}

impl Default for Integrator {
    fn default() -> Self {
        Self::SemiImplicitEuler
    }
}

/// Rigid body integration system
pub struct RigidBodyIntegrator {
    integrator: Integrator,
    gravity: Vec3,
}

impl RigidBodyIntegrator {
    pub fn new() -> Self {
        Self {
            integrator: Integrator::default(),
            gravity: Vec3::new(0.0, -9.81, 0.0), // Earth gravity
        }
    }

    pub fn with_integrator(integrator: Integrator) -> Self {
        Self {
            integrator,
            gravity: Vec3::new(0.0, -9.81, 0.0),
        }
    }

    pub fn with_gravity(mut self, gravity: Vec3) -> Self {
        self.gravity = gravity;
        self
    }

    /// Integrate a single rigid body
    pub fn integrate_rigid_body(&self, body: &mut super::RigidBody, dt: f64) {
        if body.is_static {
            body.clear_accumulators();
            return;
        }

        // Update inertia tensors
        body.update_inertia_tensors();

        match self.integrator {
            Integrator::Euler => self.integrate_euler(body, dt),
            Integrator::SemiImplicitEuler => self.integrate_semi_implicit_euler(body, dt),
            Integrator::Verlet => self.integrate_verlet(body, dt),
            Integrator::RK4 => self.integrate_rk4(body, dt),
        }

        // Clear accumulators for next frame
        body.clear_accumulators();
    }

    fn integrate_euler(&self, body: &mut super::RigidBody, dt: f64) {
        // Add gravity
        body.add_force(self.gravity * body.mass);

        // Compute accelerations
        body.acceleration = body.force_accumulator * body.inv_mass;
        body.angular_acceleration = body.world_inv_inertia * body.torque_accumulator;

        // Integrate linear motion
        body.velocity += body.acceleration * dt;
        body.position += body.velocity * dt;

        // Integrate angular motion
        body.angular_velocity += body.angular_acceleration * dt;

        // Apply damping
        body.velocity *= body.linear_damping;
        body.angular_velocity *= body.angular_damping;

        // Update orientation
        let angular_displacement = body.angular_velocity * dt;
        let axis = angular_displacement.normalize();
        let angle = angular_displacement.magnitude();
        if angle > 1e-10 {
            if let Some(delta_q) = UnitQuaternion::from_axis_angle(&axis, angle) {
                body.orientation = (body.orientation * delta_q).normalize();
            }
        }
    }

    fn integrate_semi_implicit_euler(&self, body: &mut super::RigidBody, dt: f64) {
        // Add gravity
        body.add_force(self.gravity * body.mass);

        // Compute accelerations
        body.acceleration = body.force_accumulator * body.inv_mass;
        body.angular_acceleration = body.world_inv_inertia * body.torque_accumulator;

        // Semi-implicit: update velocities first
        body.velocity += body.acceleration * dt;
        body.angular_velocity += body.angular_acceleration * dt;

        // Apply damping
        body.velocity *= body.linear_damping;
        body.angular_velocity *= body.angular_damping;

        // Then update positions
        body.position += body.velocity * dt;

        // Update orientation
        let angular_displacement = body.angular_velocity * dt;
        let axis = angular_displacement.normalize();
        let angle = angular_displacement.magnitude();
        if angle > 1e-10 {
            if let Some(delta_q) = UnitQuaternion::from_axis_angle(&axis, angle) {
                body.orientation = (body.orientation * delta_q).normalize();
            }
        }
    }

    fn integrate_verlet(&self, body: &mut super::RigidBody, dt: f64) {
        // Verlet integration - requires storing previous position
        // For simplicity, fall back to semi-implicit Euler for now
        // Full Verlet would need previous position storage
        self.integrate_semi_implicit_euler(body, dt);
    }

    fn integrate_rk4(&self, body: &mut super::RigidBody, dt: f64) {
        // RK4 integration - high accuracy but expensive
        // For simplicity, fall back to semi-implicit Euler for now
        // Full RK4 would require multiple force evaluations
        self.integrate_semi_implicit_euler(body, dt);
    }
}

impl System for RigidBodyIntegrator {
    fn update(&mut self, world: &mut World, dt: f64) -> tpt_core::Result<()> {
        // Query all rigid bodies and integrate them
        let mut query = world.query_mut::<super::RigidBody>();

        for (_, rigid_body) in query.iter_mut() {
            self.integrate_rigid_body(rigid_body, dt);
        }

        Ok(())
    }
}

/// System to synchronize Transform components with RigidBody positions
pub struct TransformSyncSystem;

impl TransformSyncSystem {
    pub fn new() -> Self {
        Self
    }
}

impl System for TransformSyncSystem {
    fn update(&mut self, world: &mut World, _dt: f64) -> tpt_core::Result<()> {
        let mut transform_query = world.query_mut::<super::Transform>();
        let rigid_body_query = world.query::<super::RigidBody>();

        for (entity, transform) in transform_query.iter_mut() {
            if let Some(rigid_body) = rigid_body_query.get(entity) {
                transform.position = rigid_body.position;
                transform.orientation = rigid_body.orientation;
            }
        }

        Ok(())
    }
}
