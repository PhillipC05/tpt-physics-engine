//! Python Bindings for TPT Physics Engine
//!
//! This module provides Python bindings for the TPT physics engine using PyO3,
//! enabling seamless integration with Python scientific computing ecosystem.

use pyo3::prelude::*;
use pyo3::types::PyList;
use numpy::{PyArray1, PyArray2, PyArrayMethods};
use tpt_core::Vec2;
use physics_2d::*;

/// Python wrapper for 2D physics world
#[pyclass]
pub struct PhysicsWorld {
    world: physics_2d::World,
}

#[pymethods]
impl PhysicsWorld {
    #[new]
    fn new() -> Self {
        Self {
            world: physics_2d::World::new(),
        }
    }

    /// Step the physics simulation
    fn step(&mut self, dt: f64) {
        self.world.step(dt);
    }

    /// Add a rigid body
    fn add_rigid_body(&mut self, position: (f64, f64), velocity: (f64, f64), mass: f64, radius: f64) -> PyResult<usize> {
        let body = RigidBody::new(
            Vec2::new(position.0, position.1),
            Vec2::new(velocity.0, velocity.1),
            mass,
            radius,
        );
        Ok(self.world.add_rigid_body(body))
    }

    /// Get rigid body position
    fn get_rigid_body_position(&self, id: usize) -> PyResult<(f64, f64)> {
        if let Some(body) = self.world.get_rigid_body(id) {
            Ok((body.position.x, body.position.y))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Rigid body not found"))
        }
    }

    /// Get rigid body velocity
    fn get_rigid_body_velocity(&self, id: usize) -> PyResult<(f64, f64)> {
        if let Some(body) = self.world.get_rigid_body(id) {
            Ok((body.velocity.x, body.velocity.y))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Rigid body not found"))
        }
    }

    /// Apply force to rigid body
    fn apply_force_to_rigid_body(&mut self, id: usize, force: (f64, f64)) -> PyResult<()> {
        self.world.apply_force_to_rigid_body(id, Vec2::new(force.0, force.1));
        Ok(())
    }

    /// Add particle system
    fn add_particle_system(&mut self, position: (f64, f64), num_particles: usize, particle_mass: f64) -> PyResult<usize> {
        let mut particle_system = ParticleSystem::new();
        particle_system.initialize_particles(
            Vec2::new(position.0, position.1),
            num_particles,
            particle_mass,
        );
        Ok(self.world.add_particle_system(particle_system))
    }

    /// Get particle positions as numpy array
    fn get_particle_positions(&self, system_id: usize, py: Python) -> PyResult<PyObject> {
        if let Some(particle_system) = self.world.get_particle_system(system_id) {
            let positions: Vec<(f64, f64)> = particle_system.particles.iter()
                .map(|p| (p.position.x, p.position.y))
                .collect();

            let array = numpy::PyArray2::from_vec2(py, &positions)?;
            Ok(array.to_object(py))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Particle system not found"))
        }
    }

    /// Add fluid simulation
    fn add_fluid_simulation(&mut self, width: usize, height: usize, cell_size: f64) -> PyResult<usize> {
        let fluid_sim = FluidSimulation::new(width, height, cell_size);
        Ok(self.world.add_fluid_simulation(fluid_sim))
    }

    /// Set fluid velocity field
    fn set_fluid_velocity(&mut self, fluid_id: usize, velocities: Vec<Vec<(f64, f64)>>) -> PyResult<()> {
        if let Some(fluid_sim) = self.world.get_fluid_simulation_mut(fluid_id) {
            for i in 0..velocities.len() {
                for j in 0..velocities[i].len() {
                    if i < fluid_sim.velocity_x.len() && j < fluid_sim.velocity_x[i].len() {
                        fluid_sim.velocity_x[i][j] = velocities[i][j].0;
                        fluid_sim.velocity_y[i][j] = velocities[i][j].1;
                    }
                }
            }
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Fluid simulation not found"))
        }
    }

