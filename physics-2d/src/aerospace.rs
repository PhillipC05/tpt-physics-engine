//! Aerospace Engineering Simulation Module
//!
//! This module provides comprehensive aerospace engineering simulation including:
//! - Aerodynamics (lift, drag, moment calculations)
//! - Propulsion models (rockets, jets, turbofans)
//! - Trajectory optimization and orbital mechanics
//! - Atmospheric modeling and wind effects
//! - Aircraft stability and control analysis

use tpt_core::Vec2;
use std::f64::consts::PI;

/// Aircraft or spacecraft state
#[derive(Debug, Clone)]
pub struct AircraftState {
    /// Position (m)
    pub position: Vec2,
    /// Velocity (m/s)
    pub velocity: Vec2,
    /// Acceleration (m/s²)
    pub acceleration: Vec2,
    /// Mass (kg)
    pub mass: f64,
    /// Angle of attack (radians)
    pub angle_of_attack: f64,
    /// Sideslip angle (radians)
    pub sideslip_angle: f64,
    /// Pitch angle (radians)
    pub pitch_angle: f64,
    /// Yaw angle (radians)
    pub yaw_angle: f64,
    /// Roll angle (radians)
    pub roll_angle: f64,
    /// Angular velocity (rad/s)
    pub angular_velocity: Vec2,
}

impl AircraftState {
    /// Create a new aircraft state
    pub fn new(position: Vec2, velocity: Vec2, mass: f64) -> Self {
        Self {
            position,
            velocity,
            acceleration: Vec2::zeros(),
            mass,
            angle_of_attack: 0.0,
            sideslip_angle: 0.0,
            pitch_angle: 0.0,
            yaw_angle: 0.0,
            roll_angle: 0.0,
            angular_velocity: Vec2::zeros(),
        }
    }

    /// Calculate airspeed (m/s)
    pub fn airspeed(&self) -> f64 {
        self.velocity.magnitude()
    }

    /// Calculate Mach number
    pub fn mach_number(&self, speed_of_sound: f64) -> f64 {
        self.airspeed() / speed_of_sound
    }

    /// Calculate dynamic pressure (Pa)
    pub fn dynamic_pressure(&self, air_density: f64) -> f64 {
        0.5 * air_density * self.airspeed().powi(2)
    }

    /// Calculate Reynolds number
    pub fn reynolds_number(&self, air_density: f64, air_viscosity: f64, characteristic_length: f64) -> f64 {
        air_density * self.airspeed() * characteristic_length / air_viscosity
    }
}

/// Aerodynamic coefficients
#[derive(Debug, Clone)]
pub struct AeroCoefficients {
    /// Lift coefficient
    pub cl: f64,
    /// Drag coefficient
    pub cd: f64,
    /// Moment coefficient
    pub cm: f64,
    /// Side force coefficient
    pub cy: f64,
    /// Rolling moment coefficient
    pub cl_roll: f64,
    /// Yawing moment coefficient
    pub cn: f64,
}

impl AeroCoefficients {
    /// Create new aerodynamic coefficients
    pub fn new() -> Self {
        Self {
            cl: 0.0,
            cd: 0.0,
            cm: 0.0,
            cy: 0.0,
            cl_roll: 0.0,
            cn: 0.0,
        }
    }

    /// Calculate lift coefficient using thin airfoil theory
    pub fn lift_coefficient_thin_airfoil(angle_of_attack: f64) -> f64 {
        2.0 * PI * angle_of_attack
    }

    /// Calculate drag coefficient (simplified)
    pub fn drag_coefficient_polar(lift_coefficient: f64, zero_lift_drag: f64, induced_drag_factor: f64) -> f64 {
        zero_lift_drag + induced_drag_factor * lift_coefficient.powi(2)
    }
}

/// Wing geometry and properties
#[derive(Debug, Clone)]
pub struct WingGeometry {
    /// Wing area (m²)
    pub area: f64,
    /// Wing span (m)
    pub span: f64,
    /// Mean aerodynamic chord (m)
    pub mac: f64,
    /// Aspect ratio
    pub aspect_ratio: f64,
    /// Taper ratio
    pub taper_ratio: f64,
    /// Sweep angle (radians)
    pub sweep_angle: f64,
    /// Dihedral angle (radians)
    pub dihedral_angle: f64,
}

