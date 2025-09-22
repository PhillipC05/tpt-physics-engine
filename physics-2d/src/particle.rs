//! Particle system for 2D physics simulations

use tpt_core::{Vec2, AABB2D, SpatialObject2D};
use std::collections::HashSet;

/// Spatial object wrapper for particles
#[derive(Clone)]
pub struct ParticleSpatialObject {
    pub id: usize,
    pub bounds: AABB2D,
}

impl SpatialObject2D for ParticleSpatialObject {
    fn get_bounds(&self) -> AABB2D {
        self.bounds
    }

    fn get_id(&self) -> usize {
        self.id
    }
}

/// Individual particle component
#[derive(Debug, Clone)]
pub struct Particle {
    /// Current position
    pub position: Vec2,
    /// Current velocity
    pub velocity: Vec2,
    /// Current acceleration
    pub acceleration: Vec2,

    /// Mass of the particle
    pub mass: f64,
    /// Inverse mass (for efficiency)
    pub inv_mass: f64,

    /// Radius for collision detection
    pub radius: f64,

    /// Age of the particle in seconds
    pub age: f64,
    /// Total lifetime in seconds (f64::INFINITY for immortal particles)
    pub lifetime: f64,

    /// Whether this particle is active
    pub is_active: bool,

    /// Color for rendering (RGBA)
    pub color: [f32; 4],

    /// User data for custom behavior
    pub user_data: u64,
}

impl Particle {
    /// Create a new particle with default properties
    pub fn new(position: Vec2, velocity: Vec2, lifetime: f64) -> Self {
        Self {
            position,
            velocity,
            acceleration: Vec2::zeros(),
            mass: 1.0,
            inv_mass: 1.0,
            radius: 0.1,
            age: 0.0,
            lifetime,
            is_active: true,
            color: [1.0, 1.0, 1.0, 1.0],
            user_data: 0,
        }
    }

    /// Create a particle with custom mass and radius
    pub fn with_properties(position: Vec2, velocity: Vec2, mass: f64, radius: f64, lifetime: f64) -> Self {
        Self {
            mass,
            inv_mass: 1.0 / mass,
            radius,
            ..Self::new(position, velocity, lifetime)
        }
    }

    /// Update particle physics
    pub fn update(&mut self, dt: f64) {
        if !self.is_active {
            return;
        }

        // Integrate velocity
        self.velocity += self.acceleration * dt;

        // Integrate position
        self.position += self.velocity * dt;

        // Update age
        self.age += dt;

        // Check if particle should die
        if self.age >= self.lifetime {
            self.is_active = false;
        }

        // Reset acceleration for next frame
        self.acceleration = Vec2::zeros();
    }

    /// Apply force to the particle
    pub fn apply_force(&mut self, force: Vec2) {
        if self.is_active && self.inv_mass > 0.0 {
            self.acceleration += force * self.inv_mass;
        }
    }

    /// Check if particle is dead
    pub fn is_dead(&self) -> bool {
        !self.is_active || self.age >= self.lifetime
    }

    /// Get alpha value based on remaining lifetime
    pub fn get_alpha(&self) -> f32 {
        if self.lifetime == f64::INFINITY {
            1.0
        } else {
            let remaining = (self.lifetime - self.age) / self.lifetime;
            remaining.max(0.0).min(1.0) as f32
        }
    }
}

/// Particle emitter for creating particles
#[derive(Debug, Clone)]
pub struct ParticleEmitter {
    /// Position of the emitter
    pub position: Vec2,
    /// Direction of emission (normalized vector)
    pub direction: Vec2,
    /// Spread angle in radians
    pub spread_angle: f64,
    /// Initial speed of particles
    pub initial_speed: f64,
    /// Speed variation (±)
    pub speed_variation: f64,

    /// Particles per second
    pub emission_rate: f64,
    /// Time accumulator for emission timing
    pub emission_timer: f64,

    /// Particle lifetime
    pub lifetime: f64,
    /// Lifetime variation (±)
    pub lifetime_variation: f64,

    /// Particle mass
    pub mass: f64,
    /// Particle radius
    pub radius: f64,

    /// Whether the emitter is active
    pub is_active: bool,

    /// Maximum number of particles
    pub max_particles: usize,