    /// Get fluid velocity field as numpy array
    fn get_fluid_velocity(&self, fluid_id: usize, py: Python) -> PyResult<PyObject> {
        if let Some(fluid_sim) = self.world.get_fluid_simulation(fluid_id) {
            let mut velocities = Vec::new();
            for i in 0..fluid_sim.velocity_x.len() {
                let mut row = Vec::new();
                for j in 0..fluid_sim.velocity_x[i].len() {
                    row.push((fluid_sim.velocity_x[i][j], fluid_sim.velocity_y[i][j]));
                }
                velocities.push(row);
            }

            let array = numpy::PyArray2::from_vec2(py, &velocities)?;
            Ok(array.to_object(py))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Fluid simulation not found"))
        }
    }

    /// Add electromagnetic field
    fn add_electromagnetic_field(&mut self) -> PyResult<usize> {
        let em_field = ElectromagneticField::new();
        Ok(self.world.add_electromagnetic_field(em_field))
    }

    /// Add charged particle
    fn add_charged_particle(&mut self, position: (f64, f64), velocity: (f64, f64), charge: f64, mass: f64) -> PyResult<usize> {
        let particle = ChargedParticle::new(
            Vec2::new(position.0, position.1),
            Vec2::new(velocity.0, velocity.1),
            charge,
            mass,
        );
        Ok(self.world.add_charged_particle(particle))
    }

    /// Get charged particle position
    fn get_charged_particle_position(&self, id: usize) -> PyResult<(f64, f64)> {
        if let Some(particle) = self.world.get_charged_particle(id) {
            Ok((particle.position.x, particle.position.y))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Charged particle not found"))
        }
    }

    /// Add plasma simulation
    fn add_plasma_simulation(&mut self, num_particles: usize, temperature: f64) -> PyResult<usize> {
        let plasma_sim = PlasmaSimulation::new(num_particles, temperature);
        Ok(self.world.add_plasma_simulation(plasma_sim))
    }

    /// Get plasma particle positions
    fn get_plasma_particle_positions(&self, plasma_id: usize, py: Python) -> PyResult<PyObject> {
        if let Some(plasma_sim) = self.world.get_plasma_simulation(plasma_id) {
            let positions: Vec<(f64, f64)> = plasma_sim.particles.iter()
                .map(|p| (p.position.x, p.position.y))
                .collect();

            let array = numpy::PyArray2::from_vec2(py, &positions)?;
            Ok(array.to_object(py))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Plasma simulation not found"))
        }
    }

    /// Add nuclear simulation
    fn add_nuclear_simulation(&mut self) -> PyResult<usize> {
        let nuclear_sim = MonteCarloNeutronTransport::new();
        Ok(self.world.add_nuclear_simulation(nuclear_sim))
    }

    /// Add neutron source
    fn add_neutron_source(&mut self, nuclear_id: usize, position: (f64, f64), energy: f64, strength: f64) -> PyResult<()> {
        if let Some(nuclear_sim) = self.world.get_nuclear_simulation_mut(nuclear_id) {
            nuclear_sim.add_neutron_source(Vec2::new(position.0, position.1), energy, strength);
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Nuclear simulation not found"))
        }
    }

    /// Run nuclear simulation
    fn run_nuclear_simulation(&mut self, nuclear_id: usize, num_histories: usize) -> PyResult<()> {
        if let Some(nuclear_sim) = self.world.get_nuclear_simulation_mut(nuclear_id) {
            nuclear_sim.run_simulation(num_histories);
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Nuclear simulation not found"))
        }
    }

    /// Get nuclear simulation results
    fn get_nuclear_results(&self, nuclear_id: usize) -> PyResult<(u64, u64, u64, u64, f64)> {
        if let Some(nuclear_sim) = self.world.get_nuclear_simulation(nuclear_id) {
            let results = nuclear_sim.get_results();
            Ok((
                results.escaped,
                results.absorptions,
                results.captures,
                results.fissions,
                results.k_effective(),
            ))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Nuclear simulation not found"))
        }
    }

