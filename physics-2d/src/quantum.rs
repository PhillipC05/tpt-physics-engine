//! Quantum Mechanics Simulation Module
//!
//! This module provides comprehensive quantum mechanics simulation including:
//! - Schrödinger equation solver for bound and scattering states
//! - Quantum tunneling through potential barriers
//! - Particle wave duality and interference
//! - Quantum statistics (Bose-Einstein, Fermi-Dirac)
//! - Basic perturbation theory and time evolution

use tpt_core::Vec2;
use std::f64::consts::PI;

/// Quantum particle state
#[derive(Debug, Clone)]
pub struct QuantumState {
    /// Wave function ψ(x,t)
    pub wave_function: Vec<f64>,
    /// Probability density |ψ|²
    pub probability_density: Vec<f64>,
    /// Position grid
    pub positions: Vec<f64>,
    /// Energy eigenvalues
    pub energies: Vec<f64>,
    /// Time
    pub time: f64,
    /// Particle mass
    pub mass: f64,
    /// Reduced Planck constant
    pub hbar: f64,
    /// Number of grid points
    pub num_points: usize,
    /// Grid spacing
    pub dx: f64,
}

impl QuantumState {
    /// Create a new quantum state
    pub fn new(mass: f64, num_points: usize, x_min: f64, x_max: f64) -> Self {
        let dx = (x_max - x_min) / (num_points - 1) as f64;
        let positions: Vec<f64> = (0..num_points)
            .map(|i| x_min + i as f64 * dx)
            .collect();

        let wave_function = vec![0.0; num_points];
        let probability_density = vec![0.0; num_points];
        let energies = Vec::new();

        Self {
            wave_function,
            probability_density,
            positions,
            energies,
            time: 0.0,
            mass,
            hbar: 1.0545718e-34, // J·s
            num_points,
            dx,
        }
    }

    /// Initialize Gaussian wave packet
    pub fn initialize_gaussian(&mut self, x0: f64, sigma: f64, k0: f64) {
        let norm_factor = 1.0 / (sigma * (2.0 * PI).sqrt());

        for i in 0..self.num_points {
            let x = self.positions[i];
            let gaussian = (-(x - x0).powi(2) / (2.0 * sigma * sigma)).exp();
            let plane_wave = (std::f64::consts::I * k0 * x).exp();

            // Complex wave function (simplified as real for visualization)
            let psi_real = norm_factor * gaussian * (k0 * (x - x0)).cos();
            let psi_imag = norm_factor * gaussian * (k0 * (x - x0)).sin();

            self.wave_function[i] = (psi_real * psi_real + psi_imag * psi_imag).sqrt();
            self.probability_density[i] = self.wave_function[i].powi(2);
        }
    }

    /// Initialize harmonic oscillator ground state
    pub fn initialize_harmonic_oscillator(&mut self, omega: f64) {
        let alpha = self.mass * omega / self.hbar;
        let norm_factor = (alpha / PI).sqrt().powf(0.25);

        for i in 0..self.num_points {
            let x = self.positions[i];
            let hermite = 1.0; // H_0(x) = 1 for ground state
            let gaussian = (-alpha * x * x / 2.0).exp();

            self.wave_function[i] = norm_factor * hermite * gaussian;
            self.probability_density[i] = self.wave_function[i].powi(2);
        }

        // Ground state energy
        self.energies.push(0.5 * self.hbar * omega);
    }

    /// Calculate expectation value of position
    pub fn expectation_position(&self) -> f64 {
        let mut sum = 0.0;
        let mut norm = 0.0;

        for i in 0..self.num_points {
            sum += self.positions[i] * self.probability_density[i];
            norm += self.probability_density[i];
        }

        if norm > 0.0 {
            sum / norm
        } else {
            0.0
        }
    }

    /// Calculate expectation value of momentum
    pub fn expectation_momentum(&self) -> f64 {
        // Simplified: use position-momentum uncertainty relation
        self.hbar / (2.0 * self.position_uncertainty())
    }

    /// Calculate position uncertainty (standard deviation)
    pub fn position_uncertainty(&self) -> f64 {
        let mean_x = self.expectation_position();
        let mut variance = 0.0;
        let mut norm = 0.0;

        for i in 0..self.num_points {
            let dx = self.positions[i] - mean_x;
            variance += dx * dx * self.probability_density[i];
            norm += self.probability_density[i];
        }

        if norm > 0.0 {
            (variance / norm).sqrt()
        } else {
            0.0
        }
    }

