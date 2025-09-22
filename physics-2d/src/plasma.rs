//! Plasma Physics Simulation Module
//!
//! This module provides comprehensive plasma physics simulation including:
//! - Particle-in-Cell (PIC) method for kinetic plasma simulation
//! - Magnetohydrodynamics (MHD) for fluid plasma approximation
//! - Plasma-material interaction modeling
//! - Debye shielding and collective effects
//! - Plasma instabilities and wave phenomena

use tpt_core::Vec2;

/// Charged particle species in plasma
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleSpecies {
    /// Electrons (negative charge)
    Electron,
    /// Positive ions (various species)
    Ion,
    /// Neutral particles
    Neutral,
    /// Custom species with charge and mass
    Custom { charge: f64, mass: f64 },
}

impl ParticleSpecies {
    /// Get charge of the species in elementary charge units
    pub fn charge(&self) -> f64 {
        match self {
            ParticleSpecies::Electron => -1.0,
            ParticleSpecies::Ion => 1.0, // Assuming singly ionized
            ParticleSpecies::Neutral => 0.0,
            ParticleSpecies::Custom { charge, .. } => *charge,
        }
    }

    /// Get mass of the species in electron mass units
    pub fn mass(&self) -> f64 {
        match self {
            ParticleSpecies::Electron => 1.0,
            ParticleSpecies::Ion => 1836.0, // Proton mass in electron masses
            ParticleSpecies::Neutral => 1836.0, // Assume proton mass
            ParticleSpecies::Custom { mass, .. } => *mass,
        }
    }
}

/// Plasma particle for PIC simulations
#[derive(Debug, Clone)]
pub struct PlasmaParticle {
    /// Position
    pub position: Vec2,
    /// Velocity
    pub velocity: Vec2,
    /// Species type
    pub species: ParticleSpecies,
    /// Particle weight (for statistical weighting)
    pub weight: f64,
    /// Unique identifier
    pub id: u64,
}

impl PlasmaParticle {
    /// Create a new plasma particle
    pub fn new(position: Vec2, velocity: Vec2, species: ParticleSpecies) -> Self {
        Self {
            position,
            velocity,
            species,
            weight: 1.0,
            id: 0,
        }
    }

    /// Calculate charge of this particle
    pub fn charge(&self) -> f64 {
        self.species.charge() * self.weight
    }

    /// Calculate mass of this particle
    pub fn mass(&self) -> f64 {
        self.species.mass() * self.weight
    }

    /// Update particle position using velocity
    pub fn update_position(&mut self, dt: f64) {
        self.position += self.velocity * dt;
    }

    /// Apply force to particle (F = ma => a = F/m)
    pub fn apply_force(&mut self, force: Vec2, dt: f64) {
        let acceleration = force / self.mass();
        self.velocity += acceleration * dt;
    }
}

/// Grid cell for PIC method
#[derive(Debug, Clone)]
pub struct PICCell {
    /// Electric field at cell center
    pub electric_field: Vec2,
    /// Magnetic field at cell center
    pub magnetic_field: Vec2,
    /// Charge density
    pub charge_density: f64,
    /// Current density
    pub current_density: Vec2,
    /// Number density of each species
    pub number_density: std::collections::HashMap<ParticleSpecies, f64>,
    /// Potential (for Poisson equation)
    pub potential: f64,
}

impl PICCell {
    /// Create a new PIC cell
    pub fn new() -> Self {
        Self {
            electric_field: Vec2::zeros(),
            magnetic_field: Vec2::zeros(),
            charge_density: 0.0,
            current_density: Vec2::zeros(),
            number_density: std::collections::HashMap::new(),
            potential: 0.0,
        }
    }
}

/// Particle-in-Cell (PIC) plasma solver
pub struct PICSolver {
    /// Simulation grid
    pub grid: Vec<Vec<PICCell>>,
    /// Plasma particles
    pub particles: Vec<PlasmaParticle>,
    /// Grid dimensions
    pub width: usize,
    pub height: usize,
    /// Cell size
    pub cell_size: f64,
    /// Time step
    pub time_step: f64,
    /// Debye length (plasma parameter)
    pub debye_length: f64,
    /// Plasma frequency
    pub plasma_frequency: f64,
    /// Grid bounds
    pub min_bounds: Vec2,
    pub max_bounds: Vec2,
}