    /// Color range for particles
    pub color_min: [f32; 4],
    pub color_max: [f32; 4],
}

impl ParticleEmitter {
    /// Create a new particle emitter
    pub fn new(position: Vec2, direction: Vec2) -> Self {
        Self {
            position,
            direction: direction.normalize(),
            spread_angle: 0.0,
            initial_speed: 1.0,
            speed_variation: 0.0,
            emission_rate: 10.0,
            emission_timer: 0.0,
            lifetime: 5.0,
            lifetime_variation: 0.0,
            mass: 1.0,
            radius: 0.1,
            is_active: true,
            max_particles: 1000,
            color_min: [1.0, 1.0, 1.0, 1.0],
            color_max: [1.0, 1.0, 1.0, 1.0],
        }
    }

    /// Update the emitter and emit particles
    pub fn update(&mut self, dt: f64, particles: &mut Vec<Particle>) -> usize {
        if !self.is_active {
            return 0;
        }

        self.emission_timer += dt;
        let emission_interval = 1.0 / self.emission_rate;
        let mut particles_emitted = 0;

        while self.emission_timer >= emission_interval {
            self.emission_timer -= emission_interval;

            // Check if we can emit more particles
            let active_count = particles.iter().filter(|p| p.is_active).count();
            if active_count >= self.max_particles {
                break;
            }

            // Emit a particle
            let particle = self.emit_particle();
            particles.push(particle);
            particles_emitted += 1;
        }

        particles_emitted
    }

    /// Emit a single particle
    fn emit_particle(&self) -> Particle {
        // Calculate emission direction with spread
        let angle_offset = if self.spread_angle > 0.0 {
            (rand::random::<f64>() - 0.5) * self.spread_angle
        } else {
            0.0
        };

        let cos_offset = angle_offset.cos();
        let sin_offset = angle_offset.sin();

        let emit_direction = Vec2::new(
            self.direction.x * cos_offset - self.direction.y * sin_offset,
            self.direction.x * sin_offset + self.direction.y * cos_offset,
        );

        // Calculate speed with variation
        let speed = self.initial_speed + (rand::random::<f64>() - 0.5) * self.speed_variation * 2.0;

        // Calculate velocity
        let velocity = emit_direction * speed;

        // Calculate lifetime with variation
        let lifetime = self.lifetime + (rand::random::<f64>() - 0.5) * self.lifetime_variation * 2.0;
        let lifetime = lifetime.max(0.1); // Minimum lifetime

        // Create particle
        let mut particle = Particle::with_properties(
            self.position,
            velocity,
            self.mass,
            self.radius,
            lifetime,
        );

        // Set random color within range
        particle.color = [
            self.color_min[0] + rand::random::<f32>() * (self.color_max[0] - self.color_min[0]),
            self.color_min[1] + rand::random::<f32>() * (self.color_max[1] - self.color_min[1]),
            self.color_min[2] + rand::random::<f32>() * (self.color_max[2] - self.color_min[2]),
            self.color_min[3] + rand::random::<f32>() * (self.color_max[3] - self.color_min[3]),
        ];

        particle
    }

    /// Set emission direction
    pub fn set_direction(&mut self, direction: Vec2) {
        self.direction = direction.normalize();
    }

    /// Set color range for particles
    pub fn set_color_range(&mut self, min: [f32; 4], max: [f32; 4]) {
        self.color_min = min;
        self.color_max = max;
    }
}

/// Particle collision information
#[derive(Debug, Clone)]
pub struct ParticleCollision {
    pub particle_a: usize,
    pub particle_b: usize,
    pub contact_point: Vec2,
    pub normal: Vec2,
    pub penetration: f64,
}

/// Particle-rigid body collision information
#[derive(Debug, Clone)]
pub struct ParticleRigidBodyCollision {
    pub particle_index: usize,
    pub rigid_body_index: usize,
    pub contact_point: Vec2,
    pub normal: Vec2,
    pub penetration: f64,
}

/// Particle system manager
pub struct ParticleSystem {
    particles: Vec<Particle>,
    emitters: Vec<ParticleEmitter>,
    gravity: Vec2,
    damping: f64,
    enable_particle_collisions: bool,
    enable_rigid_body_collisions: bool,
    restitution: f64,
    friction: f64,
    quadtree: Option<tpt_core::Quadtree<ParticleSpatialObject>>,
    world_bounds: AABB2D,
}

