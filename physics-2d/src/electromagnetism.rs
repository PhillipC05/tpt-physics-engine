//! Electromagnetism simulation module
//!
//! This module provides comprehensive electromagnetism simulation including:
//! - Charge and current systems
//! - Electric and magnetic field calculations
//! - Maxwell's equations implementation
//! - Circuit simulation basics
//! - Electromagnetic force calculations

use tpt_core::Vec2;

/// Electric charge representation
#[derive(Debug, Clone)]
pub struct ElectricCharge {
    /// Position of the charge
    pub position: Vec2,
    /// Charge value (positive for protons, negative for electrons)
    pub charge: f64,
    /// Mass of the charged particle
    pub mass: f64,
    /// Velocity of the charged particle
    pub velocity: Vec2,
    /// Fixed charge (true) or mobile charge (false)
    pub fixed: bool,
    /// User data identifier
    pub user_data: u64,
}

impl ElectricCharge {
    /// Create a new electric charge
    pub fn new(position: Vec2, charge: f64, mass: f64) -> Self {
        Self {
            position,
            charge,
            mass,
            velocity: Vec2::zeros(),
            fixed: false,
            user_data: 0,
        }
    }

    /// Create a fixed charge (like in capacitors)
    pub fn fixed(position: Vec2, charge: f64) -> Self {
        Self {
            position,
            charge,
            mass: 0.0, // Fixed charges have no mass
            velocity: Vec2::zeros(),
            fixed: true,
            user_data: 0,
        }
    }

    /// Calculate electric field at a point due to this charge
    pub fn electric_field_at(&self, point: Vec2) -> Vec2 {
        let r = point - self.position;
        let distance_squared = r.magnitude_squared();

        if distance_squared < 1e-10 {
            return Vec2::zeros(); // Avoid division by zero
        }

        // E = k * q / r² * r_hat
        let k = 8.99e9; // Coulomb's constant
        let magnitude = k * self.charge / distance_squared;
        let direction = r.normalize();

        direction * magnitude
    }

    /// Calculate electric potential at a point due to this charge
    pub fn electric_potential_at(&self, point: Vec2) -> f64 {
        let r = (point - self.position).magnitude();

        if r < 1e-10 {
            return 0.0; // Avoid singularity
        }

        // V = k * q / r
        let k = 8.99e9; // Coulomb's constant
        k * self.charge / r
    }
}

/// Current element for magnetic field calculations
#[derive(Debug, Clone)]
pub struct CurrentElement {
    /// Start position of the current element
    pub start: Vec2,
    /// End position of the current element
    pub end: Vec2,
    /// Current magnitude and direction (positive = conventional current)
    pub current: f64,
    /// Cross-sectional area (for volume current density)
    pub area: f64,
}

impl CurrentElement {
    /// Create a new current element
    pub fn new(start: Vec2, end: Vec2, current: f64) -> Self {
        Self {
            start,
            end,
            current,
            area: 1.0, // Default area
        }
    }

    /// Calculate magnetic field at a point due to this current element
    pub fn magnetic_field_at(&self, point: Vec2) -> Vec2 {
        let dl = self.end - self.start;
        let r = point - self.start;
        let r_magnitude = r.magnitude();

        if r_magnitude < 1e-10 {
            return Vec2::zeros(); // Avoid division by zero
        }

        // Biot-Savart law: dB = (μ₀/4π) * (I dl × r) / r²
        let mu_0 = 4.0 * std::f64::consts::PI * 1e-7; // Permeability of free space
        let cross_product = dl.x * r.y - dl.y * r.x; // 2D cross product

        let magnitude = (mu_0 / (4.0 * std::f64::consts::PI)) * self.current * cross_product / (r_magnitude * r_magnitude * r_magnitude);

        // In 2D, magnetic field has only z-component, but we represent it as a vector
        // For visualization purposes, we'll use the magnitude in the direction perpendicular to r
        let perpendicular = Vec2::new(-r.y, r.x).normalize();
        perpendicular * magnitude.abs()
    }

    /// Get the length of the current element
    pub fn length(&self) -> f64 {
        (self.end - self.start).magnitude()
    }

