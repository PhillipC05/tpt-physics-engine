//! Astrophysics Simulation Module
//!
//! This module provides comprehensive astrophysical simulation including:
//! - N-body gravity simulation with gravitational interactions
//! - Orbital mechanics and Kepler's laws
//! - Stellar evolution models
//! - Cosmological expansion and dark matter approximation
//! - Galactic dynamics and structure formation

use tpt_core::Vec2;
use std::f64::consts::PI;

/// Gravitational body (star, planet, etc.) for N-body simulation
#[derive(Debug, Clone)]
pub struct GravitationalBody {
    /// Position
    pub position: Vec2,
    /// Velocity
    pub velocity: Vec2,
    /// Acceleration
    pub acceleration: Vec2,
    /// Mass
    pub mass: f64,
    /// Radius (for collision detection)
    pub radius: f64,
    /// Body type
    pub body_type: BodyType,
    /// Unique identifier
    pub id: u64,
    /// Age of the body (for stellar evolution)
    pub age: f64,
    /// Luminosity (for stars)
    pub luminosity: f64,
    /// Temperature (for stars)
    pub temperature: f64,
}

impl GravitationalBody {
    /// Create a new gravitational body
    pub fn new(position: Vec2, velocity: Vec2, mass: f64, radius: f64, body_type: BodyType) -> Self {
        Self {
            position,
            velocity,
            acceleration: Vec2::zeros(),
            mass,
            radius,
            body_type,
            id: 0,
            age: 0.0,
            luminosity: 0.0,
            temperature: 0.0,
        }
    }

    /// Calculate gravitational force between this body and another
    pub fn gravitational_force(&self, other: &GravitationalBody) -> Vec2 {
        let r = other.position - self.position;
        let distance_squared = r.magnitude_squared();

        if distance_squared < 1e-10 {
            return Vec2::zeros(); // Avoid singularity
        }

        let distance = distance_squared.sqrt();
        let force_magnitude = self.gravitational_constant() * self.mass * other.mass / distance_squared;
        let force_direction = r / distance;

        force_direction * force_magnitude
    }

    /// Get gravitational constant (can be modified for different scales)
    pub fn gravitational_constant(&self) -> f64 {
        // Standard gravitational constant: 6.67430e-11 m³ kg⁻¹ s⁻²
        // Scaled for astronomical simulations
        6.67430e-11
    }

    /// Calculate orbital velocity for circular orbit around another body
    pub fn orbital_velocity(&self, central_mass: f64, orbital_radius: f64) -> f64 {
        (self.gravitational_constant() * central_mass / orbital_radius).sqrt()
    }

    /// Calculate escape velocity from this body
    pub fn escape_velocity(&self, distance: f64) -> f64 {
        (2.0 * self.gravitational_constant() * self.mass / distance).sqrt()
    }

    /// Update position using velocity Verlet integration
    pub fn update_position(&mut self, dt: f64) {
        self.position += self.velocity * dt + self.acceleration * dt * dt * 0.5;
    }

    /// Update velocity using acceleration
    pub fn update_velocity(&mut self, dt: f64) {
        self.velocity += self.acceleration * dt;
    }

    /// Apply force to body (F = ma => a = F/m)
    pub fn apply_force(&mut self, force: Vec2) {
        self.acceleration = force / self.mass;
    }

    /// Calculate kinetic energy
    pub fn kinetic_energy(&self) -> f64 {
        0.5 * self.mass * self.velocity.magnitude_squared()
    }

    /// Calculate gravitational potential energy with respect to another body
    pub fn gravitational_potential_energy(&self, other: &GravitationalBody) -> f64 {
        let r = (other.position - self.position).magnitude();
        if r < 1e-10 {
            return 0.0;
        }
        -self.gravitational_constant() * self.mass * other.mass / r
    }
}

