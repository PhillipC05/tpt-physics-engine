//! Acoustics Simulation Module
//!
//! This module provides comprehensive acoustics simulation including:
//! - Wave equation solver for sound propagation
//! - Sound propagation in different media
//! - Acoustic materials and absorption
//! - Doppler effect calculations
//! - Room acoustics and reverberation

use tpt_core::Vec2;
use std::f64::consts::PI;

/// Acoustic wave properties
#[derive(Debug, Clone)]
pub struct AcousticWave {
    /// Frequency (Hz)
    pub frequency: f64,
    /// Wavelength (m)
    pub wavelength: f64,
    /// Wave number (rad/m)
    pub wave_number: f64,
    /// Angular frequency (rad/s)
    pub angular_frequency: f64,
    /// Amplitude
    pub amplitude: f64,
    /// Phase (radians)
    pub phase: f64,
    /// Direction of propagation (unit vector)
    pub direction: Vec2,
    /// Speed of sound in medium (m/s)
    pub speed_of_sound: f64,
}

impl AcousticWave {
    /// Create a new acoustic wave
    pub fn new(frequency: f64, amplitude: f64, direction: Vec2, speed_of_sound: f64) -> Self {
        let angular_frequency = 2.0 * PI * frequency;
        let wavelength = speed_of_sound / frequency;
        let wave_number = 2.0 * PI / wavelength;

        Self {
            frequency,
            wavelength,
            wave_number,
            angular_frequency,
            amplitude,
            phase: 0.0,
            direction: direction.normalize(),
            speed_of_sound,
        }
    }

    /// Calculate pressure at a point and time
    pub fn pressure_at(&self, position: Vec2, time: f64) -> f64 {
        // p(x,t) = A * cos(k·x - ωt + φ)
        let k_dot_x = self.wave_number * (self.direction.x * position.x + self.direction.y * position.y);
        let argument = k_dot_x - self.angular_frequency * time + self.phase;

        self.amplitude * argument.cos()
    }

    /// Calculate particle velocity at a point and time
    pub fn particle_velocity_at(&self, position: Vec2, time: f64, air_density: f64) -> Vec2 {
        // v = (p / (ρ c)) * direction for plane waves
        let pressure = self.pressure_at(position, time);
        let velocity_magnitude = pressure / (air_density * self.speed_of_sound);

        self.direction * velocity_magnitude
    }

    /// Calculate acoustic intensity
    pub fn intensity(&self, air_density: f64) -> f64 {
        // I = (1/2) * ρ * c * v² = (1/2) * ρ * c * (p/(ρ c))² = p²/(2 ρ c)
        let p_rms = self.amplitude / 2.0_f64.sqrt(); // RMS pressure
        p_rms * p_rms / (2.0 * air_density * self.speed_of_sound)
    }

    /// Calculate sound pressure level (dB)
    pub fn sound_pressure_level(&self, reference_pressure: f64) -> f64 {
        // SPL = 20 * log10(p / p_ref)
        20.0 * (self.amplitude / reference_pressure).log10()
    }
}

/// Wave equation solver for 2D acoustic propagation
pub struct WaveEquationSolver {
    /// Pressure field (current time step)
    pub pressure: Vec<Vec<f64>>,
    /// Pressure field (previous time step)
    pub pressure_prev: Vec<Vec<f64>>,
    /// Pressure field (two steps ago)
    pub pressure_prev2: Vec<Vec<f64>>,
    /// Grid dimensions
    pub width: usize,
    pub height: usize,
    /// Cell size (m)
    pub cell_size: f64,
    /// Time step (s)
    pub time_step: f64,
    /// Speed of sound (m/s)
    pub speed_of_sound: f64,
    /// Air density (kg/m³)
    pub air_density: f64,
    /// Damping coefficient
    pub damping: f64,
    /// Boundary conditions
    pub boundaries: Vec<BoundaryCondition>,
}

impl WaveEquationSolver {
    /// Create a new wave equation solver
    pub fn new(width: usize, height: usize, cell_size: f64, speed_of_sound: f64) -> Self {
        let pressure = vec![vec![0.0; height]; width];
        let pressure_prev = vec![vec![0.0; height]; width];
        let pressure_prev2 = vec![vec![0.0; height]; width];

        Self {
            pressure,
            pressure_prev,
            pressure_prev2,
            width,
            height,
            cell_size,
            time_step: cell_size / speed_of_sound / 2.0, // CFL condition
            speed_of_sound,
            air_density: 1.225,
            damping: 0.0,
            boundaries: Vec::new(),
        }
    }