    /// Add astrophysical simulation
    fn add_astrophysical_simulation(&mut self) -> PyResult<usize> {
        let astro_sim = NBodySimulation::new();
        Ok(self.world.add_astrophysical_simulation(astro_sim))
    }

    /// Add celestial body
    fn add_celestial_body(&mut self, astro_id: usize, position: (f64, f64), velocity: (f64, f64), mass: f64, radius: f64, body_type: &str) -> PyResult<()> {
        if let Some(astro_sim) = self.world.get_astrophysical_simulation_mut(astro_id) {
            let body_type_enum = match body_type {
                "star" => BodyType::Star,
                "planet" => BodyType::Planet,
                "moon" => BodyType::Moon,
                "asteroid" => BodyType::Asteroid,
                "comet" => BodyType::Comet,
                "black_hole" => BodyType::BlackHole,
                "dark_matter" => BodyType::DarkMatter,
                _ => BodyType::Planet,
            };

            let body = GravitationalBody::new(
                Vec2::new(position.0, position.1),
                Vec2::new(velocity.0, velocity.1),
                mass,
                radius,
                body_type_enum,
            );
            astro_sim.add_body(body);
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Astrophysical simulation not found"))
        }
    }

    /// Get celestial body positions
    fn get_celestial_body_positions(&self, astro_id: usize, py: Python) -> PyResult<PyObject> {
        if let Some(astro_sim) = self.world.get_astrophysical_simulation(astro_id) {
            let positions: Vec<(f64, f64)> = astro_sim.bodies.iter()
                .map(|b| (b.position.x, b.position.y))
                .collect();

            let array = numpy::PyArray2::from_vec2(py, &positions)?;
            Ok(array.to_object(py))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Astrophysical simulation not found"))
        }
    }

    /// Step astrophysical simulation
    fn step_astrophysical_simulation(&mut self, astro_id: usize) -> PyResult<()> {
        if let Some(astro_sim) = self.world.get_astrophysical_simulation_mut(astro_id) {
            astro_sim.update_verlet();
            astro_sim.handle_collisions();
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Astrophysical simulation not found"))
        }
    }

    /// Add aerospace simulation
    fn add_aerospace_simulation(&mut self) -> PyResult<usize> {
        let aero_sim = FlightDynamics::new(AircraftState::new(Vec2::zeros(), Vec2::zeros(), 1000.0));
        Ok(self.world.add_aerospace_simulation(aero_sim))
    }

    /// Set aircraft state
    fn set_aircraft_state(&mut self, aero_id: usize, position: (f64, f64), velocity: (f64, f64), angle_of_attack: f64) -> PyResult<()> {
        if let Some(aero_sim) = self.world.get_aerospace_simulation_mut(aero_id) {
            aero_sim.state.position = Vec2::new(position.0, position.1);
            aero_sim.state.velocity = Vec2::new(velocity.0, velocity.1);
            aero_sim.state.angle_of_attack = angle_of_attack;
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Aerospace simulation not found"))
        }
    }

    /// Get aircraft state
    fn get_aircraft_state(&self, aero_id: usize) -> PyResult<((f64, f64), (f64, f64), f64)> {
        if let Some(aero_sim) = self.world.get_aerospace_simulation(aero_id) {
            Ok((
                (aero_sim.state.position.x, aero_sim.state.position.y),
                (aero_sim.state.velocity.x, aero_sim.state.velocity.y),
                aero_sim.state.angle_of_attack,
            ))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Aerospace simulation not found"))
        }
    }

    /// Step aerospace simulation
    fn step_aerospace_simulation(&mut self, aero_id: usize) -> PyResult<()> {
        if let Some(aero_sim) = self.world.get_aerospace_simulation_mut(aero_id) {
            aero_sim.update();
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Aerospace simulation not found"))
        }
    }

    /// Add thermodynamic simulation
    fn add_thermodynamic_simulation(&mut self) -> PyResult<usize> {
        let thermo_sim = HeatTransferAnalysis::new();
        Ok(self.world.add_thermodynamic_simulation(thermo_sim))
    }