/// Types of celestial bodies
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BodyType {
    /// Star
    Star,
    /// Planet
    Planet,
    /// Moon/satellite
    Moon,
    /// Asteroid
    Asteroid,
    /// Comet
    Comet,
    /// Black hole
    BlackHole,
    /// Dark matter particle
    DarkMatter,
}

/// N-body gravitational simulation
pub struct NBodySimulation {
    /// Gravitational bodies
    pub bodies: Vec<GravitationalBody>,
    /// Gravitational constant
    pub g_constant: f64,
    /// Time step
    pub time_step: f64,
    /// Current simulation time
    pub current_time: f64,
    /// Softening parameter (Plummer softening)
    pub softening: f64,
    /// Use Barnes-Hut algorithm
    pub use_barnes_hut: bool,
    /// Barnes-Hut theta parameter
    pub barnes_hut_theta: f64,
}

impl NBodySimulation {
    /// Create a new N-body simulation
    pub fn new() -> Self {
        Self {
            bodies: Vec::new(),
            g_constant: 6.67430e-11,
            time_step: 86400.0, // 1 day in seconds
            current_time: 0.0,
            softening: 1e6, // 1000 km softening
            use_barnes_hut: false,
            barnes_hut_theta: 0.5,
        }
    }

    /// Add a gravitational body
    pub fn add_body(&mut self, body: GravitationalBody) {
        self.bodies.push(body);
    }

    /// Calculate total gravitational force on a body
    pub fn calculate_gravitational_force(&self, index: usize) -> Vec2 {
        let mut total_force = Vec2::zeros();
        let body = &self.bodies[index];

        for (i, other) in self.bodies.iter().enumerate() {
            if i != index {
                let r = other.position - body.position;
                let distance_squared = r.magnitude_squared();
                let distance = distance_squared.sqrt();

                // Plummer softening to avoid singularities
                let softened_distance = (distance_squared + self.softening * self.softening).sqrt();

                let force_magnitude = self.g_constant * body.mass * other.mass / (softened_distance * softened_distance * softened_distance);
                let force_direction = r / distance;

                total_force += force_direction * force_magnitude;
            }
        }

        total_force
    }

    /// Update simulation using velocity Verlet integration
    pub fn update_verlet(&mut self) {
        // Calculate accelerations at current positions
        let mut accelerations = vec![Vec2::zeros(); self.bodies.len()];

        for i in 0..self.bodies.len() {
            accelerations[i] = self.calculate_gravitational_force(i) / self.bodies[i].mass;
        }

        // Update positions and velocities
        for i in 0..self.bodies.len() {
            let body = &mut self.bodies[i];

            // Store current acceleration
            let current_acceleration = body.acceleration;

            // Update position: x(t+dt) = x(t) + v(t)*dt + 0.5*a(t)*dt²
            body.update_position(self.time_step);

            // Calculate new acceleration at new position
            let new_acceleration = accelerations[i];

            // Update velocity: v(t+dt) = v(t) + 0.5*(a(t) + a(t+dt))*dt
            body.velocity += 0.5 * (current_acceleration + new_acceleration) * self.time_step;

            // Update acceleration
            body.acceleration = new_acceleration;
        }

        self.current_time += self.time_step;
    }

    /// Update simulation using simple Euler integration
    pub fn update_euler(&mut self) {
        for i in 0..self.bodies.len() {
            let force = self.calculate_gravitational_force(i);
            self.bodies[i].apply_force(force);
            self.bodies[i].update_velocity(self.time_step);
            self.bodies[i].update_position(self.time_step);
        }

        self.current_time += self.time_step;
    }

    /// Calculate total energy of the system
    pub fn total_energy(&self) -> f64 {
        let mut kinetic_energy = 0.0;
        let mut potential_energy = 0.0;

        // Calculate kinetic energy
        for body in &self.bodies {
            kinetic_energy += body.kinetic_energy();
        }

        // Calculate potential energy (sum of pairwise interactions)
        for i in 0..self.bodies.len() {
            for j in (i + 1)..self.bodies.len() {
                potential_energy += self.bodies[i].gravitational_potential_energy(&self.bodies[j]);
            }
        }

        kinetic_energy + potential_energy
    }