    /// Get the direction vector of the current element
    pub fn direction(&self) -> Vec2 {
        (self.end - self.start).normalize()
    }
}

/// Wire representation for circuit simulation
#[derive(Debug, Clone)]
pub struct Wire {
    /// Path points defining the wire geometry
    pub path: Vec<Vec2>,
    /// Resistance per unit length (Ω/m)
    pub resistivity: f64,
    /// Cross-sectional area (m²)
    pub cross_section: f64,
    /// Current flowing through the wire
    pub current: f64,
}

impl Wire {
    /// Create a new wire
    pub fn new(path: Vec<Vec2>, resistivity: f64, cross_section: f64) -> Self {
        Self {
            path,
            resistivity,
            cross_section,
            current: 0.0,
        }
    }

    /// Calculate total resistance of the wire
    pub fn total_resistance(&self) -> f64 {
        let mut total_length = 0.0;
        for i in 0..self.path.len() - 1 {
            total_length += (self.path[i + 1] - self.path[i]).magnitude();
        }
        self.resistivity * total_length / self.cross_section
    }

    /// Calculate voltage drop across the wire
    pub fn voltage_drop(&self) -> f64 {
        self.total_resistance() * self.current
    }

    /// Set current in the wire
    pub fn set_current(&mut self, current: f64) {
        self.current = current;
    }

    /// Get current elements for magnetic field calculation
    pub fn current_elements(&self) -> Vec<CurrentElement> {
        let mut elements = Vec::new();
        for i in 0..self.path.len() - 1 {
            elements.push(CurrentElement::new(
                self.path[i],
                self.path[i + 1],
                self.current,
            ));
        }
        elements
    }
}

/// Capacitor representation
#[derive(Debug, Clone)]
pub struct Capacitor {
    /// Position of the capacitor
    pub position: Vec2,
    /// Plate area (m²)
    pub area: f64,
    /// Distance between plates (m)
    pub separation: f64,
    /// Dielectric constant
    pub dielectric_constant: f64,
    /// Charge on the capacitor
    pub charge: f64,
}

impl Capacitor {
    /// Create a new capacitor
    pub fn new(position: Vec2, area: f64, separation: f64, dielectric_constant: f64) -> Self {
        Self {
            position,
            area,
            separation,
            dielectric_constant,
            charge: 0.0,
        }
    }

    /// Calculate capacitance
    pub fn capacitance(&self) -> f64 {
        let epsilon_0 = 8.85e-12; // Permittivity of free space
        epsilon_0 * self.dielectric_constant * self.area / self.separation
    }

    /// Calculate voltage across the capacitor
    pub fn voltage(&self) -> f64 {
        self.charge / self.capacitance()
    }

    /// Calculate stored energy
    pub fn energy(&self) -> f64 {
        0.5 * self.charge * self.charge / self.capacitance()
    }

    /// Set charge on the capacitor
    pub fn set_charge(&mut self, charge: f64) {
        self.charge = charge;
    }

    /// Get equivalent charges for field calculation
    pub fn equivalent_charges(&self) -> (ElectricCharge, ElectricCharge) {
        let charge_per_plate = self.charge / 2.0;
        let offset = Vec2::new(0.0, self.separation / 2.0);

        let positive_plate = ElectricCharge::fixed(self.position + offset, charge_per_plate);
        let negative_plate = ElectricCharge::fixed(self.position - offset, -charge_per_plate);

        (positive_plate, negative_plate)
    }
}

/// Inductor representation
#[derive(Debug, Clone)]
pub struct Inductor {
    /// Position of the inductor
    pub position: Vec2,
    /// Number of turns
    pub turns: u32,
    /// Cross-sectional area (m²)
    pub area: f64,
    /// Length of the solenoid (m)
    pub length: f64,
    /// Current through the inductor
    pub current: f64,
}

impl Inductor {
    /// Create a new inductor
    pub fn new(position: Vec2, turns: u32, area: f64, length: f64) -> Self {
        Self {
            position,
            turns,
            area,
            length,
            current: 0.0,
        }
    }