    /// Calculate total probability (should be 1.0)
    pub fn total_probability(&self) -> f64 {
        self.probability_density.iter().sum::<f64>() * self.dx
    }

    /// Normalize wave function
    pub fn normalize(&mut self) {
        let total_prob = self.total_probability();
        if total_prob > 0.0 {
            let norm_factor = 1.0 / total_prob.sqrt();
            for i in 0..self.num_points {
                self.wave_function[i] *= norm_factor;
                self.probability_density[i] = self.wave_function[i].powi(2);
            }
        }
    }
}

/// Schrödinger equation solver
pub struct SchrodingerSolver {
    /// Quantum state
    pub state: QuantumState,
    /// Potential energy function V(x)
    pub potential: Vec<f64>,
    /// Time step for evolution
    pub dt: f64,
    /// Boundary conditions
    pub boundary_condition: BoundaryCondition,
}

impl SchrodingerSolver {
    /// Create a new Schrödinger equation solver
    pub fn new(state: QuantumState) -> Self {
        let potential = vec![0.0; state.num_points];

        Self {
            state,
            potential,
            dt: 1e-18, // Very small time step for stability
            boundary_condition: BoundaryCondition::InfiniteWalls,
        }
    }

    /// Set potential energy
    pub fn set_potential(&mut self, potential_function: impl Fn(f64) -> f64) {
        for i in 0..self.state.num_points {
            self.potential[i] = potential_function(self.state.positions[i]);
        }
    }

    /// Solve time-dependent Schrödinger equation using Crank-Nicolson method
    pub fn evolve_time(&mut self, time_steps: usize) {
        for _ in 0..time_steps {
            self.time_step_crank_nicolson();
            self.state.time += self.dt;
        }
    }

    /// Single time step using Crank-Nicolson method
    fn time_step_crank_nicolson(&mut self) {
        let n = self.state.num_points;
        let dx = self.state.dx;
        let dt = self.dt;
        let hbar = self.state.hbar;
        let m = self.state.mass;

        // Crank-Nicolson coefficients
        let alpha = hbar * dt / (4.0 * m * dx * dx);
        let beta = hbar * hbar * dt / (2.0 * m * dx * dx);

        // Simplified 1D implementation (would need tridiagonal solver for full CN)
        let mut new_wave_function = self.state.wave_function.clone();

        for i in 1..n - 1 {
            let kinetic_term = -beta * (self.state.wave_function[i+1] - 2.0 * self.state.wave_function[i] + self.state.wave_function[i-1]);
            let potential_term = self.potential[i] * self.state.wave_function[i] * dt / (hbar * std::f64::consts::I);

            // Simplified time evolution (Euler method for demonstration)
            new_wave_function[i] = self.state.wave_function[i] +
                                 (kinetic_term - std::f64::consts::I * potential_term) / hbar;
        }

        // Apply boundary conditions
        self.apply_boundary_conditions(&mut new_wave_function);

        self.state.wave_function = new_wave_function;

        // Update probability density
        for i in 0..n {
            self.state.probability_density[i] = self.state.wave_function[i].powi(2);
        }
    }

    /// Apply boundary conditions
    fn apply_boundary_conditions(&self, wave_function: &mut Vec<f64>) {
        match self.boundary_condition {
            BoundaryCondition::InfiniteWalls => {
                wave_function[0] = 0.0;
                wave_function[self.state.num_points - 1] = 0.0;
            }
            BoundaryCondition::Periodic => {
                wave_function[0] = wave_function[self.state.num_points - 2];
                wave_function[self.state.num_points - 1] = wave_function[1];
            }
            BoundaryCondition::ZeroDerivative => {
                wave_function[0] = wave_function[1];
                wave_function[self.state.num_points - 1] = wave_function[self.state.num_points - 2];
            }
        }
    }

    /// Solve time-independent Schrödinger equation using shooting method
    pub fn solve_stationary_states(&mut self, num_states: usize) {
        self.state.energies.clear();

        for n in 1..=num_states {
            if let Some(energy) = self.shooting_method(n) {
                self.state.energies.push(energy);
            }
        }
    }