impl WingGeometry {
    /// Create a new wing geometry
    pub fn new(area: f64, span: f64, mac: f64) -> Self {
        let aspect_ratio = span * span / area;
        Self {
            area,
            span,
            mac,
            aspect_ratio,
            taper_ratio: 1.0, // Default rectangular
            sweep_angle: 0.0,
            dihedral_angle: 0.0,
        }
    }

    /// Calculate induced drag factor
    pub fn induced_drag_factor(&self) -> f64 {
        1.0 / (PI * self.aspect_ratio * 0.8) // Oswald efficiency factor
    }
}

/// Aerodynamics calculator
pub struct AerodynamicsCalculator {
    /// Wing geometry
    pub wing: WingGeometry,
    /// Reference air density (kg/m³)
    pub air_density: f64,
    /// Reference air viscosity (Pa·s)
    pub air_viscosity: f64,
    /// Speed of sound (m/s)
    pub speed_of_sound: f64,
}

impl AerodynamicsCalculator {
    /// Create a new aerodynamics calculator
    pub fn new(wing: WingGeometry) -> Self {
        Self {
            wing,
            air_density: 1.225, // Sea level
            air_viscosity: 1.81e-5, // Sea level
            speed_of_sound: 343.0, // Sea level
        }
    }

    /// Calculate lift force (N)
    pub fn lift_force(&self, dynamic_pressure: f64, cl: f64) -> f64 {
        dynamic_pressure * self.wing.area * cl
    }

    /// Calculate drag force (N)
    pub fn drag_force(&self, dynamic_pressure: f64, cd: f64) -> f64 {
        dynamic_pressure * self.wing.area * cd
    }

    /// Calculate pitching moment (N·m)
    pub fn pitching_moment(&self, dynamic_pressure: f64, cm: f64) -> f64 {
        dynamic_pressure * self.wing.area * self.wing.mac * cm
    }

    /// Calculate side force (N)
    pub fn side_force(&self, dynamic_pressure: f64, cy: f64) -> f64 {
        dynamic_pressure * self.wing.area * cy
    }

    /// Calculate rolling moment (N·m)
    pub fn rolling_moment(&self, dynamic_pressure: f64, cl_roll: f64) -> f64 {
        dynamic_pressure * self.wing.area * self.wing.span * cl_roll
    }

    /// Calculate yawing moment (N·m)
    pub fn yawing_moment(&self, dynamic_pressure: f64, cn: f64) -> f64 {
        dynamic_pressure * self.wing.area * self.wing.span * cn
    }

    /// Calculate aerodynamic forces and moments
    pub fn calculate_forces_and_moments(&self, state: &AircraftState, coeffs: &AeroCoefficients) -> AeroForces {
        let dynamic_pressure = state.dynamic_pressure(self.air_density);

        let lift = self.lift_force(dynamic_pressure, coeffs.cl);
        let drag = self.drag_force(dynamic_pressure, coeffs.cd);
        let side_force = self.side_force(dynamic_pressure, coeffs.cy);

        let pitching_moment = self.pitching_moment(dynamic_pressure, coeffs.cm);
        let rolling_moment = self.rolling_moment(dynamic_pressure, coeffs.cl_roll);
        let yawing_moment = self.yawing_moment(dynamic_pressure, coeffs.cn);

        // Rotate forces from body frame to inertial frame
        let cos_pitch = state.pitch_angle.cos();
        let sin_pitch = state.pitch_angle.sin();
        let cos_yaw = state.yaw_angle.cos();
        let sin_yaw = state.yaw_angle.sin();

        // Simplified 2D rotation (pitch and yaw)
        let fx = -drag * cos_pitch * cos_yaw + lift * sin_pitch;
        let fy = -drag * cos_pitch * sin_yaw - lift * cos_pitch * sin_yaw + side_force;

        AeroForces {
            force: Vec2::new(fx, fy),
            pitching_moment,
            rolling_moment,
            yawing_moment,
        }
    }
}

/// Aerodynamic forces and moments
#[derive(Debug, Clone)]
pub struct AeroForces {
    /// Total aerodynamic force (N)
    pub force: Vec2,
    /// Pitching moment (N·m)
    pub pitching_moment: f64,
    /// Rolling moment (N·m)
    pub rolling_moment: f64,
    /// Yawing moment (N·m)
    pub yawing_moment: f64,
}