impl PICSolver {
    /// Create a new PIC solver
    pub fn new(width: usize, height: usize, cell_size: f64, min_bounds: Vec2) -> Self {
        let max_bounds = min_bounds + Vec2::new(width as f64 * cell_size, height as f64 * cell_size);

        let mut grid = vec![vec![PICCell::new(); height]; width];

        Self {
            grid,
            particles: Vec::new(),
            width,
            height,
            cell_size,
            time_step: 1e-12, // Very small time step for plasma
            debye_length: 1e-4, // 0.1 mm typical
            plasma_frequency: 1e9, // 1 GHz typical
            min_bounds,
            max_bounds,
        }
    }

    /// Add a plasma particle
    pub fn add_particle(&mut self, particle: PlasmaParticle) {
        self.particles.push(particle);
    }

    /// Convert world position to grid coordinates
    pub fn world_to_grid(&self, position: Vec2) -> (isize, isize) {
        let local_pos = position - self.min_bounds;
        let i = (local_pos.x / self.cell_size).floor() as isize;
        let j = (local_pos.y / self.cell_size).floor() as isize;
        (i, j)
    }

    /// Convert grid coordinates to world position
    pub fn grid_to_world(&self, i: usize, j: usize) -> Vec2 {
        self.min_bounds + Vec2::new(
            (i as f64 + 0.5) * self.cell_size,
            (j as f64 + 0.5) * self.cell_size,
        )
    }

    /// Check if grid coordinates are valid
    pub fn is_valid_cell(&self, i: isize, j: isize) -> bool {
        i >= 0 && i < self.width as isize && j >= 0 && j < self.height as isize
    }

    /// Deposit particle charges to grid (charge assignment)
    pub fn deposit_charges(&mut self) {
        // Reset grid charge densities
        for i in 0..self.width {
            for j in 0..self.height {
                self.grid[i][j].charge_density = 0.0;
                self.grid[i][j].number_density.clear();
            }
        }

        // Deposit charges using cloud-in-cell (CIC) method
        for particle in &self.particles {
            let (i, j) = self.world_to_grid(particle.position);

            if !self.is_valid_cell(i, j) {
                continue;
            }

            let i = i as usize;
            let j = j as usize;

            // Simple nearest-grid-point assignment (can be upgraded to CIC)
            self.grid[i][j].charge_density += particle.charge();

            // Update number density
            let count = self.grid[i][j].number_density.entry(particle.species).or_insert(0.0);
            *count += particle.weight;
        }
    }

    /// Deposit particle currents to grid
    pub fn deposit_currents(&mut self) {
        // Reset grid current densities
        for i in 0..self.width {
            for j in 0..self.height {
                self.grid[i][j].current_density = Vec2::zeros();
            }
        }

        // Deposit currents
        for particle in &self.particles {
            let (i, j) = self.world_to_grid(particle.position);

            if !self.is_valid_cell(i, j) {
                continue;
            }

            let i = i as usize;
            let j = j as usize;

            // Current density J = sum(q * v)
            self.grid[i][j].current_density += particle.velocity * particle.charge();
        }
    }

