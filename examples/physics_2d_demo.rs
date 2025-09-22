//! 2D Physics Demo
//!
//! This example demonstrates the 2D physics engine with falling circles
//! and collision detection.

use physics_2d::*;
use tpt_core::{Vec2, World, System};
use std::time::{Duration, Instant};

struct PhysicsDemo {
    world: World,
    integrator: RigidBodyIntegrator,
    broad_phase: BroadPhase,
    narrow_phase: NarrowPhase,
    collision_resolver: CollisionResolver,
    debugger: PhysicsDebugger,
    last_time: Instant,
    bodies: Vec<RigidBody>,
    colliders: Vec<Collider>,
    contacts: Vec<Contact>,
}

impl PhysicsDemo {
    fn new() -> Self {
        let mut world = World::new();

        // Create integrator
        let integrator = RigidBodyIntegrator::new();

        // Create collision detection systems
        let broad_phase = BroadPhase::new();
        let narrow_phase = NarrowPhase::new();
        let collision_resolver = CollisionResolver::new(10);

        // Create debugger
        let debugger = PhysicsDebugger::new();

        // Create ground (static body)
        let ground_body = RigidBody::static_body();
        let ground_collider = Collider::edge(
            Vec2::new(-10.0, -5.0),
            Vec2::new(10.0, -5.0),
        );

        // Create some falling circles
        for i in 0..5 {
            let mut body = RigidBody::new(1.0);
            body.position = Vec2::new(i as f64 * 2.0 - 4.0, 5.0 + i as f64);
            body.velocity = Vec2::new((i as f64 - 2.0) * 0.5, 0.0);

            let collider = Collider::circle(0.5);

            // Add to world (simplified - in real ECS we'd use entity IDs)
        }

        Self {
            world,
            integrator,
            broad_phase,
            narrow_phase,
            collision_resolver,
            debugger,
            last_time: Instant::now(),
            bodies: Vec::new(),
            colliders: Vec::new(),
            contacts: Vec::new(),
        }
    }

    fn update(&mut self) {
        let current_time = Instant::now();
        let dt = current_time.duration_since(self.last_time).as_secs_f64();
        self.last_time = current_time;

        // Limit dt to prevent large jumps
        let dt = dt.min(1.0 / 30.0);

        // Simulate physics
        self.simulate_physics(dt);

        // Update debug visualization
        self.update_debug_visualization();
    }

    fn simulate_physics(&mut self, dt: f64) {
        // For this demo, we'll simulate a few bodies manually
        // In a real implementation, this would be handled by ECS systems

        // Create some demo bodies
        let mut bodies = Vec::new();
        let mut colliders = Vec::new();

        // Ground
        let ground_body = RigidBody::static_body();
        let ground_collider = Collider::edge(
            Vec2::new(-10.0, -5.0),
            Vec2::new(10.0, -5.0),
        );
        bodies.push(ground_body);
        colliders.push(ground_collider);

        // Falling circles
        for i in 0..5 {
            let mut body = RigidBody::new(1.0);
            body.position = Vec2::new(i as f64 * 2.0 - 4.0, 5.0 + i as f64);
            body.velocity = Vec2::new((i as f64 - 2.0) * 0.5, 0.0);

            let collider = Collider::circle(0.5);

            bodies.push(body);
            colliders.push(collider);
        }

        // Integrate physics
        for body in &mut bodies {
            self.integrator.integrate_rigid_body(body, dt);
        }

        // Handle collisions
        let potential_pairs = self.broad_phase.find_potential_collisions(
            &bodies.iter().zip(&colliders).collect::<Vec<_>>()
        );

        let mut all_contacts = Vec::new();

        for (i, j) in potential_pairs {
            let body_a = &bodies[i];
            let collider_a = &colliders[i];
            let body_b = &bodies[j];
            let collider_b = &colliders[j];

            if let CollisionResult::Collision(contacts) = self.narrow_phase.detect_collision(
                i, body_a, collider_a, j, body_b, collider_b
            ) {
                all_contacts.extend(contacts);
            }
        }

        // Resolve collisions
        self.collision_resolver.resolve_contacts(&all_contacts, &mut bodies, dt);

        // Store updated bodies for debugging
        self.bodies = bodies;
        self.colliders = colliders;
        self.contacts = all_contacts;
    }

    fn update_debug_visualization(&mut self) {
        self.debugger.clear();

        // Debug all bodies and colliders
        for (body, collider) in self.bodies.iter().zip(&self.colliders) {
            self.debugger.debug_rigid_body(body);
            self.debugger.debug_collider(body, collider);
        }

        // Debug contacts
        for contact in &self.contacts {
            self.debugger.debug_contact(contact);
        }
    }

    fn render(&self) {
        println!("=== 2D Physics Demo ===");

        // Print body positions
        for (i, body) in self.bodies.iter().enumerate() {
            println!("Body {}: Position ({:.2}, {:.2}), Velocity ({:.2}, {:.2})",
                    i, body.position.x, body.position.y,
                    body.velocity.x, body.velocity.y);
        }

        // Print debug commands count
        println!("Debug commands: {}", self.debugger.renderer().commands().len());

        println!("====================");
    }
}

fn main() {
    println!("2D Physics Engine Demo");
    println!("======================");

    let mut demo = PhysicsDemo::new();

    // Run simulation for a few steps
    for step in 0..10 {
        println!("\nStep {}", step);
        demo.update();
        demo.render();

        // Small delay to simulate frame rate
        std::thread::sleep(Duration::from_millis(100));
    }

    println!("\nDemo completed!");
}
