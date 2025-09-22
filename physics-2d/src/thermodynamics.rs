//! Thermodynamics Simulation Module
//!
//! This module provides comprehensive thermodynamics simulation including:
//! - Heat transfer (conduction, convection, radiation)
//! - Phase changes and latent heat
//! - Entropy calculations and thermodynamic cycles
//! - Thermodynamic state equations
//! - Heat engine analysis

use tpt_core::Vec2;
use std::f64::consts::PI;

/// Thermodynamic state of a system
#[derive(Debug, Clone)]
pub struct ThermodynamicState {
    /// Temperature (K)
    pub temperature: f64,
    /// Pressure (Pa)
    pub pressure: f64,
    /// Volume (m³)
    pub volume: f64,
    /// Internal energy (J)
    pub internal_energy: f64,
    /// Enthalpy (J)
    pub enthalpy: f64,
    /// Entropy (J/K)
    pub entropy: f64,
    /// Mass (kg)
    pub mass: f64,
    /// Specific heat capacity (J/kg·K)
    pub specific_heat: f64,
    /// Thermal conductivity (W/m·K)
    pub thermal_conductivity: f64,
    /// Phase of matter
    pub phase: MatterPhase,
}

impl ThermodynamicState {
    /// Create a new thermodynamic state
    pub fn new(temperature: f64, pressure: f64, volume: f64, mass: f64) -> Self {
        let mut state = Self {
            temperature,
            pressure,
            volume,
            internal_energy: 0.0,
            enthalpy: 0.0,
            entropy: 0.0,
            mass,
            specific_heat: 1000.0, // Default for water
            thermal_conductivity: 0.6, // Default for water
            phase: MatterPhase::Liquid,
        };
        state.update_derived_properties();
        state
    }

    /// Update derived thermodynamic properties
    pub fn update_derived_properties(&mut self) {
        // Internal energy (simplified)
        self.internal_energy = self.mass * self.specific_heat * (self.temperature - 273.15);

        // Enthalpy = U + PV
        self.enthalpy = self.internal_energy + self.pressure * self.volume;

        // Entropy (simplified Sackur-Tetrode for ideal gas, or empirical for others)
        if matches!(self.phase, MatterPhase::Gas) {
            // Ideal gas entropy approximation
            let r = 8.314; // Gas constant
            let n = self.mass / 0.029; // Approximate molecular weight for air
            self.entropy = n * r * (self.temperature.ln() + (self.volume / n).ln() + 2.5);
        } else {
            // Empirical entropy for liquids/solids
            self.entropy = self.mass * self.specific_heat * (self.temperature.ln() - 1.0);
        }
    }

    /// Calculate density (kg/m³)
    pub fn density(&self) -> f64 {
        self.mass / self.volume
    }

    /// Calculate specific volume (m³/kg)
    pub fn specific_volume(&self) -> f64 {
        self.volume / self.mass
    }

    /// Calculate thermal expansion coefficient (1/K)
    pub fn thermal_expansion_coefficient(&self) -> f64 {
        // Simplified: β = 1/V * (∂V/∂T)_P
        match self.phase {
            MatterPhase::Solid => 3e-5, // Typical for metals
            MatterPhase::Liquid => 2e-4, // Typical for water
            MatterPhase::Gas => 1.0 / self.temperature, // Ideal gas
        }
    }

    /// Calculate isothermal compressibility (1/Pa)
    pub fn isothermal_compressibility(&self) -> f64 {
        // Simplified: κ_T = -1/V * (∂V/∂P)_T
        match self.phase {
            MatterPhase::Solid => 1e-11, // Typical for solids
            MatterPhase::Liquid => 5e-10, // Typical for liquids
            MatterPhase::Gas => 1.0 / self.pressure, // Ideal gas
        }
    }
}

/// Phases of matter
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MatterPhase {
    /// Solid phase
    Solid,
    /// Liquid phase
    Liquid,
    /// Gas phase
    Gas,
    /// Plasma phase
    Plasma,
}