    /// Solve Poisson equation for electric potential
    pub fn solve_poisson(&mut self, max_iterations: usize, tolerance: f64) {
        let epsilon_0 = 8.85e-12; // Permittivity of free space

        for _ in 0..max_iterations {
            let mut max_error = 0.0;

            for i in 1..self.width - 1 {
                for j in 1..self.height - 1 {
                    // Get neighboring potentials
                    let phi_left = self.grid[i - 1][j].potential;
                    let phi_right = self.grid[i + 1][j].potential;
                    let phi_bottom = self.grid[i][j - 1].potential;
                    let phi_top = self.grid[i][j + 1].potential;

                    // Poisson equation: ∇²φ = -ρ/ε₀
                    let rho = self.grid[i][j].charge_density;
                    let new_potential = (phi_left + phi_right + phi_bottom + phi_top - rho / epsilon_0 * self.cell_size * self.cell_size) / 4.0;

                    let error = (new_potential - self.grid[i][j].potential).abs();
                    max_error = max_error.max(error);

                    self.grid[i][j].potential = new_potential;
                }
            }

            if max_error < tolerance {
                break;
            }
        }

        // Calculate electric field from potential: E = -∇φ
        for i in 1..self.width - 1 {
            for j in 1..self.height - 1 {
                let dphi_dx = (self.grid[i + 1][j].potential - self.grid[i - 1][j].potential) / (2.0 * self.cell_size);
                let dphi_dy = (self.grid[i][j + 1].potential - self.grid[i][j - 1].potential) / (2.0 * self.cell_size);

                self.grid[i][j].electric_field = Vec2::new(-dphi_dx, -dphi_dy);
            }
        }
    }

    /// Interpolate electric field to particle positions
    pub fn interpolate_fields_to_particles(&self) -> Vec<Vec2> {
        let mut electric_fields = Vec::new();

        for particle in &self.particles {
            let (i, j) = self.world_to_grid(particle.position);

            if !self.is_valid_cell(i, j) {
                electric_fields.push(Vec2::zeros());
                continue;
            }

            let i = i as usize;
            let j = j as usize;

            // Simple nearest-grid-point interpolation (can be upgraded to CIC)
            electric_fields.push(self.grid[i][j].electric_field);
        }

        electric_fields
    }

    /// Push particles using electromagnetic forces
    pub fn push_particles(&mut self, electric_fields: &[Vec2]) {
        let q_over_m_electron = -1.602e-19 / 9.109e-31; // Charge/mass ratio for electrons
        let q_over_m_ion = 1.602e-19 / 1.673e-27; // Charge/mass ratio for protons

        for (i, particle) in self.particles.iter_mut().enumerate() {
            if i >= electric_fields.len() {
                continue;
            }

            let e_field = electric_fields[i];

            // Lorentz force: F = q(E + v × B)
            // For now, ignore magnetic field contribution
            let force = e_field * particle.species.charge().abs() * 1.602e-19; // Scale to SI units

            // Get charge-to-mass ratio
            let q_over_m = match particle.species {
                ParticleSpecies::Electron => q_over_m_electron,
                ParticleSpecies::Ion => q_over_m_ion,
                _ => 0.0,
            };

            // Acceleration: a = (q/m) * E
            let acceleration = e_field * q_over_m.abs();

            // Update velocity (simple Euler integration)
            particle.velocity += acceleration * self.time_step;

            // Update position
            particle.update_position(self.time_step);
        }
    }

    /// Apply periodic boundary conditions
    pub fn apply_periodic_boundaries(&mut self) {
        for particle in &mut self.particles {
            // X boundaries
            if particle.position.x < self.min_bounds.x {
                particle.position.x = self.max_bounds.x - (self.min_bounds.x - particle.position.x);
            } else if particle.position.x > self.max_bounds.x {
                particle.position.x = self.min_bounds.x + (particle.position.x - self.max_bounds.x);
            }

            // Y boundaries
            if particle.position.y < self.min_bounds.y {
                particle.position.y = self.max_bounds.y - (self.min_bounds.y - particle.position.y);
            } else if particle.position.y > self.max_bounds.y {
                particle.position.y = self.min_bounds.y + (particle.position.y - self.max_bounds.y);
            }
        }
    }

    /// Update the PIC simulation
    pub fn update(&mut self) {
        // 1. Deposit charges and currents to grid
        self.deposit_charges();
        self.deposit_currents();

        // 2. Solve for electric field
        self.solve_poisson(100, 1e-6);

        // 3. Interpolate fields to particles
        let electric_fields = self.interpolate_fields_to_particles();

        // 4. Push particles
        self.push_particles(&electric_fields);

        // 5. Apply boundary conditions
        self.apply_periodic_boundaries();
    }