/// Propulsion system types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropulsionType {
    /// Rocket engine
    Rocket,
    /// Turbojet engine
    Turbojet,
    /// Turbofan engine
    Turbofan,
    /// Turboprop engine
    Turboprop,
    /// Ramjet engine
    Ramjet,
    /// Scramjet engine
    Scramjet,
    /// Electric propulsion
    Electric,
}

/// Propulsion system
#[derive(Debug, Clone)]
pub struct PropulsionSystem {
    /// Propulsion type
    pub propulsion_type: PropulsionType,
    /// Maximum thrust (N)
    pub max_thrust: f64,
    /// Current thrust (N)
    pub current_thrust: f64,
    /// Specific impulse (s)
    pub specific_impulse: f64,
    /// Fuel mass (kg)
    pub fuel_mass: f64,
    /// Fuel consumption rate (kg/s)
    pub fuel_consumption_rate: f64,
    /// Exhaust velocity (m/s)
    pub exhaust_velocity: f64,
}

impl PropulsionSystem {
    /// Create a new propulsion system
    pub fn new(propulsion_type: PropulsionType, max_thrust: f64, specific_impulse: f64) -> Self {
        let exhaust_velocity = specific_impulse * 9.81; // Convert Isp to exhaust velocity

        Self {
            propulsion_type,
            max_thrust,
            current_thrust: 0.0,
            specific_impulse,
            fuel_mass: 0.0,
            fuel_consumption_rate: 0.0,
            exhaust_velocity,
        }
    }

    /// Set thrust level (0.0 to 1.0)
    pub fn set_thrust_level(&mut self, thrust_level: f64) {
        self.current_thrust = self.max_thrust * thrust_level.clamp(0.0, 1.0);
        self.fuel_consumption_rate = self.current_thrust / self.exhaust_velocity;
    }

    /// Calculate thrust vector
    pub fn thrust_vector(&self, aircraft_heading: f64) -> Vec2 {
        let thrust_x = self.current_thrust * aircraft_heading.cos();
        let thrust_y = self.current_thrust * aircraft_heading.sin();
        Vec2::new(thrust_x, thrust_y)
    }

    /// Update fuel mass
    pub fn update_fuel(&mut self, dt: f64) {
        self.fuel_mass -= self.fuel_consumption_rate * dt;
        self.fuel_mass = self.fuel_mass.max(0.0);
    }

    /// Calculate rocket thrust with altitude effects
    pub fn rocket_thrust(&self, altitude: f64, air_density: f64) -> f64 {
        match self.propulsion_type {
            PropulsionType::Rocket => {
                // Rockets maintain thrust in vacuum
                self.current_thrust
            }
            PropulsionType::Ramjet | PropulsionType::Scramjet => {
                // Air-breathing engines lose thrust at high altitude
                let pressure_ratio = (-altitude / 8400.0).exp(); // Scale height ~8.4km
                self.current_thrust * pressure_ratio
            }
            _ => self.current_thrust
        }
    }
}

/// Atmospheric model
#[derive(Debug, Clone)]
pub struct AtmosphericModel {
    /// Reference altitude (m)
    pub altitude: f64,
    /// Temperature (K)
    pub temperature: f64,
    /// Pressure (Pa)
    pub pressure: f64,
    /// Density (kg/m³)
    pub density: f64,
    /// Speed of sound (m/s)
    pub speed_of_sound: f64,
    /// Dynamic viscosity (Pa·s)
    pub viscosity: f64,
    /// Wind velocity (m/s)
    pub wind_velocity: Vec2,
}

impl AtmosphericModel {
    /// Create standard atmosphere at sea level
    pub fn standard_atmosphere() -> Self {
        Self {
            altitude: 0.0,
            temperature: 288.15, // 15°C
            pressure: 101325.0,  // 1 atm
            density: 1.225,      // kg/m³
            speed_of_sound: 343.0,
            viscosity: 1.81e-5,
            wind_velocity: Vec2::zeros(),
        }
    }