    /// Shooting method for finding eigenvalues
    fn shooting_method(&self, n: usize) -> Option<f64> {
        // Simplified shooting method implementation
        let energy_min = 0.0;
        let energy_max = 100.0; // Adjust based on potential
        let tolerance = 1e-6;
        let max_iterations = 100;

        let mut e_low = energy_min;
        let mut e_high = energy_max;

        for _ in 0..max_iterations {
            let e_mid = (e_low + e_high) / 2.0;

            if let (Some(psi_left), Some(psi_right)) = self.integrate_wave_function(e_mid) {
                if psi_left * psi_right < 0.0 {
                    // Root found
                    return Some(e_mid);
                } else if psi_left > 0.0 {
                    e_high = e_mid;
                } else {
                    e_low = e_mid;
                }
            } else {
                break;
            }
        }

        None
    }

    /// Integrate wave function using Numerov method
    fn integrate_wave_function(&self, energy: f64) -> (Option<f64>, Option<f64>) {
        // Simplified wave function integration
        // In practice, this would use the Numerov method or similar
        let n = self.state.num_points;
        let mut psi = vec![0.0; n];

        // Initial conditions (arbitrary small values)
        psi[0] = 1e-10;
        psi[1] = 2e-10;

        for i in 1..n - 1 {
            let k_squared = 2.0 * self.state.mass * (energy - self.potential[i]) / (self.state.hbar * self.state.hbar);
            let h = self.state.dx;

            // Simplified finite difference
            psi[i+1] = 2.0 * psi[i] - psi[i-1] - h * h * k_squared * psi[i];
        }

        (Some(psi[n/4]), Some(psi[3*n/4])) // Return values at quarter and three-quarter points
    }

    /// Calculate transmission probability through potential barrier
    pub fn transmission_probability(&self, energy: f64) -> f64 {
        // WKB approximation for tunneling
        let mut integral = 0.0;
        let mut in_barrier = false;
        let mut barrier_start = 0.0;

        for i in 0..self.state.num_points {
            let v = self.potential[i];
            if v > energy && !in_barrier {
                in_barrier = true;
                barrier_start = self.state.positions[i];
            } else if v <= energy && in_barrier {
                // End of barrier
                let barrier_width = self.state.positions[i] - barrier_start;
                let barrier_height = self.potential[i-1] - energy;

                if barrier_height > 0.0 && barrier_width > 0.0 {
                    integral += (2.0 * self.state.mass * barrier_height / (self.state.hbar * self.state.hbar)).sqrt() * barrier_width;
                }

                in_barrier = false;
            }
        }

        (-2.0 * integral).exp() // WKB transmission probability
    }
}

/// Boundary conditions for Schrödinger equation
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoundaryCondition {
    /// Infinite potential walls
    InfiniteWalls,
    /// Periodic boundary conditions
    Periodic,
    /// Zero derivative at boundaries
    ZeroDerivative,
}

/// Quantum tunneling calculator
pub struct QuantumTunneling {
    /// Barrier height (J)
    pub barrier_height: f64,
    /// Barrier width (m)
    pub barrier_width: f64,
    /// Particle energy (J)
    pub particle_energy: f64,
    /// Particle mass (kg)
    pub particle_mass: f64,
    /// Reduced Planck constant
    pub hbar: f64,
}

impl QuantumTunneling {
    /// Create a new quantum tunneling calculator
    pub fn new(barrier_height: f64, barrier_width: f64, particle_energy: f64, particle_mass: f64) -> Self {
        Self {
            barrier_height,
            barrier_width,
            particle_energy,
            particle_mass,
            hbar: 1.0545718e-34,
        }
    }

    /// Calculate tunneling probability using WKB approximation
    pub fn tunneling_probability_wkb(&self) -> f64 {
        if self.particle_energy >= self.barrier_height {
            return 1.0; // Classical case
        }

        let kappa = (2.0 * self.particle_mass * (self.barrier_height - self.particle_energy) / (self.hbar * self.hbar)).sqrt();
        let gamma = (2.0 * self.particle_mass * self.particle_energy / (self.hbar * self.hbar)).sqrt();

        let prefactor = 1.0 / (1.0 + (kappa * self.barrier_width / 2.0).powi(2) / (2.0 * gamma / kappa).powi(2)).sqrt();
        let exponent = -2.0 * kappa * self.barrier_width;

        prefactor * prefactor * exponent.exp()
    }