    /// Calculate center of mass
    pub fn center_of_mass(&self) -> Vec2 {
        let mut total_mass = 0.0;
        let mut weighted_position = Vec2::zeros();

        for body in &self.bodies {
            total_mass += body.mass;
            weighted_position += body.position * body.mass;
        }

        if total_mass > 0.0 {
            weighted_position / total_mass
        } else {
            Vec2::zeros()
        }
    }

    /// Calculate total momentum
    pub fn total_momentum(&self) -> Vec2 {
        let mut total_momentum = Vec2::zeros();

        for body in &self.bodies {
            total_momentum += body.velocity * body.mass;
        }

        total_momentum
    }

    /// Remove bodies that have collided
    pub fn handle_collisions(&mut self) {
        let mut to_remove = Vec::new();

        for i in 0..self.bodies.len() {
            for j in (i + 1)..self.bodies.len() {
                let body1 = &self.bodies[i];
                let body2 = &self.bodies[j];

                let distance = (body2.position - body1.position).magnitude();
                let combined_radius = body1.radius + body2.radius;

                if distance < combined_radius {
                    // Collision detected - merge bodies
                    to_remove.push((i, j));
                }
            }
        }

        // Process collisions (simplified: larger body absorbs smaller)
        for (i, j) in to_remove.into_iter().rev() {
            if i < self.bodies.len() && j < self.bodies.len() {
                let body1 = self.bodies.remove(j); // Remove second body
                let body2 = &mut self.bodies[i];   // Modify first body

                // Conservation of mass and momentum
                let total_mass = body1.mass + body2.mass;
                let new_velocity = (body1.velocity * body1.mass + body2.velocity * body2.mass) / total_mass;
                let new_position = (body1.position * body1.mass + body2.position * body2.mass) / total_mass;

                body2.mass = total_mass;
                body2.velocity = new_velocity;
                body2.position = new_position;
                body2.radius = (body1.radius.powi(3) + body2.radius.powi(3)).cbrt(); // Volume conservation
            }
        }
    }
}

/// Orbital mechanics utilities
pub struct OrbitalMechanics {
    /// Central body mass
    pub central_mass: f64,
    /// Gravitational constant
    pub g_constant: f64,
}

impl OrbitalMechanics {
    /// Create a new orbital mechanics calculator
    pub fn new(central_mass: f64) -> Self {
        Self {
            central_mass,
            g_constant: 6.67430e-11,
        }
    }

    /// Calculate orbital period using Kepler's third law
    pub fn orbital_period(&self, semi_major_axis: f64) -> f64 {
        2.0 * PI * (semi_major_axis.powi(3) / (self.g_constant * self.central_mass)).sqrt()
    }

    /// Calculate semi-major axis from orbital period
    pub fn semi_major_axis_from_period(&self, period: f64) -> f64 {
        (self.g_constant * self.central_mass * period * period / (4.0 * PI * PI)).cbrt()
    }

    /// Calculate orbital velocity at given radius
    pub fn orbital_velocity(&self, radius: f64) -> f64 {
        (self.g_constant * self.central_mass / radius).sqrt()
    }

    /// Calculate escape velocity at given radius
    pub fn escape_velocity(&self, radius: f64) -> f64 {
        (2.0 * self.g_constant * self.central_mass / radius).sqrt()
    }

    /// Calculate Hill sphere radius (sphere of gravitational influence)
    pub fn hill_sphere_radius(&self, satellite_mass: f64, orbital_radius: f64) -> f64 {
        orbital_radius * (satellite_mass / (3.0 * self.central_mass)).cbrt()
    }

    /// Calculate Roche limit (tidal disruption distance)
    pub fn roche_limit(&self, satellite_density: f64, primary_density: f64, satellite_radius: f64) -> f64 {
        satellite_radius * (2.0 * primary_density / satellite_density).cbrt()
    }