/// Heat transfer mechanisms
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HeatTransferMode {
    /// Conduction
    Conduction,
    /// Convection
    Convection,
    /// Radiation
    Radiation,
}

/// Heat conduction calculator
pub struct HeatConduction {
    /// Thermal conductivity (W/m·K)
    pub thermal_conductivity: f64,
    /// Cross-sectional area (m²)
    pub area: f64,
    /// Temperature gradient (K/m)
    pub temperature_gradient: f64,
    /// Length/thickness (m)
    pub length: f64,
}

impl HeatConduction {
    /// Create a new heat conduction calculator
    pub fn new(thermal_conductivity: f64, area: f64, length: f64) -> Self {
        Self {
            thermal_conductivity,
            area,
            temperature_gradient: 0.0,
            length,
        }
    }

    /// Calculate heat transfer rate by conduction (W)
    pub fn heat_transfer_rate(&self, delta_t: f64) -> f64 {
        // Q/t = -kA ΔT / L
        -self.thermal_conductivity * self.area * delta_t / self.length
    }

    /// Calculate thermal resistance (K/W)
    pub fn thermal_resistance(&self) -> f64 {
        self.length / (self.thermal_conductivity * self.area)
    }

    /// Calculate temperature at position using Fourier's law
    pub fn temperature_at_position(&self, x: f64, t1: f64, t2: f64) -> f64 {
        // Linear temperature distribution for steady state
        t1 + (t2 - t1) * (x / self.length)
    }
}

/// Convective heat transfer
pub struct HeatConvection {
    /// Heat transfer coefficient (W/m²·K)
    pub heat_transfer_coefficient: f64,
    /// Surface area (m²)
    pub area: f64,
    /// Fluid velocity (m/s)
    pub fluid_velocity: f64,
    /// Fluid properties
    pub fluid_properties: FluidProperties,
}

impl HeatConvection {
    /// Create a new heat convection calculator
    pub fn new(heat_transfer_coefficient: f64, area: f64) -> Self {
        Self {
            heat_transfer_coefficient,
            area,
            fluid_velocity: 0.0,
            fluid_properties: FluidProperties::air(),
        }
    }

    /// Calculate heat transfer rate by convection (W)
    pub fn heat_transfer_rate(&self, delta_t: f64) -> f64 {
        // Q/t = hA ΔT
        self.heat_transfer_coefficient * self.area * delta_t
    }

    /// Calculate Nusselt number
    pub fn nusselt_number(&self, characteristic_length: f64) -> f64 {
        // Nu = hL/k
        self.heat_transfer_coefficient * characteristic_length / self.fluid_properties.thermal_conductivity
    }

    /// Calculate Reynolds number
    pub fn reynolds_number(&self, characteristic_length: f64) -> f64 {
        // Re = ρvL/μ
        self.fluid_properties.density * self.fluid_velocity * characteristic_length / self.fluid_properties.viscosity
    }

    /// Calculate Prandtl number
    pub fn prandtl_number(&self) -> f64 {
        // Pr = μCp/k
        self.fluid_properties.viscosity * self.fluid_properties.specific_heat / self.fluid_properties.thermal_conductivity
    }

    /// Calculate convective heat transfer coefficient using empirical correlations
    pub fn calculate_heat_transfer_coefficient(&mut self, characteristic_length: f64, delta_t: f64) {
        let re = self.reynolds_number(characteristic_length);
        let pr = self.prandtl_number();

        // Simplified correlation for forced convection over flat plate
        let nu = 0.664 * re.powf(0.5) * pr.powf(1.0/3.0); // Laminar boundary layer

        self.heat_transfer_coefficient = nu * self.fluid_properties.thermal_conductivity / characteristic_length;
    }
}

