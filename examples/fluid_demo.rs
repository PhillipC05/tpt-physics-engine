//! Fluid Dynamics Demo
//!
//! This example demonstrates the 2D fluid simulation using
//! Smoothed Particle Hydrodynamics (SPH).

use physics_2d::*;
use tpt_core::Vec2;
use std::time::{Duration, Instant};

struct FluidDemo {
    simulation: FluidSimulation,
    last_time: Instant,
}

impl FluidDemo {
    fn new() -> Self {
        // Create a container
        let container = FluidContainer::new(
            Vec2::new(-5.0, -5.0),  // Min bounds
            Vec2::new(5.0, 5.0),    // Max bounds
            0.2,                    // Boundary spacing
        );

        let mut simulation = FluidSimulation::new(container);

        // Initialize fluid in a dam-break scenario
        let fluid_region = (
            Vec2::new(-2.0, -4.5),  // Min position
            Vec2::new(-0.5, -2.0),  // Max position
        );

        simulation.initialize_fluid(
            fluid_region,
            0.15,   // Particle spacing
            1.0,    // Particle mass
            0.3,    // Smoothing length
        );

        // Configure simulation parameters
        {
            let solver = simulation.solver_mut();
            solver.set_gravity(Vec2::new(0.0, -9.81));
            solver.set_time_step(1.0 / 60.0);
            solver.viscosity = 0.2;
            solver.gas_constant = 50.0;
        }

        Self {
            simulation,
            last_time: Instant::now(),
        }
    }

    fn update(&mut self) {
        let current_time = Instant::now();
        let dt = current_time.duration_since(self.last_time).as_secs_f64();
        self.last_time = current_time;

        // Limit dt to prevent large jumps
        let dt = dt.min(1.0 / 30.0);

        // Update simulation
        self.simulation.update();

        // Apply some interactive forces occasionally
        if rand::random::<f32>() < 0.01 { // 1% chance per frame
            let force_center = Vec2::new(
                (rand::random::<f64>() - 0.5) * 6.0,
                (rand::random::<f64>() - 0.5) * 6.0,
            );
            let force = Vec2::new(
                (rand::random::<f64>() - 0.5) * 100.0,
                (rand::random::<f64>() - 0.5) * 100.0,
            );
            self.simulation.apply_force_in_area(force, force_center, 1.0);
        }

        // Add particles occasionally to simulate pouring
        if rand::random::<f32>() < 0.005 { // 0.5% chance per frame
            let pour_position = Vec2::new(
                3.0 + (rand::random::<f64>() - 0.5) * 0.5,  // Around x=3
                4.0,  // From top
            );

            let particle = FluidParticle::new(
                pour_position,
                Vec2::new(0.0, -2.0),  // Slight downward velocity
                1.0,    // Mass
                0.3,    // Smoothing length
            );

            self.simulation.solver_mut().add_particle(particle);
        }
    }

    fn render(&self) {
        println!("=== Fluid Dynamics Demo ===");

        let fluid_particles = self.simulation.fluid_particles();
        let boundary_particles = self.simulation.boundary_particles();

        println!("Fluid particles: {}", fluid_particles.len());
        println!("Boundary particles: {}", boundary_particles.len());
        println!("Total particles: {}", fluid_particles.len() + boundary_particles.len());

        // Show some fluid particle properties
        let display_count = fluid_particles.len().min(5);
        println!("Sample fluid particles:");
        for (i, particle) in fluid_particles.iter().take(display_count).enumerate() {
            println!(
                "  P{}: Pos({:.2}, {:.2}) Vel({:.2}, {:.2}) Density: {:.1} Pressure: {:.1}",
                i,
                particle.position.x,
                particle.position.y,
                particle.velocity.x,
                particle.velocity.y,
                particle.density,
                particle.pressure
            );
        }

        // Calculate some statistics
        if !fluid_particles.is_empty() {
            let mut total_density = 0.0;
            let mut total_pressure = 0.0;
            let mut total_kinetic_energy = 0.0;

            for particle in &fluid_particles {
                total_density += particle.density;
                total_pressure += particle.pressure;
                let speed_squared = particle.velocity.magnitude_squared();
                total_kinetic_energy += 0.5 * particle.mass * speed_squared;
            }

            let avg_density = total_density / fluid_particles.len() as f64;
            let avg_pressure = total_pressure / fluid_particles.len() as f64;

            println!("Statistics:");
            println!("  Average density: {:.1}", avg_density);
            println!("  Average pressure: {:.1}", avg_pressure);
            println!("  Total kinetic energy: {:.2}", total_kinetic_energy);
        }

        println!("========================");
    }
}

fn main() {
    println!("2D Fluid Dynamics Demo");
    println!("=======================");
    println!("Watch SPH fluid simulation with dam-break scenario!");
    println!("Random forces and particle pouring for interactivity.\n");

    let mut demo = FluidDemo::new();

    // Run simulation for 30 steps
    for step in 0..30 {
        println!("\nStep {}", step);
        demo.update();
        demo.render();

        // Small delay to simulate frame rate
        std::thread::sleep(Duration::from_millis(300));
    }

    println!("\nFluid demo completed!");
    println!("Simulation showed SPH fluid dynamics with pressure and viscosity forces.");
}