    /// Calculate orbital elements from position and velocity
    pub fn orbital_elements(&self, position: Vec2, velocity: Vec2) -> OrbitalElements {
        let r = position.magnitude();
        let v = velocity.magnitude();

        // Specific angular momentum
        let h = position.x * velocity.y - position.y * velocity.x;

        // Eccentricity vector
        let eccentricity_vector = ((v * v - self.g_constant * self.central_mass / r) * position
                                 - (position.x * velocity.x + position.y * velocity.y) * velocity)
                                / (self.g_constant * self.central_mass);

        let eccentricity = eccentricity_vector.magnitude();

        // Semi-major axis
        let semi_major_axis = self.g_constant * self.central_mass / (2.0 * self.g_constant * self.central_mass / r - v * v);

        // Inclination (simplified for 2D - assume equatorial)
        let inclination = 0.0;

        // Argument of periapsis
        let argument_periapsis = if eccentricity > 1e-10 {
            eccentricity_vector.y.atan2(eccentricity_vector.x)
        } else {
            0.0
        };

        OrbitalElements {
            semi_major_axis,
            eccentricity,
            inclination,
            argument_periapsis,
            angular_momentum: h,
        }
    }
}

/// Orbital elements structure
#[derive(Debug, Clone)]
pub struct OrbitalElements {
    /// Semi-major axis
    pub semi_major_axis: f64,
    /// Eccentricity
    pub eccentricity: f64,
    /// Inclination (radians)
    pub inclination: f64,
    /// Argument of periapsis (radians)
    pub argument_periapsis: f64,
    /// Specific angular momentum
    pub angular_momentum: f64,
}

/// Stellar evolution model
pub struct StellarEvolution {
    /// Initial mass of the star (solar masses)
    pub initial_mass: f64,
    /// Current mass (solar masses)
    pub current_mass: f64,
    /// Age of the star (years)
    pub age: f64,
    /// Evolutionary stage
    pub stage: StellarStage,
    /// Luminosity (solar luminosities)
    pub luminosity: f64,
    /// Effective temperature (K)
    pub temperature: f64,
    /// Radius (solar radii)
    pub radius: f64,
}

impl StellarEvolution {
    /// Create a new star with given initial mass
    pub fn new(initial_mass: f64) -> Self {
        let (stage, luminosity, temperature, radius) = Self::initial_properties(initial_mass);

        Self {
            initial_mass,
            current_mass: initial_mass,
            age: 0.0,
            stage,
            luminosity,
            temperature,
            radius,
        }
    }

    /// Get initial properties based on mass
    fn initial_properties(mass: f64) -> (StellarStage, f64, f64, f64) {
        if mass < 0.08 {
            // Brown dwarf
            (StellarStage::BrownDwarf, 1e-6, 500.0, 0.1)
        } else if mass < 0.5 {
            // Red dwarf
            (StellarStage::MainSequence, mass.powi(3), 3500.0, mass.powi(4))
        } else if mass < 1.0 {
            // Sun-like star
            (StellarStage::MainSequence, mass.powi(3), 5772.0, mass.powi(2))
        } else if mass < 8.0 {
            // Massive main sequence star
            (StellarStage::MainSequence, mass.powi(3), 10000.0 + 5000.0 * (mass - 1.0), mass.powi(2))
        } else {
            // Very massive star
            (StellarStage::MainSequence, mass.powi(3), 20000.0, mass.powi(2))
        }
    }