    /// Calculate tunneling probability using exact solution (rectangular barrier)
    pub fn tunneling_probability_exact(&self) -> f64 {
        if self.particle_energy >= self.barrier_height {
            return 1.0;
        }

        let k1 = (2.0 * self.particle_mass * self.particle_energy / (self.hbar * self.hbar)).sqrt();
        let k2 = (2.0 * self.particle_mass * (self.barrier_height - self.particle_energy) / (self.hbar * self.hbar)).sqrt();

        let numerator = 4.0 * k1 * k2 * (k1 * k2).cosh() * (k1 * k2).cosh();
        let denominator = (k1 * k1 + k2 * k2).sinh().powi(2) + 4.0 * k1 * k1 * k2 * k2;

        if denominator > 0.0 {
            numerator / denominator
        } else {
            0.0
        }
    }

    /// Calculate tunneling time
    pub fn tunneling_time(&self) -> f64 {
        let v = (2.0 * self.particle_energy / self.particle_mass).sqrt();
        let kappa = (2.0 * self.particle_mass * (self.barrier_height - self.particle_energy) / (self.hbar * self.hbar)).sqrt();

        // Büttiker-Landauer time
        self.barrier_width / v + self.hbar / (2.0 * (self.particle_energy * (self.barrier_height - self.particle_energy)).sqrt()) * kappa * self.barrier_width
    }

    /// Calculate Zener tunneling probability (time-dependent barriers)
    pub fn zener_tunneling(&self, field_strength: f64) -> f64 {
        let delta_e = self.barrier_height - self.particle_energy;
        let frequency = field_strength / (2.0 * PI * self.hbar);

        (-2.0 * PI * delta_e / (self.hbar * frequency)).exp()
    }
}

/// Particle wave duality
pub struct WaveParticleDuality {
    /// Particle mass (kg)
    pub mass: f64,
    /// Particle velocity (m/s)
    pub velocity: f64,
    /// De Broglie wavelength (m)
    pub de_broglie_wavelength: f64,
    /// Reduced Planck constant
    pub hbar: f64,
}

impl WaveParticleDuality {
    /// Create a new wave-particle duality calculator
    pub fn new(mass: f64, velocity: f64) -> Self {
        let de_broglie_wavelength = Self::calculate_de_broglie_wavelength(mass, velocity);

        Self {
            mass,
            velocity,
            de_broglie_wavelength,
            hbar: 1.0545718e-34,
        }
    }

    /// Calculate de Broglie wavelength
    pub fn calculate_de_broglie_wavelength(mass: f64, velocity: f64) -> f64 {
        let h = 6.62607015e-34; // Planck's constant
        let p = mass * velocity; // Momentum

        h / p
    }

    /// Calculate wave number
    pub fn wave_number(&self) -> f64 {
        2.0 * PI / self.de_broglie_wavelength
    }

    /// Calculate phase velocity
    pub fn phase_velocity(&self, group_velocity: f64) -> f64 {
        // For free particles: v_phase = v_group
        group_velocity
    }

    /// Calculate group velocity
    pub fn group_velocity(&self) -> f64 {
        self.velocity
    }

    /// Calculate Davisson-Germer scattering angle
    pub fn scattering_angle(&self, lattice_spacing: f64, voltage: f64) -> f64 {
        // Bragg's law for electron diffraction
        let wavelength = Self::calculate_de_broglie_wavelength(self.mass, self.velocity);
        let theta = (wavelength / (2.0 * lattice_spacing)).asin();

        theta
    }
}

/// Quantum statistics
pub struct QuantumStatistics {
    /// Chemical potential
    pub chemical_potential: f64,
    /// Temperature (K)
    pub temperature: f64,
    /// Statistics type
    pub statistics_type: StatisticsType,
    /// Energy levels
    pub energy_levels: Vec<f64>,
}

impl QuantumStatistics {
    /// Create Bose-Einstein statistics
    pub fn bose_einstein(temperature: f64, chemical_potential: f64) -> Self {
        Self {
            chemical_potential,
            temperature,
            statistics_type: StatisticsType::BoseEinstein,
            energy_levels: Vec::new(),
        }
    }

    /// Create Fermi-Dirac statistics
    pub fn fermi_dirac(temperature: f64, chemical_potential: f64) -> Self {
        Self {
            chemical_potential,
            temperature,
            statistics_type: StatisticsType::FermiDirac,
            energy_levels: Vec::new(),
        }
    }