    /// Update the wave equation using finite difference method
    pub fn update(&mut self) {
        // Store current pressure as previous
        let mut new_pressure = self.pressure.clone();

        // Courant number for stability
        let courant = self.speed_of_sound * self.time_step / self.cell_size;
        let courant_squared = courant * courant;

        // Update interior points using 2D wave equation
        for i in 1..self.width - 1 {
            for j in 1..self.height - 1 {
                // ∂²p/∂t² = c² ∇²p
                // Discretized: p(t+dt) = 2p(t) - p(t-dt) + c² dt² ∇²p(t)

                let laplacian = (self.pressure[i+1][j] + self.pressure[i-1][j] +
                               self.pressure[i][j+1] + self.pressure[i][j-1] -
                               4.0 * self.pressure[i][j]) / (self.cell_size * self.cell_size);

                new_pressure[i][j] = 2.0 * self.pressure[i][j] - self.pressure_prev[i][j] +
                                   courant_squared * laplacian;

                // Apply damping
                if self.damping > 0.0 {
                    new_pressure[i][j] *= (1.0 - self.damping);
                }
            }
        }

        // Update boundary conditions
        self.apply_boundary_conditions(&mut new_pressure);

        // Shift time steps
        self.pressure_prev2 = self.pressure_prev.clone();
        self.pressure_prev = self.pressure.clone();
        self.pressure = new_pressure;
    }