    /// Evolve star for given time period
    pub fn evolve(&mut self, dt_years: f64) {
        self.age += dt_years;

        // Simplified evolution model
        match self.stage {
            StellarStage::MainSequence => {
                // Main sequence lifetime scales as M^(-3)
                let main_sequence_lifetime = 10e9 * self.initial_mass.powi(-3); // years

                if self.age > main_sequence_lifetime {
                    if self.initial_mass < 0.5 {
                        // Low mass stars become white dwarfs
                        self.stage = StellarStage::WhiteDwarf;
                        self.luminosity = 0.01;
                        self.temperature = 10000.0;
                        self.radius = 0.01;
                    } else if self.initial_mass < 8.0 {
                        // Sun-like stars become red giants then white dwarfs
                        self.stage = StellarStage::RedGiant;
                        self.luminosity = 1000.0;
                        self.temperature = 3000.0;
                        self.radius = 100.0;
                    } else {
                        // Massive stars become supernovae
                        self.stage = StellarStage::Supernova;
                        self.luminosity = 1e9;
                        self.temperature = 100000.0;
                        self.radius = 1000.0;
                    }
                }
            }
            StellarStage::RedGiant => {
                // Red giant phase lasts about 1% of main sequence lifetime
                let rg_lifetime = 10e9 * self.initial_mass.powi(-3) * 0.01;

                if self.age > 10e9 * self.initial_mass.powi(-3) + rg_lifetime {
                    self.stage = StellarStage::WhiteDwarf;
                    self.luminosity = 0.01;
                    self.temperature = 10000.0;
                    self.radius = 0.01;
                }
            }
            StellarStage::Supernova => {
                // Supernova is brief
                if self.age > 10e9 * self.initial_mass.powi(-3) + 1000.0 {
                    self.stage = StellarStage::NeutronStar;
                    self.luminosity = 1e-6;
                    self.temperature = 1e6;
                    self.radius = 0.00001;
                }
            }
            _ => {} // Other stages are terminal
        }
    }

    /// Calculate stellar wind mass loss rate
    pub fn mass_loss_rate(&self) -> f64 {
        match self.stage {
            StellarStage::MainSequence => {
                // Solar wind-like mass loss
                1e-14 * self.current_mass // Solar masses per year
            }
            StellarStage::RedGiant => {
                // Enhanced mass loss
                1e-8 * self.current_mass
            }
            StellarStage::Supernova => {
                // Massive mass loss
                0.1 * self.current_mass // 10% of mass lost in supernova
            }
            _ => 0.0
        }
    }
}

/// Stellar evolutionary stages
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StellarStage {
    /// Brown dwarf (failed star)
    BrownDwarf,
    /// Main sequence star
    MainSequence,
    /// Red giant
    RedGiant,
    /// White dwarf
    WhiteDwarf,
    /// Neutron star
    NeutronStar,
    /// Black hole
    BlackHole,
    /// Supernova
    Supernova,
}

/// Cosmological expansion model
pub struct CosmologicalExpansion {
    /// Hubble constant (km/s/Mpc)
    pub hubble_constant: f64,
    /// Matter density parameter
    pub omega_matter: f64,
    /// Dark energy density parameter
    pub omega_lambda: f64,
    /// Radiation density parameter
    pub omega_radiation: f64,
    /// Current scale factor
    pub scale_factor: f64,
    /// Current time (Gyr)
    pub current_time: f64,
}

impl CosmologicalExpansion {
    /// Create a standard Lambda-CDM cosmology
    pub fn lambda_cdm() -> Self {
        Self {
            hubble_constant: 70.0, // km/s/Mpc
            omega_matter: 0.3,
            omega_lambda: 0.7,
            omega_radiation: 5e-5,
            scale_factor: 1.0,
            current_time: 13.8, // Age of universe in Gyr
        }
    }

    /// Calculate Hubble parameter at current time
    pub fn hubble_parameter(&self) -> f64 {
        let h0 = self.hubble_constant / 100.0; // Convert to h units
        let omega_total = self.omega_matter + self.omega_lambda + self.omega_radiation;

        h0 * (self.omega_matter * self.scale_factor.powi(-3) +
              self.omega_radiation * self.scale_factor.powi(-4) +
              self.omega_lambda +
              (1.0 - omega_total) * self.scale_factor.powi(-2)).sqrt()
    }