    /// Calculate plasma parameters
    pub fn calculate_plasma_parameters(&self) -> PlasmaParameters {
        let mut total_electrons = 0.0;
        let mut total_ions = 0.0;
        let mut total_charge = 0.0;

        for particle in &self.particles {
            match particle.species {
                ParticleSpecies::Electron => total_electrons += particle.weight,
                ParticleSpecies::Ion => total_ions += particle.weight,
                _ => {}
            }
            total_charge += particle.charge();
        }

        let volume = (self.max_bounds.x - self.min_bounds.x) * (self.max_bounds.y - self.min_bounds.y);
        let electron_density = total_electrons / volume;
        let ion_density = total_ions / volume;

        // Debye length: λ_D = sqrt(ε₀ kT / (n e²))
        let k = 1.381e-23; // Boltzmann constant
        let t_electron = 1e6; // Assume 1 MK electron temperature
        let debye_length = ((8.85e-12 * k * t_electron) / (electron_density * 1.602e-19 * 1.602e-19)).sqrt();

        // Plasma frequency: ω_pe = sqrt(n e² / (ε₀ m_e))
        let plasma_frequency = ((electron_density * 1.602e-19 * 1.602e-19) / (8.85e-12 * 9.109e-31)).sqrt();

        PlasmaParameters {
            electron_density,
            ion_density,
            total_charge,
            debye_length,
            plasma_frequency,
            quasi_neutrality: (total_electrons - total_ions).abs() / total_electrons,
        }
    }
}

/// Plasma parameters structure
#[derive(Debug, Clone)]
pub struct PlasmaParameters {
    /// Electron number density (m⁻³)
    pub electron_density: f64,
    /// Ion number density (m⁻³)
    pub ion_density: f64,
    /// Total charge imbalance
    pub total_charge: f64,
    /// Debye length (m)
    pub debye_length: f64,
    /// Plasma frequency (rad/s)
    pub plasma_frequency: f64,
    /// Quasi-neutrality parameter (should be << 1)
    pub quasi_neutrality: f64,
}

/// Magnetohydrodynamics (MHD) solver for plasma
pub struct MHDSolver {
    /// Mass density
    pub density: Vec<Vec<f64>>,
    /// Velocity field
    pub velocity: Vec<Vec<Vec2>>,
    /// Magnetic field
    pub magnetic_field: Vec<Vec<Vec2>>,
    /// Pressure
    pub pressure: Vec<Vec<f64>>,
    /// Temperature
    pub temperature: Vec<Vec<f64>>,

    /// Grid dimensions
    pub width: usize,
    pub height: usize,
    /// Cell size
    pub cell_size: f64,
    /// Time step
    pub time_step: f64,
    /// Adiabatic index (γ)
    pub gamma: f64,
}

impl MHDSolver {
    /// Create a new MHD solver
    pub fn new(width: usize, height: usize, cell_size: f64) -> Self {
        let density = vec![vec![1.0; height]; width];
        let velocity = vec![vec![Vec2::zeros(); height]; width];
        let magnetic_field = vec![vec![Vec2::zeros(); height]; width];
        let pressure = vec![vec![1.0; height]; width];
        let temperature = vec![vec![1.0; height]; width];

        Self {
            density,
            velocity,
            magnetic_field,
            pressure,
            temperature,
            width,
            height,
            cell_size,
            time_step: 1e-6,
            gamma: 5.0 / 3.0, // Monatomic gas
        }
    }

    /// Update MHD equations
    pub fn update(&mut self) {
        // Simplified MHD update (full implementation would include:
        // 1. Continuity equation: ∂ρ/∂t + ∇·(ρv) = 0
        // 2. Momentum equation: ∂(ρv)/∂t + ∇·(ρvv) = -∇p + ∇·τ + J×B
        // 3. Energy equation: ∂e/∂t + ∇·((e+p)v) = ∇·(κ∇T) + η J²
        // 4. Induction equation: ∂B/∂t = ∇×(v×B) - ∇×(η∇×B)
        // 5. Faraday's law: ∇×E = -∂B/∂t
        // 6. Ampere's law: ∇×B = μ₀J

        // For now, implement simplified version
        self.update_continuity();
        self.update_momentum();
        self.update_induction();
    }

