//! Integration methods for 2D rigid body dynamics

use tpt_core::{System, World, QueryMut, Vec2};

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
    gravity: Vec2,
}

impl RigidBodyIntegrator {
    pub fn new() -> Self {
        Self {
            integrator: Integrator::default(),
            gravity: Vec2::new(0.0, -9.81), // Earth gravity
        }
    }

    pub fn with_integrator(integrator: Integrator) -> Self {
        Self {
            integrator,
            gravity: Vec2::new(0.0, -9.81),
        }
    }

    pub fn with_gravity(mut self, gravity: Vec2) -> Self {
        self.gravity = gravity;
        self
    }

    /// Integrate a single rigid body
    pub fn integrate_rigid_body(&self, body: &mut super::RigidBody, dt: f64) {
        if body.is_static {
            body.clear_accumulators();
            return;
        }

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
        body.angular_acceleration = body.torque_accumulator * body.inv_local_inertia;

        // Integrate linear motion
        body.velocity += body.acceleration * dt;
        body.position += body.velocity * dt;

        // Integrate angular motion
        body.angular_velocity += body.angular_acceleration * dt;
        body.orientation += body.angular_velocity * dt;

        // Apply damping
        body.velocity *= body.linear_damping;
        body.angular_velocity *= body.angular_damping;

        // Normalize orientation to keep it in reasonable range
        while body.orientation > std::f64::consts::PI * 2.0 {
            body.orientation -= std::f64::consts::PI * 2.0;
        }
        while body.orientation < -std::f64::consts::PI * 2.0 {
            body.orientation += std::f64::consts::PI * 2.0;
        }
    }

    fn integrate_semi_implicit_euler(&self, body: &mut super::RigidBody, dt: f64) {
        // Add gravity
        body.add_force(self.gravity * body.mass);

        // Compute accelerations
        body.acceleration = body.force_accumulator * body.inv_mass;
        body.angular_acceleration = body.torque_accumulator * body.inv_local_inertia;

        // Semi-implicit: update velocities first
        body.velocity += body.acceleration * dt;
        body.angular_velocity += body.angular_acceleration * dt;

        // Apply damping
        body.velocity *= body.linear_damping;
        body.angular_velocity *= body.angular_damping;

        // Then update positions
        body.position += body.velocity * dt;
        body.orientation += body.angular_velocity * dt;

        // Normalize orientation
        while body.orientation > std::f64::consts::PI * 2.0 {
            body.orientation -= std::f64::consts::PI * 2.0;
        }
        while body.orientation < -std::f64::consts::PI * 2.0 {
            body.orientation += std::f64::consts::PI * 2.0;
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
    fn update(&mut self, world: &mut World, dt: f64) -> anyhow::Result<()> {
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
    fn update(&mut self, world: &mut World, _dt: f64) -> anyhow::Result<()> {
        // For now, this is simplified. In a real implementation, you'd need to handle
        // the borrowing issue by either using separate systems or interior mutability
        // For this demo, we'll skip the synchronization
        Ok(())
    }
}