    /// Calculate age of universe for given scale factor
    pub fn age_of_universe(&self, a: f64) -> f64 {
        // Simplified calculation - in practice requires numerical integration
        let h0_gyr = self.hubble_constant * 9.77813; // Convert to Gyr^-1
        let integral = (0.5 * (1.0 / a.sqrt() - 1.0)).ln(); // Very simplified

        1.0 / h0_gyr * integral
    }

    /// Calculate comoving distance
    pub fn comoving_distance(&self, redshift: f64) -> f64 {
        let a = 1.0 / (1.0 + redshift);
        // Simplified: ∫ da / (a² H(a))
        let h0_c = 299792.458 / self.hubble_constant; // c/H0 in Mpc
        h0_c * (redshift - 0.5 * redshift * redshift) // Very simplified
    }

    /// Calculate luminosity distance
    pub fn luminosity_distance(&self, redshift: f64) -> f64 {
        let comoving = self.comoving_distance(redshift);
        comoving * (1.0 + redshift)
    }

    /// Calculate angular diameter distance
    pub fn angular_diameter_distance(&self, redshift: f64) -> f64 {
        let comoving = self.comoving_distance(redshift);
        comoving / (1.0 + redshift)
    }
}

/// Dark matter halo model
pub struct DarkMatterHalo {
    /// Halo mass (solar masses)
    pub mass: f64,
    /// Virial radius (kpc)
    pub virial_radius: f64,
    /// Concentration parameter
    pub concentration: f64,
    /// Halo type
    pub halo_type: HaloType,
}

impl DarkMatterHalo {
    /// Create an NFW dark matter halo
    pub fn nfw(mass: f64, concentration: f64) -> Self {
        let virial_radius = (mass / (4.0 * PI / 3.0 * 200.0 * 2.775e-8)).cbrt() * 1000.0; // kpc

        Self {
            mass,
            virial_radius,
            concentration,
            halo_type: HaloType::NFW,
        }
    }

    /// Calculate density at radius (NFW profile)
    pub fn density_at_radius(&self, radius: f64) -> f64 {
        match self.halo_type {
            HaloType::NFW => {
                let r_s = self.virial_radius / self.concentration;
                let rho_s = self.mass / (4.0 * PI * r_s.powi(3) *
                        ((r_s / (r_s + self.virial_radius)).ln() - self.virial_radius / (r_s + self.virial_radius)));

                rho_s / ((radius / r_s) * (1.0 + radius / r_s).powi(2))
            }
            HaloType::Isothermal => {
                let sigma_v = (self.mass * 4.3e-6 / self.virial_radius).sqrt(); // km/s
                (sigma_v * sigma_v) / (4.0 * PI * 4.3e-6 * radius * radius)
            }
        }
    }

    /// Calculate circular velocity at radius
    pub fn circular_velocity(&self, radius: f64) -> f64 {
        let enclosed_mass = self.enclosed_mass(radius);
        (4.3e-6 * enclosed_mass / radius).sqrt() // km/s
    }

    /// Calculate enclosed mass within radius
    pub fn enclosed_mass(&self, radius: f64) -> f64 {
        match self.halo_type {
            HaloType::NFW => {
                let r_s = self.virial_radius / self.concentration;
                let x = radius / r_s;

                self.mass * ((r_s / (r_s + self.virial_radius)).ln() - self.virial_radius / (r_s + self.virial_radius)) /
                           ((r_s / (r_s + radius)).ln() - radius / (r_s + radius))
            }
            HaloType::Isothermal => {
                self.mass * radius / self.virial_radius
            }
        }
    }

    /// Calculate rotation curve
    pub fn rotation_curve(&self, radii: &[f64]) -> Vec<f64> {
        radii.iter().map(|&r| self.circular_velocity(r)).collect()
    }
}

/// Dark matter halo types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HaloType {
    /// Navarro-Frenk-White profile
    NFW,
    /// Isothermal sphere
    Isothermal,
}