    /// Apply boundary conditions
    fn apply_boundary_conditions(&self, new_pressure: &mut Vec<Vec<f64>>) {
        for boundary in &self.boundaries {
            match boundary.condition_type {
                BoundaryType::Dirichlet => {
                    // Fixed pressure
                    for &(i, j) in &boundary.cells {
                        if i < new_pressure.len() && j < new_pressure[i].len() {
                            new_pressure[i][j] = boundary.value;
                        }
                    }
                }
                BoundaryType::Neumann => {
                    // Fixed pressure gradient (normal derivative)
                    // Simplified: set adjacent cells
                    for &(i, j) in &boundary.cells {
                        if i < new_pressure.len() && j < new_pressure[i].len() {
                            // This is a simplified implementation
                            new_pressure[i][j] = boundary.value;
                        }
                    }
                }
                BoundaryType::Absorbing => {
                    // Absorbing boundary condition
                    for &(i, j) in &boundary.cells {
                        if i < new_pressure.len() && j < new_pressure[i].len() {
                            // Mur's absorbing boundary condition (simplified)
                            let c = self.speed_of_sound;
                            let dt = self.time_step;
                            let dx = self.cell_size;

                            if i > 0 && i < self.width - 1 {
                                new_pressure[i][j] = self.pressure[i-1][j] +
                                                   (c * dt - dx) / (c * dt + dx) *
                                                   (new_pressure[i+1][j] - self.pressure[i][j]);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Add a source at a grid location
    pub fn add_source(&mut self, i: usize, j: usize, amplitude: f64, frequency: f64, time: f64) {
        if i < self.pressure.len() && j < self.pressure[i].len() {
            let source_pressure = amplitude * (2.0 * PI * frequency * time).sin();
            self.pressure[i][j] += source_pressure;
        }
    }

    /// Add a boundary condition
    pub fn add_boundary(&mut self, boundary: BoundaryCondition) {
        self.boundaries.push(boundary);
    }

    /// Get pressure at grid location
    pub fn get_pressure(&self, i: usize, j: usize) -> f64 {
        if i < self.pressure.len() && j < self.pressure[i].len() {
            self.pressure[i][j]
        } else {
            0.0
        }
    }

    /// Calculate acoustic energy in the domain
    pub fn acoustic_energy(&self) -> f64 {
        let mut energy = 0.0;
        for i in 0..self.width {
            for j in 0..self.height {
                let p = self.pressure[i][j];
                let kinetic_energy = 0.5 * self.air_density * (p / (self.air_density * self.speed_of_sound)).powi(2);
                let potential_energy = 0.5 * p * p / (self.air_density * self.speed_of_sound * self.speed_of_sound);
                energy += kinetic_energy + potential_energy;
            }
        }
        energy * self.cell_size * self.cell_size
    }
}

/// Boundary condition for wave equation
#[derive(Debug, Clone)]
pub struct BoundaryCondition {
    /// Boundary type
    pub condition_type: BoundaryType,
    /// Boundary value
    pub value: f64,
    /// Cells affected by this boundary
    pub cells: Vec<(usize, usize)>,
}

/// Types of boundary conditions
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BoundaryType {
    /// Fixed pressure (Dirichlet)
    Dirichlet,
    /// Fixed pressure gradient (Neumann)
    Neumann,
    /// Absorbing boundary
    Absorbing,
}

/// Sound propagation in different media
pub struct SoundPropagation {
    /// Source position
    pub source_position: Vec2,
    /// Source strength (acoustic power in Watts)
    pub source_strength: f64,
    /// Source frequency (Hz)
    pub source_frequency: f64,
    /// Atmospheric conditions
    pub atmosphere: AtmosphericConditions,
    /// Terrain/obstacles
    pub obstacles: Vec<Obstacle>,
}

impl SoundPropagation {
    /// Create a new sound propagation calculator
    pub fn new(source_position: Vec2, source_strength: f64, source_frequency: f64) -> Self {
        Self {
            source_position,
            source_strength,
            source_frequency,
            atmosphere: AtmosphericConditions::standard(),
            obstacles: Vec::new(),
        }
    }

    /// Calculate sound pressure level at a receiver position
    pub fn sound_pressure_level_at(&self, receiver_position: Vec2, time: f64) -> f64 {
        let distance = (receiver_position - self.source_position).magnitude();

        if distance < 1e-6 {
            return 194.0; // Very high SPL at source (theoretical)
        }

        // Spherical spreading loss
        let geometric_spreading = 20.0 * distance.log10();

        // Atmospheric absorption
        let atmospheric_absorption = self.atmosphere.absorption_coefficient(self.source_frequency) * distance;

        // Air absorption in dB
        let air_absorption_db = atmospheric_absorption * 8.686; // Convert to dB

        // Source strength to reference SPL
        let reference_distance = 1.0; // 1 meter
        let source_spl = 120.0 + 10.0 * (self.source_strength / 1e-12).log10(); // Reference: 1e-12 W

        // Total SPL
        source_spl - geometric_spreading - air_absorption_db
    }

    /// Calculate transmission loss due to obstacles
    pub fn transmission_loss_obstacles(&self, receiver_position: Vec2) -> f64 {
        let mut total_loss = 0.0;

        for obstacle in &self.obstacles {
            let distance_to_obstacle = obstacle.distance_to_line(self.source_position, receiver_position);
            if distance_to_obstacle < obstacle.width / 2.0 {
                // Obstacle is in the line of sight
                total_loss += obstacle.transmission_loss;
            }
        }

        total_loss
    }

    /// Calculate Doppler shift frequency
    pub fn doppler_shift(&self, receiver_velocity: Vec2, source_velocity: Vec2) -> f64 {
        let relative_velocity = receiver_velocity - source_velocity;
        let direction_to_source = (self.source_position - receiver_velocity).normalize();

        let radial_velocity = relative_velocity.x * direction_to_source.x +
                            relative_velocity.y * direction_to_source.y;

        // f' = f * (c + v_r) / (c - v_s)
        // Simplified for non-relativistic case
        let c = self.atmosphere.speed_of_sound;
        self.source_frequency * (c + radial_velocity) / c
    }

    /// Add an obstacle
    pub fn add_obstacle(&mut self, obstacle: Obstacle) {
        self.obstacles.push(obstacle);
    }
}

/// Atmospheric conditions for sound propagation
#[derive(Debug, Clone)]
pub struct AtmosphericConditions {
    /// Temperature (K)
    pub temperature: f64,
    /// Humidity (%)
    pub humidity: f64,
    /// Pressure (Pa)
    pub pressure: f64,
    /// Wind speed (m/s)
    pub wind_speed: f64,
    /// Wind direction (radians)
    pub wind_direction: f64,
    /// Speed of sound (m/s)
    pub speed_of_sound: f64,
}

impl AtmosphericConditions {
    /// Standard atmospheric conditions
    pub fn standard() -> Self {
        Self {
            temperature: 293.15, // 20°C
            humidity: 50.0,      // 50%
            pressure: 101325.0,  // 1 atm
            wind_speed: 0.0,
            wind_direction: 0.0,
            speed_of_sound: 343.0,
        }
    }

    /// Calculate atmospheric absorption coefficient
    pub fn absorption_coefficient(&self, frequency: f64) -> f64 {
        // Simplified atmospheric absorption model
        // α = (frequency² / (2π²)) * (viscosity terms + relaxation terms)

        let viscosity_term = 1.84e-11 * (self.temperature / 293.15).powf(0.5);
        let relaxation_term = 4.35e-10 * self.humidity * (0.02 + frequency / (frequency + 36.0));

        frequency * frequency * (viscosity_term + relaxation_term)
    }

    /// Calculate speed of sound
    pub fn update_speed_of_sound(&mut self) {
        // c = sqrt(γRT/M) where M is molar mass of air
        let gamma = 1.4; // Ratio of specific heats
        let r = 287.05; // Gas constant for air (J/kg·K)
        let molar_mass = 0.02897; // kg/mol

        self.speed_of_sound = (gamma * r * self.temperature / molar_mass).sqrt();
    }
}

/// Acoustic obstacle/material
#[derive(Debug, Clone)]
pub struct Obstacle {
    /// Position
    pub position: Vec2,
    /// Width (m)
    pub width: f64,
    /// Height (m)
    pub height: f64,
    /// Transmission loss (dB)
    pub transmission_loss: f64,
    /// Absorption coefficient
    pub absorption_coefficient: f64,
}

impl Obstacle {
    /// Create a new obstacle
    pub fn new(position: Vec2, width: f64, height: f64, transmission_loss: f64) -> Self {
        Self {
            position,
            width,
            height,
            transmission_loss,
            absorption_coefficient: 0.1, // Default
        }
    }

    /// Calculate distance from point to line segment
    pub fn distance_to_line(&self, start: Vec2, end: Vec2) -> f64 {
        let line_vector = end - start;
        let point_vector = self.position - start;

        let line_length = line_vector.magnitude();
        if line_length < 1e-6 {
            return point_vector.magnitude();
        }

        let t = (point_vector.x * line_vector.x + point_vector.y * line_vector.y) / (line_length * line_length);
        let t_clamped = t.clamp(0.0, 1.0);

        let closest_point = start + line_vector * t_clamped;
        (self.position - closest_point).magnitude()
    }
}

/// Room acoustics calculator
pub struct RoomAcoustics {
    /// Room dimensions (m)
    pub dimensions: Vec2,
    /// Wall absorption coefficients
    pub wall_absorption: f64,
    /// Air absorption coefficient (m⁻¹)
    pub air_absorption: f64,
    /// Reverberation time (s)
    pub reverberation_time: f64,
    /// Source positions
    pub sources: Vec<Vec2>,
    /// Receiver positions
    pub receivers: Vec<Vec2>,
}

impl RoomAcoustics {
    /// Create a new room acoustics calculator
    pub fn new(dimensions: Vec2) -> Self {
        Self {
            dimensions,
            wall_absorption: 0.1, // Typical concrete
            air_absorption: 0.005, // m⁻¹ at 1000 Hz
            reverberation_time: 0.0,
            sources: Vec::new(),
            receivers: Vec::new(),
        }
    }

    /// Calculate reverberation time using Sabine's formula
    pub fn calculate_reverberation_time(&mut self, volume: f64, surface_area: f64) {
        // T = 0.161 * V / (A * ᾱ)
        // where A is total absorption, ᾱ is average absorption coefficient
        let total_absorption = surface_area * self.wall_absorption;
        self.reverberation_time = 0.161 * volume / total_absorption;
    }

    /// Calculate sound pressure level at receiver from source
    pub fn spl_at_receiver(&self, source_index: usize, receiver_index: usize, source_power: f64) -> f64 {
        if source_index >= self.sources.len() || receiver_index >= self.receivers.len() {
            return 0.0;
        }

        let source_pos = self.sources[source_index];
        let receiver_pos = self.receivers[receiver_index];
        let distance = (receiver_pos - source_pos).magnitude();

        // Direct sound
        let direct_spl = 120.0 + 10.0 * (source_power / 1e-12).log10() - 20.0 * distance.log10();

        // Reverberant sound (simplified)
        let reverberant_spl = 10.0 * (self.reverberation_time / 0.5).log10() + direct_spl - 10.0;

        // Combine direct and reverberant (simplified)
        10.0 * (10.0_f64.powf(direct_spl / 10.0) + 10.0_f64.powf(reverberant_spl / 10.0)).log10()
    }

    /// Calculate clarity (C80) - ratio of early to late energy
    pub fn clarity_c80(&self, source_index: usize, receiver_index: usize) -> f64 {
        // Simplified: assume early energy is direct sound, late is reverberant
        let direct_energy = 1.0; // Normalized
        let late_energy = 10.0_f64.powf(-self.reverberation_time / 0.08); // 80ms integration time

        10.0 * (direct_energy / late_energy).log10()
    }

    /// Calculate definition (D50) - ratio of early to total energy
    pub fn definition_d50(&self, source_index: usize, receiver_index: usize) -> f64 {
        // Simplified: assume early energy within 50ms
        let early_energy = 1.0; // Normalized
        let total_energy = early_energy + 10.0_f64.powf(-self.reverberation_time / 0.05);

        early_energy / total_energy * 100.0 // Percentage
    }

    /// Add a sound source
    pub fn add_source(&mut self, position: Vec2) {
        self.sources.push(position);
    }

    /// Add a receiver
    pub fn add_receiver(&mut self, position: Vec2) {
        self.receivers.push(position);
    }

    /// Calculate room volume
    pub fn volume(&self) -> f64 {
        self.dimensions.x * self.dimensions.y * 3.0 // Assume 3m height
    }

    /// Calculate room surface area
    pub fn surface_area(&self) -> f64 {
        2.0 * (self.dimensions.x * self.dimensions.y +
               self.dimensions.x * 3.0 +
               self.dimensions.y * 3.0)
    }
}

/// Acoustic material properties
pub struct AcousticMaterial {
    /// Material name
    pub name: String,
    /// Absorption coefficient (0-1)
    pub absorption_coefficient: f64,
    /// Scattering coefficient (0-1)
    pub scattering_coefficient: f64,
    /// Transmission loss (dB)
    pub transmission_loss: f64,
    /// Impedance (Pa·s/m)
    pub impedance: f64,
    /// Speed of sound in material (m/s)
    pub speed_of_sound: f64,
}

impl AcousticMaterial {
    /// Create air
    pub fn air() -> Self {
        Self {
            name: "Air".to_string(),
            absorption_coefficient: 0.01,
            scattering_coefficient: 0.0,
            transmission_loss: 0.0,
            impedance: 413.0, // ρc for air
            speed_of_sound: 343.0,
        }
    }

    /// Create concrete
    pub fn concrete() -> Self {
        Self {
            name: "Concrete".to_string(),
            absorption_coefficient: 0.05,
            scattering_coefficient: 0.1,
            transmission_loss: 40.0,
            impedance: 8000.0, // Approximate
            speed_of_sound: 3200.0,
        }
    }

    /// Create carpet
    pub fn carpet() -> Self {
        Self {
            name: "Carpet".to_string(),
            absorption_coefficient: 0.3,
            scattering_coefficient: 0.2,
            transmission_loss: 10.0,
            impedance: 1000.0, // Approximate
            speed_of_sound: 50.0, // Very slow in porous materials
        }
    }

    /// Calculate reflection coefficient
    pub fn reflection_coefficient(&self, incident_impedance: f64) -> f64 {
        (self.impedance - incident_impedance) / (self.impedance + incident_impedance)
    }

    /// Calculate transmission coefficient
    pub fn transmission_coefficient(&self, incident_impedance: f64) -> f64 {
        2.0 * incident_impedance / (self.impedance + incident_impedance)
    }
}

/// Psychoacoustic calculations
pub struct Psychoacoustics {
    /// Reference sound pressure (20 μPa)
    pub reference_pressure: f64,
    /// Critical bandwidths for different frequencies
    pub critical_bands: Vec<(f64, f64)>,
}

impl Psychoacoustics {
    /// Create a new psychoacoustics calculator
    pub fn new() -> Self {
        // Bark scale critical bands (approximate)
        let critical_bands = vec![
            (20.0, 100.0),    // Band 1
            (100.0, 200.0),   // Band 2
            (200.0, 300.0),   // Band 3
            (300.0, 400.0),   // Band 4
            (400.0, 510.0),   // Band 5
            (510.0, 630.0),   // Band 6
            (630.0, 770.0),   // Band 7
            (770.0, 920.0),   // Band 8
            (920.0, 1080.0),  // Band 9
            (1080.0, 1270.0), // Band 10
            (1270.0, 1480.0), // Band 11
            (1480.0, 1720.0), // Band 12
            (1720.0, 2000.0), // Band 13
            (2000.0, 2320.0), // Band 14
            (2320.0, 2700.0), // Band 15
            (2700.0, 3150.0), // Band 16
            (3150.0, 3700.0), // Band 17
            (3700.0, 4400.0), // Band 18
            (4400.0, 5300.0), // Band 19
            (5300.0, 6400.0), // Band 20
            (6400.0, 7700.0), // Band 21
            (7700.0, 9500.0), // Band 22
            (9500.0, 12000.0), // Band 23
            (12000.0, 15500.0), // Band 24
        ];

        Self {
            reference_pressure: 20e-6,
            critical_bands,
        }
    }

    /// Calculate A-weighted sound pressure level
    pub fn a_weighted_spl(&self, frequency: f64, spl: f64) -> f64 {
        // A-weighting curve approximation
        let f = frequency;
        let a_weighting = if f < 10.0 {
            -70.4
        } else if f < 12.5 {
            -63.4
        } else if f < 16.0 {
            -56.7
        } else if f < 20.0 {
            -50.5
        } else if f < 25.0 {
            -44.7
        } else if f < 31.5 {
            -39.4
        } else if f < 40.0 {
            -34.6
        } else if f < 50.0 {
            -30.2
        } else if f < 63.0 {
            -26.2
        } else if f < 80.0 {
            -22.5
        } else if f < 100.0 {
            -19.1
        } else if f < 125.0 {
            -16.1
        } else if f < 160.0 {
            -13.4
        } else if f < 200.0 {
            -10.9
        } else if f < 250.0 {
            -8.6
        } else if f < 315.0 {
            -6.6
        } else if f < 400.0 {
            -4.8
        } else if f < 500.0 {
            -3.2
        } else if f < 630.0 {
            -1.9
        } else if f < 800.0 {
            -0.8
        } else if f < 1000.0 {
            0.0
        } else if f < 1250.0 {
            0.6
        } else if f < 1600.0 {
            1.0
        } else if f < 2000.0 {
            1.2
        } else if f < 2500.0 {
            1.3
        } else if f < 3150.0 {
            1.2
        } else if f < 4000.0 {
            1.0
        } else if f < 5000.0 {
            0.5
        } else if f < 6300.0 {
            -0.1
        } else if f < 8000.0 {
            -1.1
        } else if f < 10000.0 {
            -2.5
        } else if f < 12500.0 {
            -4.3
        } else if f < 16000.0 {
            -6.6
        } else if f < 20000.0 {
            -9.3
        } else {
            -12.0
        };

        spl + a_weighting
    }

    /// Calculate loudness level (phones) from SPL
    pub fn loudness_level(&self, spl: f64, frequency: f64) -> f64 {
        // Simplified Fletcher-Munson curves approximation
        if frequency < 1000.0 {
            // Low frequencies need more SPL for same loudness
            spl + (1000.0 - frequency).log10() * 10.0
        } else if frequency > 4000.0 {
            // High frequencies need more SPL for same loudness
            spl + (frequency - 4000.0).log10() * 5.0
        } else {
            spl // Reference at 1000 Hz
        }
    }

    /// Calculate Bark scale frequency
    pub fn bark_scale(&self, frequency: f64) -> f64 {
        // z = 13 * arctan(0.00076 * f) + 3.5 * arctan((f/7500)²)
        let f = frequency;
        13.0 * (0.00076 * f).atan() + 3.5 * ((f / 7500.0).powi(2)).atan()
    }

    /// Calculate masking threshold
    pub fn masking_threshold(&self, masker_spl: f64, masker_frequency: f64, test_frequency: f64) -> f64 {
        // Simplified masking model
        let frequency_distance = (test_frequency - masker_frequency).abs();
        let bark_distance = (self.bark_scale(test_frequency) - self.bark_scale(masker_frequency)).abs();

        if bark_distance < 1.0 {
            // Within critical band
            masker_spl - 10.0 * bark_distance
        } else {
            // Outside critical band
            masker_spl - 20.0 - 10.0 * bark_distance
        }
    }
}