    /// Calculate inductance
    pub fn inductance(&self) -> f64 {
        let mu_0 = 4.0 * std::f64::consts::PI * 1e-7; // Permeability of free space
        let n = self.turns as f64 / self.length; // Turns per unit length
        mu_0 * n * n * self.area * self.length
    }

    /// Calculate magnetic flux
    pub fn magnetic_flux(&self) -> f64 {
        self.inductance() * self.current
    }

    /// Calculate stored energy
    pub fn energy(&self) -> f64 {
        0.5 * self.inductance() * self.current * self.current
    }

    /// Set current through the inductor
    pub fn set_current(&mut self, current: f64) {
        self.current = current;
    }

    /// Get equivalent current elements for field calculation
    pub fn current_elements(&self) -> Vec<CurrentElement> {
        // Approximate solenoid as a series of current loops
        let mut elements = Vec::new();
        let num_loops = 10; // Approximation
        let dz = self.length / num_loops as f64;

        for i in 0..num_loops {
            let z = self.position.y + i as f64 * dz;
            let radius = (self.area / std::f64::consts::PI).sqrt();

            // Create a circular current loop approximation
            let points = 8;
            for j in 0..points {
                let angle1 = 2.0 * std::f64::consts::PI * j as f64 / points as f64;
                let angle2 = 2.0 * std::f64::consts::PI * (j + 1) as f64 / points as f64;

                let start = Vec2::new(
                    self.position.x + radius * angle1.cos(),
                    z
                );
                let end = Vec2::new(
                    self.position.x + radius * angle2.cos(),
                    z
                );

                elements.push(CurrentElement::new(start, end, self.current));
            }
        }

        elements
    }
}

/// Electromagnetic field calculator
pub struct ElectromagneticField {
    /// Electric charges in the system
    charges: Vec<ElectricCharge>,
    /// Current elements in the system
    currents: Vec<CurrentElement>,
    /// Wires in the system
    wires: Vec<Wire>,
    /// Capacitors in the system
    capacitors: Vec<Capacitor>,
    /// Inductors in the system
    inductors: Vec<Inductor>,
}

impl ElectromagneticField {
    /// Create a new electromagnetic field calculator
    pub fn new() -> Self {
        Self {
            charges: Vec::new(),
            currents: Vec::new(),
            wires: Vec::new(),
            capacitors: Vec::new(),
            inductors: Vec::new(),
        }
    }

    /// Add an electric charge
    pub fn add_charge(&mut self, charge: ElectricCharge) {
        self.charges.push(charge);
    }

    /// Add a current element
    pub fn add_current(&mut self, current: CurrentElement) {
        self.currents.push(current);
    }

    /// Add a wire
    pub fn add_wire(&mut self, wire: Wire) {
        // Add wire's current elements to the currents list
        let current_elements = wire.current_elements();
        self.currents.extend(current_elements);
        self.wires.push(wire);
    }

    /// Add a capacitor
    pub fn add_capacitor(&mut self, capacitor: Capacitor) {
        // Add capacitor's equivalent charges
        let (positive, negative) = capacitor.equivalent_charges();
        self.charges.push(positive);
        self.charges.push(negative);
        self.capacitors.push(capacitor);
    }

    /// Add an inductor
    pub fn add_inductor(&mut self, inductor: Inductor) {
        // Add inductor's current elements
        let current_elements = inductor.current_elements();
        self.currents.extend(current_elements);
        self.inductors.push(inductor);
    }

    /// Calculate total electric field at a point
    pub fn electric_field_at(&self, point: Vec2) -> Vec2 {
        let mut total_field = Vec2::zeros();

        // Sum electric fields from all charges
        for charge in &self.charges {
            total_field += charge.electric_field_at(point);
        }

        total_field
    }

    /// Calculate total magnetic field at a point
    pub fn magnetic_field_at(&self, point: Vec2) -> Vec2 {
        let mut total_field = Vec2::zeros();

        // Sum magnetic fields from all current elements
        for current in &self.currents {
            total_field += current.magnetic_field_at(point);
        }

        total_field
    }