    /// Update continuity equation (mass conservation)
    fn update_continuity(&mut self) {
        let mut new_density = self.density.clone();

        for i in 1..self.width - 1 {
            for j in 1..self.height - 1 {
                // ∂ρ/∂t = -∇·(ρv)
                let rho_v_x = self.density[i][j] * self.velocity[i][j].x;
                let rho_v_y = self.density[i][j] * self.velocity[i][j].y;

                let d_rho_v_x_dx = (rho_v_x - self.density[i - 1][j] * self.velocity[i - 1][j].x) / self.cell_size;
                let d_rho_v_y_dy = (rho_v_y - self.density[i][j - 1] * self.velocity[i][j - 1].y) / self.cell_size;

                new_density[i][j] = self.density[i][j] - self.time_step * (d_rho_v_x_dx + d_rho_v_y_dy);
            }
        }

        self.density = new_density;
    }

    /// Update momentum equation
    fn update_momentum(&mut self) {
        let mut new_velocity = self.velocity.clone();

        for i in 1..self.width - 1 {
            for j in 1..self.height - 1 {
                // Pressure gradient
                let dp_dx = (self.pressure[i + 1][j] - self.pressure[i - 1][j]) / (2.0 * self.cell_size);
                let dp_dy = (self.pressure[i][j + 1] - self.pressure[i][j - 1]) / (2.0 * self.cell_size);

                // Magnetic force (J × B)
                let j_x_b_x = 0.0; // Simplified - would need current density calculation
                let j_x_b_y = 0.0;

                // ∂v/∂t = -∇p/ρ + (J×B)/ρ
                let acceleration_x = -dp_dx / self.density[i][j] + j_x_b_x / self.density[i][j];
                let acceleration_y = -dp_dy / self.density[i][j] + j_x_b_y / self.density[i][j];

                new_velocity[i][j].x = self.velocity[i][j].x + acceleration_x * self.time_step;
                new_velocity[i][j].y = self.velocity[i][j].y + acceleration_y * self.time_step;
            }
        }

        self.velocity = new_velocity;
    }

    /// Update induction equation (magnetic field evolution)
    fn update_induction(&mut self) {
        let mut new_magnetic_field = self.magnetic_field.clone();

        for i in 1..self.width - 1 {
            for j in 1..self.height - 1 {
                // ∂B/∂t = ∇×(v×B)
                // Simplified 2D version
                let v_x = self.velocity[i][j].x;
                let v_y = self.velocity[i][j].y;
                let b_x = self.magnetic_field[i][j].x;
                let b_y = self.magnetic_field[i][j].y;

                // v×B in 2D
                let v_cross_b_x = v_y * b_x; // Actually v_y * B_z in 3D, but simplified
                let v_cross_b_y = -v_x * b_x;

                // ∇×(v×B) - simplified
                let db_dt_x = (v_cross_b_x - 0.0) / self.cell_size; // Would need proper curl
                let db_dt_y = (v_cross_b_y - 0.0) / self.cell_size;

                new_magnetic_field[i][j].x += db_dt_x * self.time_step;
                new_magnetic_field[i][j].y += db_dt_y * self.time_step;
            }
        }

        self.magnetic_field = new_magnetic_field;
    }

    /// Calculate Alfvén speed
    pub fn alfven_speed(&self, i: usize, j: usize) -> f64 {
        if i >= self.width || j >= self.height {
            return 0.0;
        }

        let b_magnitude = self.magnetic_field[i][j].magnitude();
        let mu_0 = 4.0 * std::f64::consts::PI * 1e-7;

        b_magnitude / (self.density[i][j] * mu_0).sqrt()
    }

    /// Calculate plasma beta (thermal/magnetic pressure ratio)
    pub fn plasma_beta(&self, i: usize, j: usize) -> f64 {
        if i >= self.width || j >= self.height {
            return 0.0;
        }

        let b_squared = self.magnetic_field[i][j].magnitude_squared();
        let mu_0 = 4.0 * std::f64::consts::PI * 1e-7;

        (2.0 * self.pressure[i][j]) / (b_squared / mu_0)
    }
}

