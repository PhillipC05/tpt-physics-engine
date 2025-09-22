//! Force generators for 2D rigid body dynamics

use tpt_core::{System, World, QueryMut, Vec2};

/// Trait for force generators
pub trait ForceGenerator {
    fn update_force(&self, rigid_body: &mut super::RigidBody, dt: f64);
}

/// Gravity force generator
pub struct Gravity {
    pub gravity: Vec2,
}

impl Gravity {
    pub fn new(gravity: Vec2) -> Self {
        Self { gravity }
    }

    pub fn earth() -> Self {
        Self::new(Vec2::new(0.0, -9.81))
    }

    pub fn moon() -> Self {
        Self::new(Vec2::new(0.0, -1.62))
    }

    pub fn zero() -> Self {
        Self::new(Vec2::zeros())
    }
}

impl ForceGenerator for Gravity {
    fn update_force(&self, rigid_body: &mut super::RigidBody, _dt: f64) {
        if !rigid_body.is_static {
            rigid_body.add_force(self.gravity * rigid_body.mass);
        }
    }
}

/// Spring force generator
pub struct Spring {
    pub other_body_index: usize,
    pub local_connection_point: Vec2,
    pub other_connection_point: Vec2,
    pub spring_constant: f64,
    pub rest_length: f64,
}

impl Spring {
    pub fn new(
        other_body_index: usize,
        local_connection_point: Vec2,
        other_connection_point: Vec2,
        spring_constant: f64,
        rest_length: f64,
    ) -> Self {
        Self {
            other_body_index,
            local_connection_point,
            other_connection_point,
            spring_constant,
            rest_length,
        }
    }
}

impl ForceGenerator for Spring {
    fn update_force(&self, rigid_body: &mut super::RigidBody, _dt: f64) {
        // This would need access to other bodies, so it's simplified for now
        // In a real implementation, this would be handled by a force registry system
        // that has access to all bodies
        if rigid_body.is_static {
            return;
        }

        // For now, just apply a simple damping force
        let damping_force = -rigid_body.velocity * 0.1;
        rigid_body.add_force(damping_force);
    }
}

/// Buoyancy force generator (for floating objects)
pub struct Buoyancy {
    pub max_depth: f64,
    pub volume: f64,
    pub water_height: f64,
    pub liquid_density: f64,
}

impl Buoyancy {
    pub fn new(max_depth: f64, volume: f64, water_height: f64, liquid_density: f64) -> Self {
        Self {
            max_depth,
            volume,
            water_height,
            liquid_density,
        }
    }

    pub fn water(max_depth: f64, volume: f64, water_height: f64) -> Self {
        Self::new(max_depth, volume, water_height, 1000.0) // kg/m²
    }
}

impl ForceGenerator for Buoyancy {
    fn update_force(&self, rigid_body: &mut super::RigidBody, _dt: f64) {
        if rigid_body.is_static {
            return;
        }

        // Calculate the submersion depth
        let depth = rigid_body.position.y;

        // Check if we're out of the water
        if depth >= self.water_height + self.max_depth {
            return;
        }

        let mut force = Vec2::zeros();

        // Check if we're at maximum depth
        if depth <= self.water_height - self.max_depth {
            force.y = self.liquid_density * self.volume;
        } else {
            // Otherwise we are partly submerged
            let submerged_volume = self.volume *
                (depth - self.water_height + self.max_depth) / (2.0 * self.max_depth);
            force.y = self.liquid_density * submerged_volume;
        }

        rigid_body.add_force(force);
    }
}

/// Aero drag force generator (2D version)
pub struct Aero {
    pub drag_coefficient: f64,
    pub position: Vec2,
    pub wind_speed: Vec2,
}

impl Aero {
    pub fn new(drag_coefficient: f64, position: Vec2, wind_speed: Vec2) -> Self {
        Self {
            drag_coefficient,
            position,
            wind_speed,
        }
    }
}

impl ForceGenerator for Aero {
    fn update_force(&self, rigid_body: &mut super::RigidBody, _dt: f64) {
        if rigid_body.is_static {
            return;
        }

        // Calculate total velocity (wind speed + velocity at attachment point)
        let velocity = rigid_body.get_velocity_at_point(self.position) + self.wind_speed;

        // Calculate drag force (opposite to velocity direction)
        let speed_squared = velocity.magnitude_squared();
        if speed_squared > 0.0 {
            let drag_magnitude = self.drag_coefficient * speed_squared;
            let drag_force = -velocity.normalize() * drag_magnitude;
            rigid_body.add_force_at_point(drag_force, self.position);
        }
    }
}

/// Constant force generator
pub struct ConstantForce {
    pub force: Vec2,
    pub position: Option<Vec2>, // If None, applies at center of mass
}

impl ConstantForce {
    pub fn new(force: Vec2) -> Self {
        Self {
            force,
            position: None,
        }
    }

    pub fn at_point(force: Vec2, position: Vec2) -> Self {
        Self {
            force,
            position: Some(position),
        }
    }
}

impl ForceGenerator for ConstantForce {
    fn update_force(&self, rigid_body: &mut super::RigidBody, _dt: f64) {
        if rigid_body.is_static {
            return;
        }

        if let Some(position) = self.position {
            rigid_body.add_force_at_point(self.force, position);
        } else {
            rigid_body.add_force(self.force);
        }
    }
}

/// Force registry entry
pub struct ForceRegistration {
    pub rigid_body: super::RigidBody,
    pub force_generator: Box<dyn ForceGenerator>,
}

/// Force registry system
pub struct ForceRegistry {
    registrations: Vec<ForceRegistration>,
}

impl ForceRegistry {
    pub fn new() -> Self {
        Self {
            registrations: Vec::new(),
        }
    }

    pub fn add(&mut self, rigid_body: super::RigidBody, force_generator: Box<dyn ForceGenerator>) {
        self.registrations.push(ForceRegistration {
            rigid_body,
            force_generator,
        });
    }

    pub fn remove(&mut self, rigid_body: &super::RigidBody) {
        // Simplified removal - in practice you'd want a more robust comparison
        self.registrations.retain(|reg| !std::ptr::eq(&reg.rigid_body as *const _, rigid_body as *const _));
    }

    pub fn clear(&mut self) {
        self.registrations.clear();
    }

    pub fn update_forces(&self, dt: f64) {
        for registration in &self.registrations {
            // Note: This is a simplified version. In practice, we'd need mutable access
            // which requires a different design (perhaps storing indices or using interior mutability)
            // registration.force_generator.update_force(&mut registration.rigid_body, dt);
        }
    }
}

/// Force system that manages force generators
pub struct ForceSystem {
    registry: ForceRegistry,
}

impl ForceSystem {
    pub fn new() -> Self {
        Self {
            registry: ForceRegistry::new(),
        }
    }

    pub fn registry(&mut self) -> &mut ForceRegistry {
        &mut self.registry
    }
}

impl System for ForceSystem {
    fn update(&mut self, _world: &mut World, dt: f64) -> anyhow::Result<()> {
        self.registry.update_forces(dt);
        Ok(())
    }
}