    /// Calculate atmospheric properties at given altitude (ISA model)
    pub fn at_altitude(altitude: f64) -> Self {
        let mut atm = Self::standard_atmosphere();
        atm.altitude = altitude;

        if altitude <= 11000.0 {
            // Troposphere
            let lapse_rate = -0.0065; // K/m
            atm.temperature = 288.15 + lapse_rate * altitude;
            let pressure_ratio = (atm.temperature / 288.15).powf(5.255);
            atm.pressure = 101325.0 * pressure_ratio;
        } else if altitude <= 25000.0 {
            // Stratosphere (simplified)
            atm.temperature = 216.65; // -56.5°C
            let pressure_ratio = (0.2234).exp(); // Simplified
            atm.pressure = 22632.0 * pressure_ratio;
        } else {
            // Upper atmosphere (simplified)
            atm.temperature = 216.65;
            atm.pressure = 2488.0 * (-(altitude - 25000.0) / 6300.0).exp();
        }

        // Density from ideal gas law
        atm.density = atm.pressure / (287.05 * atm.temperature); // R = 287.05 J/kg·K for air

        // Speed of sound
        atm.speed_of_sound = (1.4 * 287.05 * atm.temperature).sqrt();

        // Viscosity (Sutherland's formula)
        let t0 = 288.15;
        let mu0 = 1.716e-5;
        let s = 110.4;
        atm.viscosity = mu0 * (atm.temperature / t0).powf(1.5) * (t0 + s) / (atm.temperature + s);

        atm
    }

    /// Calculate wind velocity at altitude (simplified jet stream model)
    pub fn wind_at_altitude(&self, altitude: f64) -> Vec2 {
        if altitude > 8000.0 && altitude < 12000.0 {
            // Jet stream
            Vec2::new(50.0, 0.0) // 50 m/s eastward
        } else {
            Vec2::zeros()
        }
    }

    /// Calculate air density at altitude
    pub fn density_at_altitude(altitude: f64) -> f64 {
        Self::at_altitude(altitude).density
    }

    /// Calculate speed of sound at altitude
    pub fn speed_of_sound_at_altitude(altitude: f64) -> f64 {
        Self::at_altitude(altitude).speed_of_sound
    }
}

/// Trajectory optimization
pub struct TrajectoryOptimizer {
    /// Initial position
    pub initial_position: Vec2,
    /// Initial velocity
    pub initial_velocity: Vec2,
    /// Target position
    pub target_position: Vec2,
    /// Target velocity (optional)
    pub target_velocity: Option<Vec2>,
    /// Time of flight constraint
    pub time_of_flight: Option<f64>,
    /// Propulsion system
    pub propulsion: PropulsionSystem,
    /// Aerodynamics calculator
    pub aerodynamics: AerodynamicsCalculator,
}

impl TrajectoryOptimizer {
    /// Create a new trajectory optimizer
    pub fn new(initial_position: Vec2, initial_velocity: Vec2, target_position: Vec2) -> Self {
        let wing = WingGeometry::new(20.0, 10.0, 2.0);
        let propulsion = PropulsionSystem::new(PropulsionType::Turbojet, 50000.0, 2000.0);
        let aerodynamics = AerodynamicsCalculator::new(wing);

        Self {
            initial_position,
            initial_velocity,
            target_position,
            target_velocity: None,
            time_of_flight: None,
            propulsion,
            aerodynamics,
        }
    }

    /// Calculate optimal trajectory using simplified guidance
    pub fn calculate_optimal_trajectory(&self) -> TrajectorySolution {
        // Simplified proportional navigation guidance
        let relative_position = self.target_position - self.initial_position;
        let relative_velocity = self.target_velocity.unwrap_or(Vec2::zeros()) - self.initial_velocity;

        let time_to_go = relative_position.magnitude() / relative_velocity.magnitude();

        // Proportional navigation: a = N * V_closing * ω
        let closing_velocity = -relative_velocity.magnitude();
        let line_of_sight_rate = relative_velocity.x / relative_position.x; // Simplified

        let navigation_constant = 3.0; // Typical value
        let acceleration_command = navigation_constant * closing_velocity * line_of_sight_rate;

        TrajectorySolution {
            acceleration_command: Vec2::new(acceleration_command, 0.0),
            time_to_go,
            fuel_required: self.propulsion.fuel_consumption_rate * time_to_go,
        }
    }