/// Fluid properties for convection calculations
#[derive(Debug, Clone)]
pub struct FluidProperties {
    /// Density (kg/m³)
    pub density: f64,
    /// Specific heat capacity (J/kg·K)
    pub specific_heat: f64,
    /// Thermal conductivity (W/m·K)
    pub thermal_conductivity: f64,
    /// Dynamic viscosity (Pa·s)
    pub viscosity: f64,
    /// Prandtl number
    pub prandtl_number: f64,
}

impl FluidProperties {
    /// Air properties at standard conditions
    pub fn air() -> Self {
        Self {
            density: 1.225,
            specific_heat: 1005.0,
            thermal_conductivity: 0.025,
            viscosity: 1.81e-5,
            prandtl_number: 0.71,
        }
    }

    /// Water properties at room temperature
    pub fn water() -> Self {
        Self {
            density: 1000.0,
            specific_heat: 4186.0,
            thermal_conductivity: 0.6,
            viscosity: 1e-3,
            prandtl_number: 7.0,
        }
    }

    /// Update Prandtl number
    pub fn update_prandtl(&mut self) {
        self.prandtl_number = self.viscosity * self.specific_heat / self.thermal_conductivity;
    }
}

/// Thermal radiation
pub struct ThermalRadiation {
    /// Emissivity (0-1)
    pub emissivity: f64,
    /// Surface area (m²)
    pub area: f64,
    /// Stefan-Boltzmann constant (W/m²·K⁴)
    pub stefan_boltzmann: f64,
    /// View factor (0-1)
    pub view_factor: f64,
}

impl ThermalRadiation {
    /// Create a new thermal radiation calculator
    pub fn new(emissivity: f64, area: f64) -> Self {
        Self {
            emissivity,
            area,
            stefan_boltzmann: 5.67e-8,
            view_factor: 1.0, // Full view
        }
    }

    /// Calculate heat transfer rate by radiation (W)
    pub fn heat_transfer_rate(&self, t1: f64, t2: f64) -> f64 {
        // Q/t = εσA F (T₁⁴ - T₂⁴)
        self.emissivity * self.stefan_boltzmann * self.area * self.view_factor *
        (t1.powi(4) - t2.powi(4))
    }

    /// Calculate net radiation heat transfer between two surfaces
    pub fn net_heat_transfer(&self, t1: f64, t2: f64, emissivity2: f64) -> f64 {
        // For two infinite parallel plates
        let hr = self.stefan_boltzmann * (t1 + t2) * (t1.powi(2) + t2.powi(2));
        let resistance = 1.0/(self.emissivity * self.area) + 1.0/(emissivity2 * self.area) - self.area / (2.0 * self.area);
        hr * self.area * (t1 - t2) / resistance
    }

    /// Calculate blackbody spectral radiance (W/m²·sr·Hz)
    pub fn spectral_radiance(&self, frequency: f64, temperature: f64) -> f64 {
        // Planck's law: B_ν = (2hν³/c²) / (exp(hν/kT) - 1)
        let h = 6.626e-34; // Planck's constant
        let k = 1.381e-23; // Boltzmann constant
        let c = 3e8; // Speed of light

        let numerator = 2.0 * h * frequency.powi(3) / c.powi(2);
        let denominator = (h * frequency / (k * temperature)).exp() - 1.0;

        numerator / denominator
    }
}

/// Phase change and latent heat
pub struct PhaseChange {
    /// Latent heat of fusion (J/kg)
    pub latent_heat_fusion: f64,
    /// Latent heat of vaporization (J/kg)
    pub latent_heat_vaporization: f64,
    /// Melting/freezing temperature (K)
    pub melting_temperature: f64,
    /// Boiling/condensation temperature (K)
    pub boiling_temperature: f64,
    /// Current phase
    pub current_phase: MatterPhase,
}

