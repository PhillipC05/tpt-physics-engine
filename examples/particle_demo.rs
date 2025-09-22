//! Particle System Demo
//!
//! This example demonstrates the 2D particle system with emitters,
//! forces, and lifetime management.

use physics_2d::*;
use tpt_core::Vec2;
use std::time::{Duration, Instant};

struct ParticleDemo {
    particle_system: ParticleSystem,
    last_time: Instant,
}

impl ParticleDemo {
    fn new() -> Self {
        let mut particle_system = ParticleSystem::new();

        // Create a fountain emitter
        let mut fountain_emitter = ParticleEmitter::new(
            Vec2::new(0.0, -2.0),  // Position at bottom
            Vec2::new(0.0, 1.0),   // Emit upwards
        );
        fountain_emitter.spread_angle = std::f64::consts::PI / 6.0; // 30 degree spread
        fountain_emitter.initial_speed = 8.0;
        fountain_emitter.speed_variation = 2.0;
        fountain_emitter.emission_rate = 50.0;
        fountain_emitter.lifetime = 3.0;
        fountain_emitter.lifetime_variation = 1.0;
        fountain_emitter.set_color_range(
            [0.0, 0.5, 1.0, 1.0],  // Blue
            [0.0, 1.0, 1.0, 1.0],  // Cyan
        );

        // Create a side spray emitter
        let mut spray_emitter = ParticleEmitter::new(
            Vec2::new(-3.0, 0.0),  // Position on left side
            Vec2::new(1.0, 0.2),   // Emit right and slightly up
        );
        spray_emitter.spread_angle = std::f64::consts::PI / 8.0; // 22.5 degree spread
        spray_emitter.initial_speed = 6.0;
        spray_emitter.speed_variation = 1.0;
        spray_emitter.emission_rate = 30.0;
        spray_emitter.lifetime = 4.0;
        spray_emitter.set_color_range(
            [1.0, 0.5, 0.0, 1.0],  // Orange
            [1.0, 1.0, 0.0, 1.0],  // Yellow
        );

        // Create a burst emitter (high rate, short lifetime)
        let mut burst_emitter = ParticleEmitter::new(
            Vec2::new(3.0, 1.0),   // Position on right side
            Vec2::new(-0.5, 0.8),  // Emit left and up
        );
        burst_emitter.spread_angle = std::f64::consts::PI / 4.0; // 45 degree spread
        burst_emitter.initial_speed = 10.0;
        burst_emitter.speed_variation = 3.0;
        burst_emitter.emission_rate = 100.0;
        burst_emitter.lifetime = 2.0;
        burst_emitter.lifetime_variation = 0.5;
        burst_emitter.set_color_range(
            [1.0, 0.0, 0.5, 1.0],  // Magenta
            [1.0, 0.5, 1.0, 1.0],  // Pink
        );

        particle_system.add_emitter(fountain_emitter);
        particle_system.add_emitter(spray_emitter);
        particle_system.add_emitter(burst_emitter);

        // Set custom gravity (weaker than Earth gravity for better visual effect)
        particle_system.set_gravity(Vec2::new(0.0, -4.81));
        particle_system.set_damping(0.995);

        Self {
            particle_system,
            last_time: Instant::now(),
        }
    }

    fn update(&mut self) {
        let current_time = Instant::now();
        let dt = current_time.duration_since(self.last_time).as_secs_f64();
        self.last_time = current_time;

        // Limit dt to prevent large jumps
        let dt = dt.min(1.0 / 30.0);

        // Update particle system
        self.particle_system.update(dt);

        // Apply some interactive forces occasionally
        if rand::random::<f32>() < 0.02 { // 2% chance per frame
            let force_center = Vec2::new(
                (rand::random::<f64>() - 0.5) * 10.0,
                (rand::random::<f64>() - 0.5) * 6.0,
            );
            let force = Vec2::new(
                (rand::random::<f64>() - 0.5) * 20.0,
                (rand::random::<f64>() - 0.5) * 20.0,
            );
            self.particle_system.apply_force_in_area(force, force_center, 2.0);
        }
    }

    fn render(&self) {
        println!("=== Particle System Demo ===");

        let particle_count = self.particle_system.particle_count();
        println!("Active particles: {}", particle_count);

        // Show some particle positions and properties
        let particles = self.particle_system.particles();
        let display_count = particles.len().min(10);

        println!("Sample particles:");
        for (i, particle) in particles.iter().take(display_count).enumerate() {
            println!(
                "  P{}: Pos({:.1}, {:.1}) Vel({:.1}, {:.1}) Age: {:.1}s Life: {:.1}s",
                i,
                particle.position.x,
                particle.position.y,
                particle.velocity.x,
                particle.velocity.y,
                particle.age,
                particle.lifetime
            );
        }

        if particles.len() > display_count {
            println!("  ... and {} more particles", particles.len() - display_count);
        }

        println!("========================");
    }
}

fn main() {
    println!("2D Particle System Demo");
    println!("=======================");
    println!("Watch particles fountain, spray, and burst!");
    println!("Random forces applied occasionally for interactivity.\n");

    let mut demo = ParticleDemo::new();

    // Run simulation for 20 steps
    for step in 0..20 {
        println!("\nStep {}", step);
        demo.update();
        demo.render();

        // Small delay to simulate frame rate
        std::thread::sleep(Duration::from_millis(200));
    }

    println!("\nParticle demo completed!");
    println!("Total particles created: {}", demo.particle_system.particles().len());
}
