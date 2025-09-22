//! Soft Body and Cloth Demo
//!
//! This example demonstrates the 2D soft body and cloth simulation
//! with mass-spring systems and deformable objects.

use physics_2d::*;
use tpt_core::Vec2;
use std::time::{Duration, Instant};

struct SoftBodyDemo {
    soft_body_system: SoftBodySystem,
    last_time: Instant,
}

impl SoftBodyDemo {
    fn new() -> Self {
        let mut soft_body_system = SoftBodySystem::new();

        // Create a rectangular soft body
        let soft_body = SoftBody::create_rectangle(
            Vec2::new(0.0, 2.0),  // Center position
            4.0,                   // Width
            2.0,                   // Height
            0.5,                   // Mass per point
            100.0,                 // Spring stiffness
        );
        soft_body_system.add_soft_body(soft_body);

        // Create a cloth hanging from the top
        let cloth = Cloth::new(
            Vec2::new(-3.0, 4.0), // Top-left position
            6.0,                   // Width
            4.0,                   // Height
            8,                     // Points in X
            6,                     // Points in Y
            0.2,                   // Mass per point
            80.0,                  // Spring stiffness
        );
        soft_body_system.add_cloth(cloth);

        Self {
            soft_body_system,
            last_time: Instant::now(),
        }
    }

    fn update(&mut self) {
        let current_time = Instant::now();
        let dt = current_time.duration_since(self.last_time).as_secs_f64();
        self.last_time = current_time;

        // Limit dt to prevent large jumps
        let dt = dt.min(1.0 / 30.0);

        // Update soft body system
        self.soft_body_system.update(dt);

        // Apply some interactive forces occasionally
        if rand::random::<f32>() < 0.03 { // 3% chance per frame
            let force_center = Vec2::new(
                (rand::random::<f64>() - 0.5) * 8.0,
                (rand::random::<f64>() - 0.5) * 4.0,
            );
            let force = Vec2::new(
                (rand::random::<f64>() - 0.5) * 50.0,
                (rand::random::<f64>() - 0.5) * 50.0,
            );
            self.soft_body_system.apply_force_in_area(force, force_center, 1.5);
        }

        // Apply wind to cloth occasionally
        if rand::random::<f32>() < 0.02 { // 2% chance per frame
            let wind_force = Vec2::new(
                (rand::random::<f64>() - 0.3) * 10.0, // Mostly rightward wind
                rand::random::<f64>() * 5.0,
            );

            for cloth in self.soft_body_system.cloths_mut() {
                cloth.apply_wind(wind_force);
            }
        }
    }

    fn render(&self) {
        println!("=== Soft Body & Cloth Demo ===");

        // Show soft body information
        let soft_bodies = self.soft_body_system.soft_bodies();
        println!("Soft Bodies: {}", soft_bodies.len());

        for (i, soft_body) in soft_bodies.iter().enumerate() {
            let com = soft_body.center_of_mass();
            let kinetic = soft_body.kinetic_energy();
            let potential = soft_body.potential_energy();
            let total_energy = kinetic + potential;

            println!("  Soft Body {}: Points={}, Springs={}, COM=({:.1}, {:.1})",
                    i, soft_body.points.len(), soft_body.springs.len(), com.x, com.y);
            println!("    Energy: Kinetic={:.2}, Potential={:.2}, Total={:.2}",
                    kinetic, potential, total_energy);

            // Show some point positions
            let points = &soft_body.points;
            let display_count = points.len().min(5);
            println!("    Sample points:");
            for (j, point) in points.iter().take(display_count).enumerate() {
                let fixed_str = if point.is_fixed { " [FIXED]" } else { "" };
                println!("      P{}: ({:.2}, {:.2}){}", j, point.position.x, point.position.y, fixed_str);
            }
        }

        // Show cloth information
        let cloths = self.soft_body_system.cloths();
        println!("Cloths: {}", cloths.len());

        for (i, cloth) in cloths.iter().enumerate() {
            println!("  Cloth {}: {}x{} points, {} springs",
                    i, cloth.width_points, cloth.height_points, cloth.springs().len());

            // Show some cloth points
            let points = cloth.points();
            let display_count = points.len().min(8);
            println!("    Sample cloth points:");
            for (j, point) in points.iter().take(display_count).enumerate() {
                let fixed_str = if point.is_fixed { " [FIXED]" } else { "" };
                println!("      P{}: ({:.2}, {:.2}){}", j, point.position.x, point.position.y, fixed_str);
            }
        }

        println!("========================");
    }
}

fn main() {
    println!("2D Soft Body & Cloth Demo");
    println!("========================");
    println!("Watch deformable objects respond to gravity and forces!");
    println!("Random forces and wind applied for interactivity.\n");

    let mut demo = SoftBodyDemo::new();

    // Run simulation for 25 steps
    for step in 0..25 {
        println!("\nStep {}", step);
        demo.update();
        demo.render();

        // Small delay to simulate frame rate
        std::thread::sleep(Duration::from_millis(250));
    }

    println!("\nSoft body demo completed!");
    println!("Simulation showed deformable physics with mass-spring systems.");
}