impl PhaseChange {
    /// Create a new phase change calculator for water
    pub fn water() -> Self {
        Self {
            latent_heat_fusion: 334000.0, // J/kg
            latent_heat_vaporization: 2260000.0, // J/kg
            melting_temperature: 273.15, // 0°C
            boiling_temperature: 373.15, // 100°C
            current_phase: MatterPhase::Liquid,
        }
    }

    /// Calculate energy required for phase change (J)
    pub fn phase_change_energy(&self, mass: f64, from_phase: MatterPhase, to_phase: MatterPhase) -> f64 {
        match (from_phase, to_phase) {
            (MatterPhase::Solid, MatterPhase::Liquid) => mass * self.latent_heat_fusion,
            (MatterPhase::Liquid, MatterPhase::Solid) => -mass * self.latent_heat_fusion,
            (MatterPhase::Liquid, MatterPhase::Gas) => mass * self.latent_heat_vaporization,
            (MatterPhase::Gas, MatterPhase::Liquid) => -mass * self.latent_heat_vaporization,
            _ => 0.0,
        }
    }

    /// Check if phase change should occur
    pub fn should_phase_change(&self, temperature: f64, pressure: f64) -> Option<(MatterPhase, MatterPhase)> {
        match self.current_phase {
            MatterPhase::Solid => {
                if temperature > self.melting_temperature {
                    Some((MatterPhase::Solid, MatterPhase::Liquid))
                } else {
                    None
                }
            }
            MatterPhase::Liquid => {
                if temperature < self.melting_temperature {
                    Some((MatterPhase::Liquid, MatterPhase::Solid))
                } else if temperature > self.boiling_temperature {
                    Some((MatterPhase::Liquid, MatterPhase::Gas))
                } else {
                    None
                }
            }
            MatterPhase::Gas => {
                if temperature < self.boiling_temperature {
                    Some((MatterPhase::Gas, MatterPhase::Liquid))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Calculate saturation pressure using Clausius-Clapeyron equation
    pub fn saturation_pressure(&self, temperature: f64) -> f64 {
        // Simplified Clausius-Clapeyron: ln(P/P0) = -L/R (1/T - 1/T0)
        let r = 8.314; // Gas constant
        let p0 = 101325.0; // Standard pressure
        let t0 = self.boiling_temperature;

        let exponent = -self.latent_heat_vaporization / r * (1.0/temperature - 1.0/t0);
        p0 * exponent.exp()
    }
}

/// Thermodynamic cycle analysis
pub struct ThermodynamicCycle {
    /// Working fluid
    pub working_fluid: ThermodynamicState,
    /// Cycle type
    pub cycle_type: CycleType,
    /// Cycle states
    pub states: Vec<ThermodynamicState>,
    /// Heat added (J)
    pub heat_added: f64,
    /// Heat rejected (J)
    pub heat_rejected: f64,
    /// Work done (J)
    pub work_done: f64,
}

impl ThermodynamicCycle {
    /// Create a new thermodynamic cycle
    pub fn new(cycle_type: CycleType) -> Self {
        Self {
            working_fluid: ThermodynamicState::new(300.0, 101325.0, 0.001, 1.0),
            cycle_type,
            states: Vec::new(),
            heat_added: 0.0,
            heat_rejected: 0.0,
            work_done: 0.0,
        }
    }

    /// Analyze Otto cycle (gasoline engine)
    pub fn analyze_otto_cycle(&mut self, compression_ratio: f64, heat_added: f64) {
        // State 1: Intake (bottom dead center)
        let state1 = ThermodynamicState::new(300.0, 101325.0, 0.001, 1.0);
        self.states.push(state1.clone());

        // State 2: Compression (top dead center)
        let v2 = state1.volume / compression_ratio;
        let t2 = state1.temperature * compression_ratio.powf(0.4); // γ = 1.4 for air
        let state2 = ThermodynamicState::new(t2, state1.pressure * compression_ratio.powf(1.4), v2, state1.mass);
        self.states.push(state2.clone());

        // State 3: Combustion (constant volume heat addition)
        let t3 = t2 + heat_added / (state2.mass * state2.specific_heat);
        let state3 = ThermodynamicState::new(t3, state2.pressure * (t3 / t2), v2, state2.mass);
        self.states.push(state3.clone());

        // State 4: Expansion (bottom dead center)
        let v4 = state1.volume;
        let t4 = t3 * (1.0 / compression_ratio).powf(0.4);
        let state4 = ThermodynamicState::new(t4, state3.pressure * (1.0 / compression_ratio).powf(1.4), v4, state3.mass);
        self.states.push(state4.clone());

        // Calculate cycle parameters
        self.heat_added = heat_added;
        self.heat_rejected = state4.mass * state4.specific_heat * (state4.temperature - state1.temperature);
        self.work_done = self.heat_added - self.heat_rejected;
    }

    /// Analyze Rankine cycle (steam turbine)
    pub fn analyze_rankine_cycle(&mut self, boiler_pressure: f64, condenser_pressure: f64) {
        // Simplified Rankine cycle analysis
        let t_boiler = 600.0; // K
        let t_condenser = 300.0; // K

        // State 1: Saturated liquid at condenser pressure
        let state1 = ThermodynamicState::new(t_condenser, condenser_pressure, 0.001, 1.0);
        self.states.push(state1.clone());

        // State 2: Superheated steam at boiler pressure
        let state2 = ThermodynamicState::new(t_boiler, boiler_pressure, 0.002, state1.mass);
        self.states.push(state2.clone());

        // State 3: Expanded steam at condenser pressure
        let state3 = ThermodynamicState::new(t_condenser, condenser_pressure, 0.01, state2.mass);
        self.states.push(state3.clone());

        // Calculate cycle parameters
        self.heat_added = state2.mass * state2.specific_heat * (state2.temperature - state1.temperature);
        self.heat_rejected = state3.mass * state3.specific_heat * (state3.temperature - state1.temperature);
        self.work_done = self.heat_added - self.heat_rejected;
    }

    /// Calculate thermal efficiency
    pub fn thermal_efficiency(&self) -> f64 {
        if self.heat_added > 0.0 {
            self.work_done / self.heat_added
        } else {
            0.0
        }
    }

    /// Calculate mean effective pressure
    pub fn mean_effective_pressure(&self, displacement_volume: f64) -> f64 {
        self.work_done / displacement_volume
    }

    /// Calculate specific fuel consumption
    pub fn specific_fuel_consumption(&self, fuel_energy_density: f64) -> f64 {
        if self.work_done > 0.0 {
            fuel_energy_density / self.work_done
        } else {
            0.0
        }
    }
}

/// Types of thermodynamic cycles
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CycleType {
    /// Otto cycle (spark ignition engine)
    Otto,
    /// Diesel cycle (compression ignition engine)
    Diesel,
    /// Rankine cycle (steam power plant)
    Rankine,
    /// Brayton cycle (gas turbine)
    Brayton,
    /// Refrigeration cycle
    Refrigeration,
}

/// Heat transfer analysis
pub struct HeatTransferAnalysis {
    /// Conduction calculator
    pub conduction: HeatConduction,
    /// Convection calculator
    pub convection: HeatConvection,
    /// Radiation calculator
    pub radiation: ThermalRadiation,
    /// Phase change calculator
    pub phase_change: PhaseChange,
    /// Thermodynamic cycle
    pub cycle: ThermodynamicCycle,
}

impl HeatTransferAnalysis {
    /// Create a new heat transfer analysis
    pub fn new() -> Self {
        Self {
            conduction: HeatConduction::new(0.6, 1.0, 0.01),
            convection: HeatConvection::new(10.0, 1.0),
            radiation: ThermalRadiation::new(0.9, 1.0),
            phase_change: PhaseChange::water(),
            cycle: ThermodynamicCycle::new(CycleType::Otto),
        }
    }

    /// Calculate total heat transfer rate
    pub fn total_heat_transfer(&self, t_surface: f64, t_fluid: f64, t_surroundings: f64) -> f64 {
        let q_conduction = self.conduction.heat_transfer_rate(t_surface - t_fluid);
        let q_convection = self.convection.heat_transfer_rate(t_surface - t_fluid);
        let q_radiation = self.radiation.heat_transfer_rate(t_surface, t_surroundings);

        q_conduction + q_convection + q_radiation
    }

    /// Calculate overall heat transfer coefficient
    pub fn overall_heat_transfer_coefficient(&self) -> f64 {
        let h_conduction = 1.0 / self.conduction.thermal_resistance();
        let h_convection = self.convection.heat_transfer_coefficient;
        let h_radiation = self.radiation.emissivity * self.radiation.stefan_boltzmann *
                         (self.convection.fluid_properties.specific_heat + 100.0) * 100.0; // Simplified

        h_conduction + h_convection + h_radiation
    }

    /// Calculate log mean temperature difference
    pub fn log_mean_temperature_difference(&self, t_hot_in: f64, t_hot_out: f64, t_cold_in: f64, t_cold_out: f64) -> f64 {
        let delta_t1 = t_hot_in - t_cold_out;
        let delta_t2 = t_hot_out - t_cold_in;

        if delta_t1 == delta_t2 {
            delta_t1
        } else {
            (delta_t1 - delta_t2) / (delta_t1 / delta_t2).ln()
        }
    }

    /// Calculate effectiveness of heat exchanger
    pub fn heat_exchanger_effectiveness(&self, c_min: f64, c_max: f64, ntua: f64) -> f64 {
        // ε = 1 - exp(-NTU) for C_min/C_max = 0 (counter-flow, one fluid mixed)
        1.0 - (-ntua).exp()
    }
}

/// Entropy calculations
pub struct EntropyAnalysis {
    /// System states
    pub states: Vec<ThermodynamicState>,
    /// Reference temperature (K)
    pub reference_temperature: f64,
    /// Reference pressure (Pa)
    pub reference_pressure: f64,
}

impl EntropyAnalysis {
    /// Create a new entropy analysis
    pub fn new() -> Self {
        Self {
            states: Vec::new(),
            reference_temperature: 298.15, // 25°C
            reference_pressure: 101325.0,  // 1 atm
        }
    }

    /// Calculate entropy change for ideal gas
    pub fn entropy_change_ideal_gas(&self, state1: &ThermodynamicState, state2: &ThermodynamicState) -> f64 {
        let r = 8.314; // Gas constant
        let n = state1.mass / 0.029; // Approximate moles for air

        let s1 = n * r * (state1.temperature.ln() + (state1.volume / n).ln());
        let s2 = n * r * (state2.temperature.ln() + (state2.volume / n).ln());

        s2 - s1
    }

    /// Calculate entropy generation in heat transfer
    pub fn entropy_generation_heat_transfer(&self, q: f64, t_high: f64, t_low: f64) -> f64 {
        // σ = ∫ dQ_rev/T = Q/T_low - Q/T_high
        q / t_low - q / t_high
    }

    /// Calculate exergy (available work)
    pub fn exergy(&self, state: &ThermodynamicState) -> f64 {
        // Exergy = (U - U0) + P0(V - V0) - T0(S - S0)
        let u0 = state.mass * state.specific_heat * (self.reference_temperature - 273.15);
        let pv_term = self.reference_pressure * (state.volume - state.mass / state.density());
        let ts_term = self.reference_temperature * (state.entropy - state.mass * state.specific_heat * (self.reference_temperature.ln() - 1.0));

        (state.internal_energy - u0) + pv_term - ts_term
    }

    /// Calculate second law efficiency
    pub fn second_law_efficiency(&self, work_actual: f64, work_maximum: f64) -> f64 {
        if work_maximum > 0.0 {
            work_actual / work_maximum
        } else {
            0.0
        }
    }
}