    /// Calculate total electric potential at a point
    pub fn electric_potential_at(&self, point: Vec2) -> f64 {
        let mut total_potential = 0.0;

        // Sum electric potentials from all charges
        for charge in &self.charges {
            total_potential += charge.electric_potential_at(point);
        }

        total_potential
    }

    /// Calculate electromagnetic force on a charged particle
    pub fn electromagnetic_force_on_charge(&self, charge: &ElectricCharge) -> Vec2 {
        let electric_field = self.electric_field_at(charge.position);
        let magnetic_field = self.magnetic_field_at(charge.position);

        // F = q(E + v × B)
        let electric_force = electric_field * charge.charge;
        let magnetic_force = charge.charge * (charge.velocity.x * magnetic_field.y - charge.velocity.y * magnetic_field.x);

        // In 2D, v × B = |i    j    k|
        //                |vx   vy   0|
        //                |Bx   By   Bz|
        //              = i(0) - j(0) + k(vx*By - vy*Bx)
        // So the force has components in the direction perpendicular to both v and B
        let magnetic_force_vector = Vec2::new(
            charge.velocity.y * magnetic_field.x, // Simplified 2D cross product
            -charge.velocity.x * magnetic_field.x
        ) * charge.charge;

        electric_force + magnetic_force_vector
    }

    /// Update mobile charges based on electromagnetic forces
    pub fn update_charges(&mut self, dt: f64) {
        for charge in &mut self.charges {
            if !charge.fixed {
                let force = self.electromagnetic_force_on_charge(charge);

                // F = ma => a = F/m
                let acceleration = force / charge.mass;

                // Update velocity and position
                charge.velocity += acceleration * dt;
                charge.position += charge.velocity * dt;
            }
        }
    }

    /// Get all charges
    pub fn charges(&self) -> &[ElectricCharge] {
        &self.charges
    }

    /// Get all current elements
    pub fn currents(&self) -> &[CurrentElement] {
        &self.currents
    }

    /// Get all wires
    pub fn wires(&self) -> &[Wire] {
        &self.wires
    }

    /// Get all capacitors
    pub fn capacitors(&self) -> &[Capacitor] {
        &self.capacitors
    }

    /// Get all inductors
    pub fn inductors(&self) -> &[Inductor] {
        &self.inductors
    }

    /// Clear all electromagnetic elements
    pub fn clear(&mut self) {
        self.charges.clear();
        self.currents.clear();
        self.wires.clear();
        self.capacitors.clear();
        self.inductors.clear();
    }
}

/// Circuit analysis utilities
pub struct CircuitAnalyzer {
    /// Wires in the circuit
    wires: Vec<Wire>,
    /// Capacitors in the circuit
    capacitors: Vec<Capacitor>,
    /// Inductors in the circuit
    inductors: Vec<Inductor>,
    /// Voltage sources (position, voltage)
    voltage_sources: Vec<(Vec2, f64)>,
}

impl CircuitAnalyzer {
    /// Create a new circuit analyzer
    pub fn new() -> Self {
        Self {
            wires: Vec::new(),
            capacitors: Vec::new(),
            inductors: Vec::new(),
            voltage_sources: Vec::new(),
        }
    }

    /// Add a wire to the circuit
    pub fn add_wire(&mut self, wire: Wire) {
        self.wires.push(wire);
    }

    /// Add a capacitor to the circuit
    pub fn add_capacitor(&mut self, capacitor: Capacitor) {
        self.capacitors.push(capacitor);
    }

    /// Add an inductor to the circuit
    pub fn add_inductor(&mut self, inductor: Inductor) {
        self.inductors.push(inductor);
    }

    /// Add a voltage source
    pub fn add_voltage_source(&mut self, position: Vec2, voltage: f64) {
        self.voltage_sources.push((position, voltage));
    }

    /// Calculate total resistance of the circuit
    pub fn total_resistance(&self) -> f64 {
        self.wires.iter().map(|wire| wire.total_resistance()).sum()
    }