impl ParticleSystem {
    /// Create a new particle system
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            emitters: Vec::new(),
            gravity: Vec2::new(0.0, -9.81),
            damping: 0.99,
            enable_particle_collisions: false,
            enable_rigid_body_collisions: false,
            restitution: 0.8,
            friction: 0.3,
            quadtree: None,
            world_bounds: AABB2D::new(Vec2::new(-100.0, -100.0), Vec2::new(100.0, 100.0)),
        }
    }

    /// Enable or disable particle-particle collisions
    pub fn enable_particle_collisions(&mut self, enable: bool) {
        self.enable_particle_collisions = enable;
        if enable && self.quadtree.is_none() {
            self.quadtree = Some(tpt_core::Quadtree::new(self.world_bounds, 8, 6));
        }
    }

    /// Enable or disable particle-rigid body collisions
    pub fn enable_rigid_body_collisions(&mut self, enable: bool) {
        self.enable_rigid_body_collisions = enable;
    }

    /// Set collision restitution (bounciness)
    pub fn set_restitution(&mut self, restitution: f64) {
        self.restitution = restitution.clamp(0.0, 1.0);
    }

    /// Set collision friction
    pub fn set_friction(&mut self, friction: f64) {
        self.friction = friction.max(0.0);
    }

    /// Set world bounds for spatial partitioning
    pub fn set_world_bounds(&mut self, bounds: AABB2D) {
        self.world_bounds = bounds;
        if let Some(ref mut quadtree) = self.quadtree {
            *quadtree = tpt_core::Quadtree::new(bounds, 8, 6);
        }
    }

    /// Add a particle emitter
    pub fn add_emitter(&mut self, emitter: ParticleEmitter) {
        self.emitters.push(emitter);
    }

    /// Update all particles and emitters
    pub fn update(&mut self, dt: f64) {
        // Update emitters and emit new particles
        for emitter in &mut self.emitters {
            emitter.update(dt, &mut self.particles);
        }

        // Handle particle collisions if enabled
        if self.enable_particle_collisions {
            self.update_spatial_structure();
            self.resolve_particle_collisions(dt);
        }

        // Update all particles
        for particle in &mut self.particles {
            if particle.is_active {
                // Apply gravity
                particle.apply_force(self.gravity * particle.mass);

                // Apply damping
                particle.velocity *= self.damping;

                // Update particle
                particle.update(dt);
            }
        }

        // Remove dead particles
        self.particles.retain(|p| p.is_active);
    }

    /// Update the spatial partitioning structure
    fn update_spatial_structure(&mut self) {
        if let Some(ref mut quadtree) = self.quadtree {
            quadtree.clear();

            for (i, particle) in self.particles.iter().enumerate() {
                if particle.is_active {
                    let bounds = AABB2D::new(
                        particle.position - Vec2::new(particle.radius, particle.radius),
                        particle.position + Vec2::new(particle.radius, particle.radius),
                    );

                    let spatial_obj = ParticleSpatialObject {
                        id: i,
                        bounds,
                    };

                    quadtree.insert(spatial_obj);
                }
            }
        }
    }

    /// Resolve particle-particle collisions
    fn resolve_particle_collisions(&mut self, dt: f64) {
        if let Some(ref quadtree) = self.quadtree {
            let potential_pairs = quadtree.find_potential_collisions();
            let mut processed_pairs = HashSet::new();

            for (id_a, id_b) in potential_pairs {
                if id_a >= id_b || processed_pairs.contains(&(id_a, id_b)) {
                    continue;
                }

                processed_pairs.insert((id_a, id_b));

                if id_a >= self.particles.len() || id_b >= self.particles.len() {
                    continue;
                }

                let (particles_a, particles_b) = self.particles.split_at_mut(id_b);
                let particle_a = &mut particles_a[id_a];
                let particle_b = &mut particles_b[0];

                if !particle_a.is_active || !particle_b.is_active {
                    continue;
                }

                if let Some(collision) = self.detect_particle_collision(particle_a, particle_b) {
                    self.resolve_particle_collision(particle_a, particle_b, &collision, dt);
                }
            }
        }
    }

    /// Detect collision between two particles
    fn detect_particle_collision(&self, particle_a: &Particle, particle_b: &Particle) -> Option<ParticleCollision> {
        let ab = particle_b.position - particle_a.position;
        let distance_squared = ab.magnitude_squared();
        let radius_sum = particle_a.radius + particle_b.radius;

        if distance_squared > radius_sum * radius_sum || distance_squared <= 0.0 {
            return None;
        }

        let distance = distance_squared.sqrt();
        let normal = ab / distance;
        let penetration = radius_sum - distance;
        let contact_point = particle_a.position + normal * particle_a.radius;

        Some(ParticleCollision {
            particle_a: 0, // Will be set by caller
            particle_b: 1, // Will be set by caller
            contact_point,
            normal,
            penetration,
        })
    }

    /// Resolve collision between two particles
    fn resolve_particle_collision(&self, particle_a: &mut Particle, particle_b: &mut Particle, collision: &ParticleCollision, dt: f64) {
        // Calculate relative velocity
        let relative_velocity = particle_b.velocity - particle_a.velocity;

        // Calculate separating velocity
        let separating_velocity = relative_velocity.dot(&collision.normal);

        // Check if particles are separating
        if separating_velocity > 0.0 {
            return;
        }

        // Calculate total inverse mass
        let total_inv_mass = particle_a.inv_mass + particle_b.inv_mass;
        if total_inv_mass <= 0.0 {
            return;
        }

        // Calculate impulse
        let impulse_magnitude = -(1.0 + self.restitution) * separating_velocity / total_inv_mass;
        let impulse = collision.normal * impulse_magnitude;

        // Apply impulse
        if particle_a.inv_mass > 0.0 {
            particle_a.velocity -= impulse * particle_a.inv_mass;
        }
        if particle_b.inv_mass > 0.0 {
            particle_b.velocity += impulse * particle_b.inv_mass;
        }

        // Resolve interpenetration
        let move_per_inv_mass = collision.normal * (collision.penetration / total_inv_mass);
        if particle_a.inv_mass > 0.0 {
            particle_a.position -= move_per_inv_mass * particle_a.inv_mass;
        }
        if particle_b.inv_mass > 0.0 {
            particle_b.position += move_per_inv_mass * particle_b.inv_mass;
        }
    }

    /// Check particle collisions with rigid bodies
    pub fn check_rigid_body_collisions(&mut self, rigid_bodies: &[super::RigidBody], colliders: &[super::Collider], dt: f64) {
        if !self.enable_rigid_body_collisions {
            return;
        }

        for (particle_idx, particle) in self.particles.iter_mut().enumerate() {
            if !particle.is_active {
                continue;
            }

            for (rb_idx, (rigid_body, collider)) in rigid_bodies.iter().zip(colliders.iter()).enumerate() {
                if let Some(collision) = self.detect_particle_rigid_body_collision(particle, rigid_body, collider) {
                    self.resolve_particle_rigid_body_collision(particle, rigid_body, &collision, dt);
                }
            }
        }
    }

    /// Detect collision between particle and rigid body
    fn detect_particle_rigid_body_collision(&self, particle: &Particle, rigid_body: &super::RigidBody, collider: &super::Collider) -> Option<ParticleRigidBodyCollision> {
        match &collider.shape {
            super::CollisionShape::Circle { radius: rb_radius } => {
                // Circle-circle collision
                let ab = rigid_body.position - particle.position;
                let distance_squared = ab.magnitude_squared();
                let radius_sum = particle.radius + rb_radius;

                if distance_squared > radius_sum * radius_sum || distance_squared <= 0.0 {
                    return None;
                }

                let distance = distance_squared.sqrt();
                let normal = ab / distance;
                let penetration = radius_sum - distance;
                let contact_point = particle.position + normal * particle.radius;

                Some(ParticleRigidBodyCollision {
                    particle_index: 0, // Will be set by caller
                    rigid_body_index: 0, // Will be set by caller
                    contact_point,
                    normal,
                    penetration,
                })
            }
            super::CollisionShape::Polygon { vertices } => {
                // Circle-polygon collision (simplified)
                let local_particle_pos = particle.position - rigid_body.position;

                // Rotate particle position to polygon local space
                let cos = rigid_body.orientation.cos();
                let sin = rigid_body.orientation.sin();
                let rotated_pos = Vec2::new(
                    local_particle_pos.x * cos + local_particle_pos.y * sin,
                    -local_particle_pos.x * sin + local_particle_pos.y * cos,
                );

                // Find closest point on polygon
                let mut min_distance = f64::INFINITY;
                let mut closest_point = Vec2::zeros();
                let mut normal = Vec2::zeros();

                for i in 0..vertices.len() {
                    let j = (i + 1) % vertices.len();
                    let edge_start = vertices[i];
                    let edge_end = vertices[j];

                    let edge = edge_end - edge_start;
                    let to_particle = rotated_pos - edge_start;

                    let edge_length_squared = edge.magnitude_squared();
                    let t = if edge_length_squared > 0.0 {
                        (to_particle.dot(&edge) / edge_length_squared).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };

                    let closest = edge_start + edge * t;
                    let distance_vec = rotated_pos - closest;
                    let distance = distance_vec.magnitude();

                    if distance < min_distance {
                        min_distance = distance;
                        closest_point = closest;
                        normal = if distance > 0.0 { distance_vec / distance } else { Vec2::new(0.0, -1.0) };
                    }
                }

                if min_distance > particle.radius {
                    return None;
                }

                let penetration = particle.radius - min_distance;

                // Transform normal back to world space
                let world_normal = Vec2::new(
                    normal.x * cos - normal.y * sin,
                    normal.x * sin + normal.y * cos,
                );

                let world_contact_point = rigid_body.position + closest_point;

                Some(ParticleRigidBodyCollision {
                    particle_index: 0, // Will be set by caller
                    rigid_body_index: 0, // Will be set by caller
                    contact_point: world_contact_point,
                    normal: world_normal,
                    penetration,
                })
            }
            _ => None, // Other shapes not implemented yet
        }
    }

    /// Resolve collision between particle and rigid body
    fn resolve_particle_rigid_body_collision(&self, particle: &mut Particle, rigid_body: &super::RigidBody, collision: &ParticleRigidBodyCollision, dt: f64) {
        // Calculate relative velocity
        let relative_velocity = rigid_body.get_velocity_at_point(collision.contact_point) - particle.velocity;

        // Calculate separating velocity
        let separating_velocity = relative_velocity.dot(&collision.normal);

        // Check if separating
        if separating_velocity > 0.0 {
            return;
        }

        // Calculate total inverse mass
        let total_inv_mass = particle.inv_mass + rigid_body.inv_mass;
        if total_inv_mass <= 0.0 {
            return;
        }

        // Calculate impulse
        let impulse_magnitude = -(1.0 + self.restitution) * separating_velocity / total_inv_mass;
        let impulse = collision.normal * impulse_magnitude;

        // Apply impulse
        if particle.inv_mass > 0.0 {
            particle.velocity -= impulse * particle.inv_mass;
        }
        // Note: Rigid body impulse application would go here if needed

        // Resolve interpenetration
        let move_per_inv_mass = collision.normal * (collision.penetration / total_inv_mass);
        if particle.inv_mass > 0.0 {
            particle.position -= move_per_inv_mass * particle.inv_mass;
        }
        // Note: Rigid body position correction would go here if needed
    }

    /// Apply force to all particles in an area
    pub fn apply_force_in_area(&mut self, force: Vec2, center: Vec2, radius: f64) {
        for particle in &mut self.particles {
            if particle.is_active {
                let distance = (particle.position - center).magnitude();
                if distance <= radius {
                    particle.apply_force(force);
                }
            }
        }
    }

    /// Apply force to all particles
    pub fn apply_force_to_all(&mut self, force: Vec2) {
        for particle in &mut self.particles {
            if particle.is_active {
                particle.apply_force(force);
            }
        }
    }

    /// Get active particles
    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    /// Get active particle count
    pub fn particle_count(&self) -> usize {
        self.particles.iter().filter(|p| p.is_active).count()
    }

    /// Clear all particles
    pub fn clear(&mut self) {
        self.particles.clear();
    }

    /// Set gravity for the system
    pub fn set_gravity(&mut self, gravity: Vec2) {
        self.gravity = gravity;
    }

    /// Set damping for the system
    pub fn set_damping(&mut self, damping: f64) {
        self.damping = damping;
    }
}