/// Plasma-material interaction model
pub struct PlasmaMaterialInteraction {
    /// Incident plasma flux
    pub plasma_flux: f64,
    /// Material temperature
    pub material_temperature: f64,
    /// Material sputtering yield
    pub sputtering_yield: f64,
    /// Heat flux to material
    pub heat_flux: f64,
    /// Erosion rate
    pub erosion_rate: f64,
}

impl PlasmaMaterialInteraction {
    /// Create a new plasma-material interaction model
    pub fn new() -> Self {
        Self {
            plasma_flux: 0.0,
            material_temperature: 300.0, // Room temperature
            sputtering_yield: 0.0,
            heat_flux: 0.0,
            erosion_rate: 0.0,
        }
    }

    /// Calculate sputtering yield using empirical formula
    pub fn calculate_sputtering_yield(&mut self, incident_energy: f64, atomic_number: u32) {
        // Simplified sputtering yield calculation
        // Y = 0.042 * (E / Eth)^0.5 * (1 - (Eth/E)^0.5) for normal incidence
        let eth = 25.0; // Threshold energy in eV (simplified)
        let energy_ratio = incident_energy / eth;

        if energy_ratio > 1.0 {
            self.sputtering_yield = 0.042 * energy_ratio.sqrt() * (1.0 - (1.0 / energy_ratio).sqrt());
        } else {
            self.sputtering_yield = 0.0;
        }
    }

    /// Calculate heat flux to material
    pub fn calculate_heat_flux(&mut self, plasma_density: f64, plasma_temperature: f64, electron_temperature: f64) {
        // Heat flux = n * v_th * (3/2 kT_e + E_ion)
        let k = 1.381e-23; // Boltzmann constant
        let v_th = (8.0 * k * electron_temperature / (std::f64::consts::PI * 9.109e-31)).sqrt(); // Thermal velocity

        let ionization_energy = 13.6 * 1.602e-19; // Hydrogen ionization energy
        self.heat_flux = plasma_density * v_th * (1.5 * k * electron_temperature + ionization_energy);
    }

    /// Update material erosion
    pub fn update_erosion(&mut self, dt: f64) {
        // Erosion rate = sputtering_yield * incident_flux
        self.erosion_rate = self.sputtering_yield * self.plasma_flux;

        // Update material temperature due to heat flux
        let heat_capacity = 500.0; // J/kg/K (simplified)
        let density = 1000.0; // kg/m³ (simplified)
        let thickness = 0.001; // m

        let mass = density * thickness;
        self.material_temperature += (self.heat_flux * dt) / (mass * heat_capacity);
    }
}

/// Debye shielding model
pub struct DebyeShielding {
    /// Debye length
    pub debye_length: f64,
    /// Electron temperature
    pub electron_temperature: f64,
    /// Ion temperature
    pub ion_temperature: f64,
    /// Electron density
    pub electron_density: f64,
    /// Ion density
    pub ion_density: f64,
}

impl DebyeShielding {
    /// Create a new Debye shielding model
    pub fn new() -> Self {
        Self {
            debye_length: 1e-4,
            electron_temperature: 1e6, // 1 MK
            ion_temperature: 1e5,      // 0.1 MK
            electron_density: 1e20,    // m⁻³
            ion_density: 1e20,         // m⁻³
        }
    }

    /// Calculate Debye length
    pub fn calculate_debye_length(&mut self) {
        let epsilon_0 = 8.85e-12;
        let k = 1.381e-23; // Boltzmann constant
        let e = 1.602e-19; // Elementary charge

        // λ_De = sqrt(ε₀ kT_e / (n_e e²))
        let lambda_de = ((epsilon_0 * k * self.electron_temperature) /
                        (self.electron_density * e * e)).sqrt();

        // For ions: λ_Di = sqrt(ε₀ kT_i / (n_i e²))
        let lambda_di = ((epsilon_0 * k * self.ion_temperature) /
                        (self.ion_density * e * e)).sqrt();

        // Total Debye length: λ_D = 1 / sqrt(1/λ_De² + 1/λ_Di²)
        self.debye_length = 1.0 / (1.0 / (lambda_de * lambda_de) + 1.0 / (lambda_di * lambda_di)).sqrt();
    }