    /// Calculate total capacitance of the circuit
    pub fn total_capacitance(&self) -> f64 {
        1.0 / self.capacitors.iter().map(|cap| 1.0 / cap.capacitance()).sum::<f64>()
    }

    /// Calculate total inductance of the circuit
    pub fn total_inductance(&self) -> f64 {
        self.inductors.iter().map(|ind| ind.inductance()).sum()
    }

    /// Calculate RC time constant
    pub fn rc_time_constant(&self) -> f64 {
        self.total_resistance() * self.total_capacitance()
    }

    /// Calculate RL time constant
    pub fn rl_time_constant(&self) -> f64 {
        self.total_inductance() / self.total_resistance()
    }

    /// Calculate resonant frequency for LC circuit
    pub fn resonant_frequency(&self) -> f64 {
        if self.capacitors.is_empty() || self.inductors.is_empty() {
            return 0.0;
        }

        let l = self.total_inductance();
        let c = self.total_capacitance();

        1.0 / (2.0 * std::f64::consts::PI * (l * c).sqrt())
    }

    /// Analyze circuit for series/parallel combinations
    pub fn analyze_circuit(&self) -> CircuitAnalysis {
        let total_r = self.total_resistance();
        let total_c = self.total_capacitance();
        let total_l = self.total_inductance();
        let resonant_freq = self.resonant_frequency();

        CircuitAnalysis {
            total_resistance: total_r,
            total_capacitance: total_c,
            total_inductance: total_l,
            rc_time_constant: total_r * total_c,
            rl_time_constant: total_l / total_r,
            resonant_frequency: resonant_freq,
            quality_factor: if resonant_freq > 0.0 { total_r / (2.0 * std::f64::consts::PI * resonant_freq * total_l) } else { 0.0 },
        }
    }
}

/// Circuit analysis results
#[derive(Debug, Clone)]
pub struct CircuitAnalysis {
    /// Total resistance (Ω)
    pub total_resistance: f64,
    /// Total capacitance (F)
    pub total_capacitance: f64,
    /// Total inductance (H)
    pub total_inductance: f64,
    /// RC time constant (s)
    pub rc_time_constant: f64,
    /// RL time constant (s)
    pub rl_time_constant: f64,
    /// Resonant frequency (Hz)
    pub resonant_frequency: f64,
    /// Quality factor
    pub quality_factor: f64,
}

/// Maxwell's equations solver for time-varying fields
pub struct MaxwellSolver {
    /// Electric field grid
    electric_field: Vec<Vec<Vec2>>,
    /// Magnetic field grid
    magnetic_field: Vec<Vec<Vec2>>,
    /// Charge density grid
    charge_density: Vec<Vec<f64>>,
    /// Current density grid
    current_density: Vec<Vec<Vec2>>,

    /// Grid dimensions
    width: usize,
    height: usize,
    /// Cell size
    cell_size: f64,
    /// Time step
    time_step: f64,
    /// Speed of light
    c: f64,
}

impl MaxwellSolver {
    /// Create a new Maxwell's equations solver
    pub fn new(width: usize, height: usize, cell_size: f64) -> Self {
        let electric_field = vec![vec![Vec2::zeros(); height]; width];
        let magnetic_field = vec![vec![Vec2::zeros(); height]; width];
        let charge_density = vec![vec![0.0; height]; width];
        let current_density = vec![vec![Vec2::zeros(); height]; width];

        Self {
            electric_field,
            magnetic_field,
            charge_density,
            current_density,
            width,
            height,
            cell_size,
            time_step: 1e-12, // Very small time step for EM waves
            c: 3e8, // Speed of light
        }
    }

    /// Update electric field using Faraday's law: ∇ × E = -∂B/∂t
    pub fn update_electric_field(&mut self) {
        let mut new_electric_field = self.electric_field.clone();

        for i in 1..self.width - 1 {
            for j in 1..self.height - 1 {
                // Calculate curl of B (∇ × B)
                let db_dx = (self.magnetic_field[i + 1][j].x - self.magnetic_field[i - 1][j].x) / (2.0 * self.cell_size);
                let db_dy = (self.magnetic_field[i][j + 1].y - self.magnetic_field[i][j - 1].y) / (2.0 * self.cell_size);

                // Faraday's law: ∂E/∂t = -∇ × B
                let d_e_dt_x = -db_dy; // For 2D, simplified
                let d_e_dt_y = db_dx;

                new_electric_field[i][j].x += d_e_dt_x * self.time_step;
                new_electric_field[i][j].y += d_e_dt_y * self.time_step;
            }
        }

        self.electric_field = new_electric_field;
    }