    /// Calculate re-entry trajectory
    pub fn calculate_reentry_trajectory(&self, entry_velocity: f64, entry_angle: f64) -> ReentrySolution {
        // Simplified re-entry calculations
        let ballistic_coefficient = 500.0; // kg/m² (typical for spacecraft)
        let atmospheric_density = 1.225;

        // Deceleration due to drag
        let drag_acceleration = 0.5 * atmospheric_density * entry_velocity.powi(2) / ballistic_coefficient;

        // Heat flux (simplified)
        let heat_flux = 1.83e-4 * atmospheric_density.sqrt() * entry_velocity.powi(3) / ballistic_coefficient.sqrt();

        // Maximum deceleration (g's)
        let max_deceleration = drag_acceleration / 9.81;

        ReentrySolution {
            max_deceleration,
            heat_flux,
            total_heat_load: heat_flux * 300.0, // Approximate
            reentry_time: 300.0, // Approximate re-entry duration
        }
    }
}

/// Trajectory optimization solution
#[derive(Debug, Clone)]
pub struct TrajectorySolution {
    /// Required acceleration command (m/s²)
    pub acceleration_command: Vec2,
    /// Estimated time to go (s)
    pub time_to_go: f64,
    /// Fuel required (kg)
    pub fuel_required: f64,
}

/// Re-entry trajectory solution
#[derive(Debug, Clone)]
pub struct ReentrySolution {
    /// Maximum deceleration (g's)
    pub max_deceleration: f64,
    /// Peak heat flux (W/m²)
    pub heat_flux: f64,
    /// Total heat load (J/m²)
    pub total_heat_load: f64,
    /// Re-entry duration (s)
    pub reentry_time: f64,
}

/// Aircraft stability analysis
pub struct StabilityAnalysis {
    /// Static margin (% MAC)
    pub static_margin: f64,
    /// Neutral point position (% MAC)
    pub neutral_point: f64,
    /// Center of gravity position (% MAC)
    pub center_of_gravity: f64,
    /// Wing aerodynamic center (% MAC)
    pub aerodynamic_center: f64,
    /// Horizontal tail area (m²)
    pub tail_area: f64,
    /// Horizontal tail moment arm (m)
    pub tail_arm: f64,
}

impl StabilityAnalysis {
    /// Create a new stability analysis
    pub fn new() -> Self {
        Self {
            static_margin: 0.0,
            neutral_point: 0.0,
            center_of_gravity: 0.0,
            aerodynamic_center: 0.25, // Typical for subsonic aircraft
            tail_area: 5.0,
            tail_arm: 5.0,
        }
    }

    /// Calculate static margin
    pub fn calculate_static_margin(&mut self) {
        // Neutral point = AC + (V_h * l_h / (S * C_L_alpha_wing / C_L_alpha_tail))
        // Simplified calculation
        let cl_alpha_wing = 2.0 * PI; // per radian
        let cl_alpha_tail = 2.0 * PI; // per radian
        let volume_ratio = (self.tail_area * self.tail_arm) / (self.aerodynamics.wing.area * self.aerodynamics.wing.mac);

        self.neutral_point = self.aerodynamic_center + volume_ratio * (cl_alpha_wing / cl_alpha_tail);
        self.static_margin = self.neutral_point - self.center_of_gravity;
    }

    /// Check longitudinal stability
    pub fn is_longitudinally_stable(&self) -> bool {
        self.static_margin > 0.05 // At least 5% static margin
    }

    /// Calculate phugoid frequency
    pub fn phugoid_frequency(&self, velocity: f64, wing_area: f64, mass: f64) -> f64 {
        // Phugoid frequency ≈ (1/2π) * sqrt(g/V) for low speeds
        (9.81 / velocity).sqrt() / (2.0 * PI)
    }

    /// Calculate short period frequency
    pub fn short_period_frequency(&self, velocity: f64, cl_alpha: f64, mass: f64, inertia: f64) -> f64 {
        // Short period frequency ≈ (1/2π) * sqrt( (CL_alpha * rho * V * S * c) / (2 * I_yy) )
        let dynamic_pressure = 0.5 * 1.225 * velocity * velocity;
        let restoring_moment = cl_alpha * dynamic_pressure * self.aerodynamics.wing.area * self.aerodynamics.wing.mac;

        (restoring_moment / (2.0 * inertia)).sqrt() / (2.0 * PI)
    }
}