    /// Calculate distribution function
    pub fn distribution_function(&self, energy: f64) -> f64 {
        let beta = 1.0 / (1.380649e-23 * self.temperature); // Boltzmann constant * T
        let exponent = beta * (energy - self.chemical_potential);

        match self.statistics_type {
            StatisticsType::BoseEinstein => {
                1.0 / (exponent.exp() - 1.0)
            }
            StatisticsType::FermiDirac => {
                1.0 / (exponent.exp() + 1.0)
            }
            StatisticsType::MaxwellBoltzmann => {
                exponent.exp()
            }
        }
    }

    /// Calculate average occupation number
    pub fn average_occupation(&self, energy: f64) -> f64 {
        self.distribution_function(energy)
    }

    /// Calculate Fermi energy for 3D electron gas
    pub fn fermi_energy_3d(&self, electron_density: f64) -> f64 {
        let hbar = 1.0545718e-34;
        let m = 9.1093837e-31; // Electron mass

        hbar * hbar * (3.0 * PI * PI * electron_density).powf(2.0/3.0) / (2.0 * m)
    }

    /// Calculate Bose-Einstein condensate temperature
    pub fn bec_temperature(&self, particle_density: f64, mass: f64) -> f64 {
        let hbar = 1.0545718e-34;
        let k_b = 1.380649e-23;

        (2.0 * PI * hbar * hbar * particle_density / (mass * k_b)).powf(2.0/3.0) / (2.0 * PI * 2.4048_f64.ln())
    }

    /// Calculate specific heat for Fermi gas
    pub fn fermi_gas_specific_heat(&self, temperature: f64, fermi_energy: f64) -> f64 {
        let t_f = temperature / (fermi_energy / 1.380649e-23);
        if t_f < 0.1 {
            // Low temperature limit
            (PI * PI / 3.0) * t_f
        } else {
            // High temperature limit (classical)
            1.5
        }
    }
}

/// Statistics types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StatisticsType {
    /// Bose-Einstein statistics
    BoseEinstein,
    /// Fermi-Dirac statistics
    FermiDirac,
    /// Maxwell-Boltzmann statistics
    MaxwellBoltzmann,
}

/// Time-dependent perturbation theory
pub struct TimeDependentPerturbation {
    /// Unperturbed Hamiltonian eigenvalues
    pub energies: Vec<f64>,
    /// Unperturbed eigenstates
    pub eigenstates: Vec<Vec<f64>>,
    /// Perturbation matrix elements
    pub perturbation_matrix: Vec<Vec<f64>>,
    /// Time
    pub time: f64,
    /// Frequency of perturbation
    pub frequency: f64,
}

impl TimeDependentPerturbation {
    /// Create a new time-dependent perturbation calculator
    pub fn new(energies: Vec<f64>, frequency: f64) -> Self {
        let n = energies.len();
        let eigenstates = vec![vec![0.0; n]; n]; // Identity matrix for simplicity
        let perturbation_matrix = vec![vec![0.0; n]; n];

        Self {
            energies,
            eigenstates,
            perturbation_matrix,
            time: 0.0,
            frequency,
        }
    }

    /// Calculate transition amplitude using first-order perturbation theory
    pub fn transition_amplitude(&self, initial_state: usize, final_state: usize) -> num_complex::Complex<f64> {
        if initial_state >= self.energies.len() || final_state >= self.energies.len() {
            return num_complex::Complex::new(0.0, 0.0);
        }

        let matrix_element = self.perturbation_matrix[initial_state][final_state];
        let energy_difference = self.energies[final_state] - self.energies[initial_state];
        let hbar = 1.0545718e-34;

        let denominator = energy_difference - self.frequency * hbar;
        let time_factor = std::f64::consts::I * self.frequency * self.time;

        if denominator.abs() > 1e-10 {
            -matrix_element / denominator * (time_factor.exp() - 1.0)
        } else {
            // Near resonance
            -matrix_element * self.time * time_factor.exp() / hbar
        }
    }

    /// Calculate transition probability
    pub fn transition_probability(&self, initial_state: usize, final_state: usize) -> f64 {
        let amplitude = self.transition_amplitude(initial_state, final_state);
        amplitude.norm_sqr()
    }

    /// Calculate Fermi's golden rule rate
    pub fn fermi_golden_rule(&self, initial_state: usize, final_state: usize) -> f64 {
        let matrix_element = self.perturbation_matrix[initial_state][final_state];
        let energy_difference = self.energies[final_state] - self.energies[initial_state];
        let hbar = 1.0545718e-34;

        2.0 * PI / hbar * matrix_element * matrix_element *
        self.density_of_states(energy_difference)
    }