    /// Update magnetic field using Ampere's law: ∇ × B = μ₀(J + ε₀ ∂E/∂t)
    pub fn update_magnetic_field(&mut self) {
        let mut new_magnetic_field = self.magnetic_field.clone();
        let mu_0 = 4.0 * std::f64::consts::PI * 1e-7; // Permeability
        let epsilon_0 = 8.85e-12; // Permittivity

        for i in 1..self.width - 1 {
            for j in 1..self.height - 1 {
                // Calculate curl of E (∇ × E)
                let de_dx = (self.electric_field[i + 1][j].y - self.electric_field[i - 1][j].y) / (2.0 * self.cell_size);
                let de_dy = (self.electric_field[i][j + 1].x - self.electric_field[i][j - 1].x) / (2.0 * self.cell_size);

                // Ampere's law: ∂B/∂t = ∇ × E - μ₀ J
                let d_b_dt_x = de_dy - mu_0 * self.current_density[i][j].x;
                let d_b_dt_y = -de_dx - mu_0 * self.current_density[i][j].y;

                new_magnetic_field[i][j].x += d_b_dt_x * self.time_step;
                new_magnetic_field[i][j].y += d_b_dt_y * self.time_step;
            }
        }

        self.magnetic_field = new_magnetic_field;
    }

    /// Update the Maxwell solver
    pub fn update(&mut self) {
        self.update_electric_field();
        self.update_magnetic_field();
    }

    /// Set electric field at a grid location
    pub fn set_electric_field(&mut self, i: usize, j: usize, field: Vec2) {
        if i < self.electric_field.len() && j < self.electric_field[i].len() {
            self.electric_field[i][j] = field;
        }
    }

    /// Set magnetic field at a grid location
    pub fn set_magnetic_field(&mut self, i: usize, j: usize, field: Vec2) {
        if i < self.magnetic_field.len() && j < self.magnetic_field[i].len() {
            self.magnetic_field[i][j] = field;
        }
    }

    /// Set charge density at a grid location
    pub fn set_charge_density(&mut self, i: usize, j: usize, density: f64) {
        if i < self.charge_density.len() && j < self.charge_density[i].len() {
            self.charge_density[i][j] = density;
        }
    }

    /// Set current density at a grid location
    pub fn set_current_density(&mut self, i: usize, j: usize, density: Vec2) {
        if i < self.current_density.len() && j < self.current_density[i].len() {
            self.current_density[i][j] = density;
        }
    }

    /// Get electric field at a grid location
    pub fn get_electric_field(&self, i: usize, j: usize) -> Vec2 {
        if i < self.electric_field.len() && j < self.electric_field[i].len() {
            self.electric_field[i][j]
        } else {
            Vec2::zeros()
        }
    }

    /// Get magnetic field at a grid location
    pub fn get_magnetic_field(&self, i: usize, j: usize) -> Vec2 {
        if i < self.magnetic_field.len() && j < self.magnetic_field[i].len() {
            self.magnetic_field[i][j]
        } else {
            Vec2::zeros()
        }
    }

    /// Get charge density at a grid location
    pub fn get_charge_density(&self, i: usize, j: usize) -> f64 {
        if i < self.charge_density.len() && j < self.charge_density[i].len() {
            self.charge_density[i][j]
        } else {
            0.0
        }
    }

    /// Get current density at a grid location
    pub fn get_current_density(&self, i: usize, j: usize) -> Vec2 {
        if i < self.current_density.len() && j < self.current_density[i].len() {
            self.current_density[i][j]
        } else {
            Vec2::zeros()
        }
    }
}