    /// Calculate heat transfer
    fn calculate_heat_transfer(&self, thermo_id: usize, t_surface: f64, t_fluid: f64, t_surroundings: f64) -> PyResult<f64> {
        if let Some(thermo_sim) = self.world.get_thermodynamic_simulation(thermo_id) {
            Ok(thermo_sim.total_heat_transfer(t_surface, t_fluid, t_surroundings))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Thermodynamic simulation not found"))
        }
    }

    /// Add acoustic simulation
    fn add_acoustic_simulation(&mut self, width: usize, height: usize, cell_size: f64, speed_of_sound: f64) -> PyResult<usize> {
        let acoustic_sim = WaveEquationSolver::new(width, height, cell_size, speed_of_sound);
        Ok(self.world.add_acoustic_simulation(acoustic_sim))
    }

    /// Add acoustic source
    fn add_acoustic_source(&mut self, acoustic_id: usize, i: usize, j: usize, amplitude: f64, frequency: f64, time: f64) -> PyResult<()> {
        if let Some(acoustic_sim) = self.world.get_acoustic_simulation_mut(acoustic_id) {
            acoustic_sim.add_source(i, j, amplitude, frequency, time);
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Acoustic simulation not found"))
        }
    }

    /// Step acoustic simulation
    fn step_acoustic_simulation(&mut self, acoustic_id: usize) -> PyResult<()> {
        if let Some(acoustic_sim) = self.world.get_acoustic_simulation_mut(acoustic_id) {
            acoustic_sim.update();
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Acoustic simulation not found"))
        }
    }

    /// Get acoustic pressure field
    fn get_acoustic_pressure_field(&self, acoustic_id: usize, py: Python) -> PyResult<PyObject> {
        if let Some(acoustic_sim) = self.world.get_acoustic_simulation(acoustic_id) {
            let array = numpy::PyArray2::from_vec2(py, &acoustic_sim.pressure)?;
            Ok(array.to_object(py))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Acoustic simulation not found"))
        }
    }

    /// Add optical simulation
    fn add_optical_simulation(&mut self) -> PyResult<usize> {
        let optical_sim = OpticalSystem::new();
        Ok(self.world.add_optical_simulation(optical_sim))
    }

    /// Add optical surface
    fn add_optical_surface(&mut self, optical_id: usize, center: (f64, f64), radius: f64, aperture: f64, n1: f64, n2: f64) -> PyResult<()> {
        if let Some(optical_sim) = self.world.get_optical_simulation_mut(optical_id) {
            let surface = OpticalSurface::spherical(
                Vec2::new(center.0, center.1),
                radius,
                aperture,
                n1,
                n2,
            );
            optical_sim.add_surface(surface);
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Optical simulation not found"))
        }
    }

    /// Trace ray through optical system
    fn trace_ray(&self, optical_id: usize, origin: (f64, f64), direction: (f64, f64), wavelength: f64, py: Python) -> PyResult<PyObject> {
        if let Some(optical_sim) = self.world.get_optical_simulation(optical_id) {
            let ray = LightRay::new(
                Vec2::new(origin.0, origin.1),
                Vec2::new(direction.0, direction.1),
                wavelength,
            );

            let ray_path = optical_sim.trace_ray(ray);
            let path_points: Vec<(f64, f64)> = ray_path.iter()
                .map(|r| (r.origin.x, r.origin.y))
                .collect();

            let array = numpy::PyArray2::from_vec2(py, &path_points)?;
            Ok(array.to_object(py))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Optical simulation not found"))
        }
    }

    /// Add quantum simulation
    fn add_quantum_simulation(&mut self, mass: f64, num_points: usize, x_min: f64, x_max: f64) -> PyResult<usize> {
        let quantum_state = QuantumState::new(mass, num_points, x_min, x_max);
        let quantum_sim = SchrodingerSolver::new(quantum_state);
        Ok(self.world.add_quantum_simulation(quantum_sim))
    }