/// Flight dynamics simulation
pub struct FlightDynamics {
    /// Aircraft state
    pub state: AircraftState,
    /// Propulsion system
    pub propulsion: PropulsionSystem,
    /// Aerodynamics calculator
    pub aerodynamics: AerodynamicsCalculator,
    /// Atmospheric model
    pub atmosphere: AtmosphericModel,
    /// Stability analysis
    pub stability: StabilityAnalysis,
    /// Time step
    pub time_step: f64,
}

impl FlightDynamics {
    /// Create a new flight dynamics simulator
    pub fn new(state: AircraftState) -> Self {
        let wing = WingGeometry::new(20.0, 10.0, 2.0);
        let propulsion = PropulsionSystem::new(PropulsionType::Turbojet, 50000.0, 2000.0);
        let aerodynamics = AerodynamicsCalculator::new(wing);
        let atmosphere = AtmosphericModel::standard_atmosphere();
        let stability = StabilityAnalysis::new();

        Self {
            state,
            propulsion,
            aerodynamics,
            atmosphere,
            stability,
            time_step: 0.01,
        }
    }

    /// Update flight dynamics
    pub fn update(&mut self) {
        // Update atmospheric conditions
        self.atmosphere = AtmosphericModel::at_altitude(self.state.position.y);

        // Calculate aerodynamic coefficients (simplified)
        let coeffs = self.calculate_aero_coefficients();

        // Calculate aerodynamic forces
        let aero_forces = self.aerodynamics.calculate_forces_and_moments(&self.state, &coeffs);

        // Calculate propulsion forces
        let thrust = self.propulsion.thrust_vector(self.state.yaw_angle);

        // Calculate gravitational force
        let gravity = Vec2::new(0.0, -9.81 * self.state.mass);

        // Total force
        let total_force = aero_forces.force + thrust + gravity;

        // Update acceleration
        self.state.acceleration = total_force / self.state.mass;

        // Update velocity and position (simple Euler integration)
        self.state.velocity += self.state.acceleration * self.time_step;
        self.state.position += self.state.velocity * self.time_step;

        // Update propulsion
        self.propulsion.update_fuel(self.time_step);

        // Update angles (simplified)
        self.state.angle_of_attack = self.state.velocity.y.atan2(self.state.velocity.x);
    }

    /// Calculate aerodynamic coefficients (simplified model)
    fn calculate_aero_coefficients(&self) -> AeroCoefficients {
        let mut coeffs = AeroCoefficients::new();

        // Lift coefficient (simplified)
        coeffs.cl = AeroCoefficients::lift_coefficient_thin_airfoil(self.state.angle_of_attack);

        // Drag coefficient (simplified polar)
        coeffs.cd = AeroCoefficients::drag_coefficient_polar(coeffs.cl, 0.02, 0.05);

        // Moment coefficient (simplified)
        coeffs.cm = -0.1 * self.state.angle_of_attack;

        coeffs
    }

    /// Calculate flight envelope
    pub fn calculate_flight_envelope(&self) -> FlightEnvelope {
        let mut envelope = FlightEnvelope::new();

        // Calculate stall speed
        let cl_max = 1.5; // Maximum lift coefficient
        let rho = self.atmosphere.density;
        let wing_area = self.aerodynamics.wing.area;
        let mass = self.state.mass;
        let g = 9.81;

        envelope.stall_speed = ((2.0 * mass * g) / (rho * wing_area * cl_max)).sqrt();

        // Calculate maximum speed (simplified)
        envelope.max_speed = self.atmosphere.speed_of_sound * 0.8; // 80% of speed of sound

        // Calculate service ceiling (simplified)
        envelope.service_ceiling = 11000.0; // Tropopause

        envelope
    }
}

/// Flight envelope
#[derive(Debug, Clone)]
pub struct FlightEnvelope {
    /// Stall speed (m/s)
    pub stall_speed: f64,
    /// Maximum speed (m/s)
    pub max_speed: f64,
    /// Service ceiling (m)
    pub service_ceiling: f64,
    /// Maximum load factor
    pub max_load_factor: f64,
}

impl FlightEnvelope {
    /// Create a new flight envelope
    pub fn new() -> Self {
        Self {
            stall_speed: 0.0,
            max_speed: 0.0,
            service_ceiling: 0.0,
            max_load_factor: 9.0, // 9g typical
        }
    }
}
