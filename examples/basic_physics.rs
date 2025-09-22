//! Basic physics simulation example
//!
//! This example demonstrates:
//! - Creating rigid bodies
//! - Setting up physics systems
//! - Running a simple simulation
//! - Basic collision detection

use tpt_core::{World, TimeStep, Timer};
use physics_3d::{
    RigidBody, Transform, Collider, CollisionShape,
    RigidBodyIntegrator, TransformSyncSystem,
    BroadPhase, NarrowPhase, CollisionResolver,
    Gravity,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("TPT Physics Engine - Basic Example");
    println!("===================================");

    // Create the physics world
    let mut world = World::new();

    // Create a time step for 60 FPS
    let time_step = TimeStep::new(1.0 / 60.0);

    // Create physics systems
    let integrator = RigidBodyIntegrator::new();
    let transform_sync = TransformSyncSystem::new();
    let broad_phase = BroadPhase::new();
    let narrow_phase = NarrowPhase::new();
    let collision_resolver = CollisionResolver::new(10); // 10 iterations

    // Create a ground plane (static body)
    let ground_entity = world.create_entity();
    let ground_body = RigidBody::static_body();
    let ground_transform = Transform::new(
        tpt_core::Vec3::new(0.0, -5.0, 0.0), // Position
        tpt_core::Quat::identity(),          // Rotation
        tpt_core::Vec3::new(10.0, 1.0, 10.0) // Scale (represents ground size)
    );
    let ground_collider = Collider::box_shape(tpt_core::Vec3::new(10.0, 1.0, 10.0));

    world.add_component(ground_entity, ground_body);
    world.add_component(ground_entity, ground_transform);
    world.add_component(ground_entity, ground_collider);

    // Create a falling sphere
    let sphere_entity = world.create_entity();
    let mut sphere_body = RigidBody::new(1.0); // 1 kg mass
    sphere_body.position = tpt_core::Vec3::new(0.0, 5.0, 0.0); // Start 5 units above ground
    let sphere_transform = Transform::new(
        sphere_body.position,
        sphere_body.orientation,
        tpt_core::Vec3::new(1.0, 1.0, 1.0)
    );
    let sphere_collider = Collider::sphere(1.0); // 1 unit radius

    world.add_component(sphere_entity, sphere_body);
    world.add_component(sphere_entity, sphere_transform);
    world.add_component(sphere_entity, sphere_collider);

    // Create a bouncing ball
    let ball_entity = world.create_entity();
    let mut ball_body = RigidBody::new(0.5); // 0.5 kg mass
    ball_body.position = tpt_core::Vec3::new(2.0, 8.0, 0.0);
    ball_body.velocity = tpt_core::Vec3::new(1.0, 0.0, 0.0); // Initial horizontal velocity
    let ball_transform = Transform::new(
        ball_body.position,
        ball_body.orientation,
        tpt_core::Vec3::new(1.0, 1.0, 1.0)
    );
    let ball_collider = Collider::sphere(0.5).with_restitution(0.8); // Bouncy ball

    world.add_component(ball_entity, ball_body);
    world.add_component(ball_entity, ball_transform);
    world.add_component(ball_entity, ball_collider);

    // Simulation parameters
    let simulation_time = 10.0; // 10 seconds
    let mut current_time = 0.0;
    let mut step_count = 0;

    let mut timer = Timer::new();

    println!("Starting simulation...");
    println!("Time | Sphere Y | Ball X | Ball Y");
    println!("------|----------|--------|--------");

    // Main simulation loop
    while current_time < simulation_time {
        // Collect bodies for collision detection
        let mut bodies = Vec::new();
        {
            let rigid_body_query = world.query::<RigidBody>();
            let collider_query = world.query::<Collider>();

            for (entity, rigid_body) in rigid_body_query.iter() {
                if let Some(collider) = collider_query.get(entity) {
                    bodies.push((rigid_body, collider));
                }
            }
        }

        // Broad phase collision detection
        let potential_collisions = broad_phase.find_potential_collisions(&bodies);

        // Narrow phase and collision resolution
        let mut contacts = Vec::new();
        for (i, j) in potential_collisions {
            let (body_a, collider_a) = &bodies[i];
            let (body_b, collider_b) = &bodies[j];

            match narrow_phase.detect_collision(body_a, collider_a, body_b, collider_b) {
                physics_3d::CollisionResult::Collision(mut collision_contacts) => {
                    contacts.append(&mut collision_contacts);
                }
                physics_3d::CollisionResult::NoCollision => {}
            }
        }

        // Resolve collisions
        collision_resolver.resolve_contacts(&contacts, time_step.effective_dt());

        // Update physics systems
        integrator.update(&mut world, time_step.effective_dt())?;
        transform_sync.update(&mut world, time_step.effective_dt())?;

        // Update time
        current_time += time_step.effective_dt();
        step_count += 1;

        // Print status every 0.1 seconds
        if step_count % 6 == 0 { // 60 FPS / 10 = every 0.1 seconds
            let sphere_pos = world.get_component::<RigidBody>(sphere_entity)
                .map(|rb| rb.position.y)
                .unwrap_or(0.0);

            let ball_pos = world.get_component::<RigidBody>(ball_entity)
                .map(|rb| (rb.position.x, rb.position.y))
                .unwrap_or((0.0, 0.0));

            println!("{:.1}s | {:.2}m | {:.2}m | {:.2}m",
                    current_time, sphere_pos, ball_pos.0, ball_pos.1);
        }
    }

    let elapsed = timer.elapsed();
    println!("\nSimulation completed in {:.3}s", elapsed);
    println!("Average {:.1} FPS", step_count as f64 / elapsed);
    println!("Total physics steps: {}", step_count);

    // Final positions
    let sphere_final = world.get_component::<RigidBody>(sphere_entity)
        .map(|rb| rb.position)
        .unwrap_or(tpt_core::Vec3::zeros());

    let ball_final = world.get_component::<RigidBody>(ball_entity)
        .map(|rb| rb.position)
        .unwrap_or(tpt_core::Vec3::zeros());

    println!("\nFinal positions:");
    println!("Sphere: ({:.2}, {:.2}, {:.2})", sphere_final.x, sphere_final.y, sphere_final.z);
    println!("Ball: ({:.2}, {:.2}, {:.2})", ball_final.x, ball_final.y, ball_final.z);

    Ok(())
}