    /// Set quantum potential
    fn set_quantum_potential(&mut self, quantum_id: usize, potential_function: PyObject) -> PyResult<()> {
        if let Some(quantum_sim) = self.world.get_quantum_simulation_mut(quantum_id) {
            // Note: In a real implementation, you'd need to handle Python callables
            // For now, we'll set a simple harmonic oscillator potential
            quantum_sim.set_potential(|x| 0.5 * 1.0 * x * x); // mω²/2 = 0.5, ω=1
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Quantum simulation not found"))
        }
    }

    /// Get quantum wave function
    fn get_quantum_wave_function(&self, quantum_id: usize, py: Python) -> PyResult<PyObject> {
        if let Some(quantum_sim) = self.world.get_quantum_simulation(quantum_id) {
            let array = numpy::PyArray1::from_vec(py, quantum_sim.state.wave_function.clone());
            Ok(array.to_object(py))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Quantum simulation not found"))
        }
    }

    /// Get quantum probability density
    fn get_quantum_probability_density(&self, quantum_id: usize, py: Python) -> PyResult<PyObject> {
        if let Some(quantum_sim) = self.world.get_quantum_simulation(quantum_id) {
            let array = numpy::PyArray1::from_vec(py, quantum_sim.state.probability_density.clone());
            Ok(array.to_object(py))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Quantum simulation not found"))
        }
    }

    /// Step quantum simulation
    fn step_quantum_simulation(&mut self, quantum_id: usize, time_steps: usize) -> PyResult<()> {
        if let Some(quantum_sim) = self.world.get_quantum_simulation_mut(quantum_id) {
            quantum_sim.evolve_time(time_steps);
            Ok(())
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Quantum simulation not found"))
        }
    }

    /// Calculate tunneling probability
    fn calculate_tunneling_probability(&self, quantum_id: usize, energy: f64) -> PyResult<f64> {
        if let Some(quantum_sim) = self.world.get_quantum_simulation(quantum_id) {
            Ok(quantum_sim.transmission_probability(energy))
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyValueError, _>("Quantum simulation not found"))
        }
    }

    /// Get simulation statistics
    fn get_statistics(&self) -> PyResult<(usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize)> {
        Ok((
            self.world.rigid_bodies.len(),
            self.world.particle_systems.len(),
            self.world.fluid_simulations.len(),
            self.world.electromagnetic_fields.len(),
            self.world.charged_particles.len(),
            self.world.plasma_simulations.len(),
            self.world.nuclear_simulations.len(),
            self.world.astrophysical_simulations.len(),
            self.world.aerospace_simulations.len(),
            self.world.thermodynamic_simulations.len(),
            self.world.acoustic_simulations.len(),
            self.world.optical_simulations.len(),
            self.world.quantum_simulations.len(),
        ))
    }
}

/// Python wrapper for vector operations
#[pyclass]
pub struct Vector2 {
    vec: Vec2,
}

#[pymethods]
impl Vector2 {
    #[new]
    fn new(x: f64, y: f64) -> Self {
        Self {
            vec: Vec2::new(x, y),
        }
    }

    #[getter]
    fn x(&self) -> f64 {
        self.vec.x
    }

    #[getter]
    fn y(&self) -> f64 {
        self.vec.y
    }

    fn magnitude(&self) -> f64 {
        self.vec.magnitude()
    }

    fn normalize(&mut self) {
        self.vec = self.vec.normalize();
    }

    fn dot(&self, other: &Vector2) -> f64 {
        self.vec.dot(&other.vec)
    }

    fn __add__(&self, other: &Vector2) -> Vector2 {
        Vector2 {
            vec: self.vec + other.vec,
        }
    }

    fn __sub__(&self, other: &Vector2) -> Vector2 {
        Vector2 {
            vec: self.vec - other.vec,
        }
    }

    fn __mul__(&self, scalar: f64) -> Vector2 {
        Vector2 {
            vec: self.vec * scalar,
        }
    }

    fn __repr__(&self) -> String {
        format!("Vector2({}, {})", self.vec.x, self.vec.y)
    }
}

/// Python module initialization
#[pymodule]
fn tpt_physics(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<PhysicsWorld>()?;
    m.add_class::<Vector2>()?;

    // Add version info
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;

    Ok(())
}
