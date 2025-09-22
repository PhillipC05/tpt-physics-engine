//! Force generators for rigid body dynamics

use tpt_core::{System, World, QueryMut, Vec3};

/// Trait for force generators
pub trait ForceGenerator {
    fn update_force(&self, rigid_body: &mut super::RigidBody, dt: f64);
}

/// Gravity force generator
pub struct Gravity {
    pub gravity: Vec3,
}

impl Gravity {
    pub fn new(gravity: Vec3) -> Self {
        Self { gravity }
    }

    pub fn earth() -> Self {
        Self::new(Vec3::new(0.0, -9.81, 0.0))
    }

    pub fn moon() -> Self {
        Self::new(Vec3::new(0.0, -1.62, 0.0))
    }

    pub fn zero() -> Self {
        Self::new(Vec3::zeros())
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
    pub other: super::RigidBody,
    pub local_connection_point: Vec3,
    pub other_connection_point: Vec3,
    pub spring_constant: f64,
    pub rest_length: f64,
}

impl Spring {
    pub fn new(
        other: super::RigidBody,
        local_connection_point: Vec3,
        other_connection_point: Vec3,
        spring_constant: f64,
        rest_length: f64,
    ) -> Self {
        Self {
            other,
            local_connection_point,
            other_connection_point,
            spring_constant,
            rest_length,
        }
    }
}

impl ForceGenerator for Spring {
    fn update_force(&self, rigid_body: &mut super::RigidBody, _dt: f64) {
        if rigid_body.is_static {
            return;
        }

        // Calculate the two ends in world space
        let lws = rigid_body.position + rigid_body.orientation * self.local_connection_point;
        let ows = self.other.position + self.other.orientation * self.other_connection_point;

        // Calculate the vector of the spring
        let force = lws - ows;

        // Calculate the magnitude of the force
        let magnitude = force.magnitude();
        if magnitude == 0.0 {
            return; // Avoid division by zero
        }

        // Calculate the spring force
        let spring_force = -self.spring_constant * (magnitude - self.rest_length);

        // Calculate the direction of the force
        let force_direction = force / magnitude;

        // Apply the force
        rigid_body.add_force_at_point(force_direction * spring_force, lws);
        self.other.add_force_at_point(-force_direction * spring_force, ows);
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
        Self::new(max_depth, volume, water_height, 1000.0) // kg/m³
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

        let mut force = Vec3::zeros();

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

/// Aero drag force generator
pub struct Aero {
    pub tensor: tpt_core::Mat3,
    pub position: Vec3,
    pub wind_speed: Vec3,
}

impl Aero {
    pub fn new(tensor: tpt_core::Mat3, position: Vec3, wind_speed: Vec3) -> Self {
        Self {
            tensor,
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

        // Calculate the force in world coordinates
        let mut force = self.tensor * velocity;
        force = rigid_body.orientation * force;

        rigid_body.add_force_at_point(force, self.position);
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
        self.registrations.retain(|reg| !std::ptr::eq(reg.rigid_body as *const _, rigid_body as *const _));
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
    fn update(&mut self, _world: &mut World, dt: f64) -> tpt_core::Result<()> {
        self.registry.update_forces(dt);
        Ok(())
    }
}