    /// Calculate shielded potential
    pub fn shielded_potential(&self, r: f64, central_charge: f64) -> f64 {
        let k = 8.99e9; // Coulomb constant
        // φ(r) = (q/(4πε₀ r)) * exp(-r/λ_D)
        (k * central_charge / r) * (-r / self.debye_length).exp()
    }

    /// Calculate shielding factor
    pub fn shielding_factor(&self, r: f64) -> f64 {
        (-r / self.debye_length).exp()
    }
}

/// Plasma instability model
pub struct PlasmaInstability {
    /// Instability type
    pub instability_type: InstabilityType,
    /// Growth rate
    pub growth_rate: f64,
    /// Wave number
    pub wave_number: f64,
    /// Frequency
    pub frequency: f64,
    /// Amplitude
    pub amplitude: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InstabilityType {
    /// Two-stream instability
    TwoStream,
    /// Buneman instability
    Buneman,
    /// Ion-acoustic instability
    IonAcoustic,
    /// Weibel instability
    Weibel,
}

impl PlasmaInstability {
    /// Create a new plasma instability model
    pub fn new(instability_type: InstabilityType) -> Self {
        Self {
            instability_type,
            growth_rate: 0.0,
            wave_number: 0.0,
            frequency: 0.0,
            amplitude: 0.0,
        }
    }

    /// Calculate two-stream instability growth rate
    pub fn calculate_two_stream_growth(&mut self, v1: f64, v2: f64, n1: f64, n2: f64) {
        // γ = (n1 n2 / (n1 + n2)) * (v1 - v2) * k / 2
        let k = self.wave_number;
        let delta_v = (v1 - v2).abs();

        self.growth_rate = (n1 * n2 / (n1 + n2)) * delta_v * k / 2.0;
        self.frequency = k * (v1 + v2) / 2.0; // Central frequency
    }

    /// Calculate Buneman instability growth rate
    pub fn calculate_buneman_growth(&mut self, v_e: f64, v_i: f64, n_e: f64, n_i: f64, t_e: f64, t_i: f64) {
        // Simplified Buneman growth rate
        let k = self.wave_number;
        let v_drift = (v_e - v_i).abs();

        // γ ≈ (m_e/m_i)^(1/3) * ω_pe
        let m_e = 9.109e-31;
        let m_i = 1.673e-27;
        let omega_pe = (n_e * 1.602e-19 * 1.602e-19 / (8.85e-12 * m_e)).sqrt();

        self.growth_rate = (m_e / m_i).powf(1.0 / 3.0) * omega_pe;
        self.frequency = k * v_drift;
    }

    /// Calculate ion-acoustic instability growth rate
    pub fn calculate_ion_acoustic_growth(&mut self, t_e: f64, t_i: f64, k: f64, lambda_d: f64) {
        // Ion-acoustic wave dispersion relation
        let k_lambda_d = k * lambda_d;

        if k_lambda_d < 1.0 {
            // γ = k * c_s * sqrt(1/(1 + k²λ_D²) - T_e/T_i)
            let c_s = (1.602e-19 * (t_e + 3.0 * t_i) / (1.673e-27)).sqrt(); // Ion sound speed
            let t_ratio = t_e / t_i;

            self.growth_rate = k * c_s * ((1.0 / (1.0 + k_lambda_d * k_lambda_d) - 1.0 / t_ratio).sqrt());
            self.frequency = k * c_s / (1.0 + k_lambda_d * k_lambda_d).sqrt();
        }
    }

    /// Update instability amplitude
    pub fn update_amplitude(&mut self, dt: f64) {
        // Simple exponential growth: dA/dt = γ A
        self.amplitude *= (self.growth_rate * dt).exp();
    }
}