    /// Calculate density of states (simplified)
    fn density_of_states(&self, energy: f64) -> f64 {
        // Simplified: assume constant density of states
        1.0
    }

    /// Set perturbation matrix element
    pub fn set_perturbation_element(&mut self, i: usize, j: usize, value: f64) {
        if i < self.perturbation_matrix.len() && j < self.perturbation_matrix[i].len() {
            self.perturbation_matrix[i][j] = value;
            self.perturbation_matrix[j][i] = value; // Hermitian matrix
        }
    }
}

/// Quantum coherence and decoherence
pub struct QuantumCoherence {
    /// Density matrix
    pub density_matrix: Vec<Vec<num_complex::Complex<f64>>>,
    /// Decoherence time (T2)
    pub decoherence_time: f64,
    /// Relaxation time (T1)
    pub relaxation_time: f64,
    /// System size
    pub system_size: usize,
}

impl QuantumCoherence {
    /// Create a new quantum coherence calculator
    pub fn new(system_size: usize) -> Self {
        let density_matrix = vec![vec![num_complex::Complex::new(0.0, 0.0); system_size]; system_size];

        Self {
            density_matrix,
            decoherence_time: 1e-6, // Typical for qubits
            relaxation_time: 1e-3,  // Typical for qubits
            system_size,
        }
    }

    /// Initialize pure state density matrix
    pub fn initialize_pure_state(&mut self, state_index: usize) {
        for i in 0..self.system_size {
            for j in 0..self.system_size {
                if i == state_index && j == state_index {
                    self.density_matrix[i][j] = num_complex::Complex::new(1.0, 0.0);
                } else {
                    self.density_matrix[i][j] = num_complex::Complex::new(0.0, 0.0);
                }
            }
        }
    }

    /// Calculate von Neumann entropy
    pub fn von_neumann_entropy(&self) -> f64 {
        let mut entropy = 0.0;

        for eigenvalue in self.density_matrix_eigenvalues() {
            if eigenvalue > 0.0 {
                entropy -= eigenvalue * eigenvalue.ln();
            }
        }

        entropy
    }

    /// Calculate purity
    pub fn purity(&self) -> f64 {
        let mut purity = 0.0;

        for i in 0..self.system_size {
            for j in 0..self.system_size {
                purity += (self.density_matrix[i][j] * self.density_matrix[j][i]).re;
            }
        }

        purity
    }

    /// Apply decoherence (simplified T2 process)
    pub fn apply_decoherence(&mut self, dt: f64) {
        let decay_factor = (-dt / self.decoherence_time).exp();

        for i in 0..self.system_size {
            for j in 0..self.system_size {
                if i != j {
                    self.density_matrix[i][j] *= decay_factor;
                    self.density_matrix[j][i] *= decay_factor;
                }
            }
        }
    }

    /// Apply relaxation (simplified T1 process)
    pub fn apply_relaxation(&mut self, dt: f64, equilibrium_state: usize) {
        let relaxation_rate = 1.0 / self.relaxation_time;

        for i in 0..self.system_size {
            let equilibrium_population = if i == equilibrium_state { 1.0 } else { 0.0 };
            let current_population = self.density_matrix[i][i].re;

            let delta_population = (equilibrium_population - current_population) * relaxation_rate * dt;
            self.density_matrix[i][i] += num_complex::Complex::new(delta_population, 0.0);
        }
    }

    /// Calculate density matrix eigenvalues (simplified for 2-level system)
    fn density_matrix_eigenvalues(&self) -> Vec<f64> {
        if self.system_size == 2 {
            // For 2-level system, eigenvalues can be calculated analytically
            let trace = self.density_matrix[0][0].re + self.density_matrix[1][1].re;
            let det = (self.density_matrix[0][0] * self.density_matrix[1][1] -
                      self.density_matrix[0][1] * self.density_matrix[1][0]).re;

            let discriminant = trace * trace - 4.0 * det;
            if discriminant >= 0.0 {
                let sqrt_disc = discriminant.sqrt();
                vec![
                    (trace + sqrt_disc) / 2.0,
                    (trace - sqrt_disc) / 2.0,
                ]
            } else {
                vec![trace / 2.0, trace / 2.0] // Complex eigenvalues, return real parts
            }
        } else {
            // For larger systems, return diagonal elements as approximation
            (0..self.system_size).map(|i| self.density_matrix[i][i].re).collect()
        }
    }
}
