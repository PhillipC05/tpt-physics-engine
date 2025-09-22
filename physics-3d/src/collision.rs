//! Collision detection for 3D physics

use tpt_core::{Component, Vec3, AABB, Sphere};
use serde::{Serialize, Deserialize};

/// Collision shape types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CollisionShape {
    Sphere { radius: f64 },
    Box { half_extents: Vec3 },
    Capsule { radius: f64, half_height: f64 },
    Mesh { vertices: Vec<Vec3>, indices: Vec<[usize; 3]> },
}

impl CollisionShape {
    /// Calculate bounding sphere for the shape
    pub fn bounding_sphere(&self, position: Vec3) -> Sphere {
        match self {
            CollisionShape::Sphere { radius } => Sphere::new(position, *radius),
            CollisionShape::Box { half_extents } => {
                let radius = half_extents.magnitude();
                Sphere::new(position, radius)
            }
            CollisionShape::Capsule { radius, half_height } => {
                Sphere::new(position, radius + half_height)
            }
            CollisionShape::Mesh { vertices, .. } => {
                // Calculate bounding sphere of mesh
                let mut min = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
                let mut max = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

                for vertex in vertices {
                    min = min.inf(vertex);
                    max = max.sup(vertex);
                }

                let center = (min + max) * 0.5;
                let radius = (max - min).magnitude() * 0.5;

                Sphere::new(position + center, radius)
            }
        }
    }

    /// Calculate AABB for the shape
    pub fn bounding_box(&self, position: Vec3, orientation: tpt_core::Quat) -> AABB {
        match self {
            CollisionShape::Sphere { radius } => {
                let r_vec = Vec3::new(*radius, *radius, *radius);
                AABB::new(position - r_vec, position + r_vec)
            }
            CollisionShape::Box { half_extents } => {
                // Rotate the box extents
                let rotation_matrix = orientation.to_rotation_matrix();
                let rotated_extents = (rotation_matrix * half_extents).abs();
                AABB::new(position - rotated_extents, position + rotated_extents)
            }
            CollisionShape::Capsule { radius, half_height } => {
                let height_vec = Vec3::new(0.0, *half_height, 0.0);
                let rotated_height = (orientation * height_vec).abs();
                let extents = rotated_height + Vec3::new(*radius, *radius, *radius);
                AABB::new(position - extents, position + extents)
            }
            CollisionShape::Mesh { vertices, .. } => {
                let mut min = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
                let mut max = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

                for vertex in vertices {
                    let world_vertex = position + orientation * vertex;
                    min = min.inf(&world_vertex);
                    max = max.sup(&world_vertex);
                }

                AABB::new(min, max)
            }
        }
    }
}

/// Collider component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collider {
    pub shape: CollisionShape,
    pub is_trigger: bool,
    pub friction: f64,
    pub restitution: f64,
    pub density: f64,
}

impl Collider {
    pub fn new(shape: CollisionShape) -> Self {
        Self {
            shape,
            is_trigger: false,
            friction: 0.4,
            restitution: 0.2,
            density: 1000.0, // kg/m³
        }
    }

    pub fn sphere(radius: f64) -> Self {
        Self::new(CollisionShape::Sphere { radius })
    }

    pub fn box_shape(half_extents: Vec3) -> Self {
        Self::new(CollisionShape::Box { half_extents })
    }

    pub fn capsule(radius: f64, half_height: f64) -> Self {
        Self::new(CollisionShape::Capsule { radius, half_height })
    }

    pub fn trigger(mut self) -> Self {
        self.is_trigger = true;
        self
    }

    pub fn with_friction(mut self, friction: f64) -> Self {
        self.friction = friction;
        self
    }

    pub fn with_restitution(mut self, restitution: f64) -> Self {
        self.restitution = restitution;
        self
    }
}



/// Contact information from collision detection
#[derive(Debug, Clone)]
pub struct Contact {
    pub point: Vec3,
    pub normal: Vec3,
    pub penetration: f64,
    pub body_a: super::RigidBody,
    pub body_b: super::RigidBody,
}

/// Collision detection result
#[derive(Debug)]
pub enum CollisionResult {
    NoCollision,
    Collision(Vec<Contact>),
}

/// Spatial object wrapper for collision detection
#[derive(Clone)]
pub struct CollisionObject {
    pub id: usize,
    pub bounds: tpt_core::AABB,
    pub body_index: usize,
}

impl tpt_core::SpatialObject for CollisionObject {
    fn get_bounds(&self) -> tpt_core::AABB {
        self.bounds
    }

    fn get_id(&self) -> usize {
        self.id
    }
}

/// Broad phase collision detection using spatial partitioning
pub struct BroadPhase {
    octree: Option<tpt_core::Octree<CollisionObject>>,
    world_bounds: tpt_core::AABB,
    max_objects_per_node: usize,
    max_depth: usize,
}

impl BroadPhase {
    pub fn new(world_bounds: tpt_core::AABB) -> Self {
        Self {
            octree: Some(tpt_core::Octree::new(world_bounds, 8, 6)),
            world_bounds,
            max_objects_per_node: 8,
            max_depth: 6,
        }
    }

    pub fn with_params(world_bounds: tpt_core::AABB, max_objects_per_node: usize, max_depth: usize) -> Self {
        Self {
            octree: Some(tpt_core::Octree::new(world_bounds, max_objects_per_node, max_depth)),
            world_bounds,
            max_objects_per_node,
            max_depth,
        }
    }

    pub fn update_objects(&mut self, bodies: &[(&super::RigidBody, &Collider)]) {
        // Clear and rebuild the octree
        if let Some(ref mut octree) = self.octree {
            octree.clear();

            for (i, (body, collider)) in bodies.iter().enumerate() {
                // Skip static/kinematic objects for collision detection
                if body.is_static || body.is_kinematic {
                    continue;
                }

                let bounds = collider.shape.bounding_box(body.position, body.orientation);

                // Expand world bounds if necessary
                if !self.world_bounds.contains_bounds(&bounds) {
                    self.world_bounds = self.world_bounds.union(&bounds);
                    // Recreate octree with expanded bounds
                    *octree = tpt_core::Octree::new(self.world_bounds, self.max_objects_per_node, self.max_depth);
                }

                let collision_obj = CollisionObject {
                    id: i,
                    bounds,
                    body_index: i,
                };

                octree.insert(collision_obj);
            }
        }
    }

    pub fn find_potential_collisions(&self) -> Vec<(usize, usize)> {
        if let Some(ref octree) = self.octree {
            octree.find_potential_collisions()
        } else {
            Vec::new()
        }
    }

    /// Alternative method using BVH instead of octree
    pub fn find_potential_collisions_bvh(&self, bodies: &[(&super::RigidBody, &Collider)]) -> Vec<(usize, usize)> {
        let mut bvh = tpt_core::BVH::new(4); // Max 4 objects per leaf

        for (i, (body, collider)) in bodies.iter().enumerate() {
            // Skip static/kinematic objects
            if body.is_static || body.is_kinematic {
                continue;
            }

            let bounds = collider.shape.bounding_box(body.position, body.orientation);
            let collision_obj = CollisionObject {
                id: i,
                bounds,
                body_index: i,
            };

            bvh.insert(collision_obj);
        }

        bvh.find_potential_collisions()
    }
}

/// Narrow phase collision detection
pub struct NarrowPhase;

impl NarrowPhase {
    pub fn new() -> Self {
        Self
    }

    pub fn detect_collision(
        &self,
        body_a: &super::RigidBody,
        collider_a: &Collider,
        body_b: &super::RigidBody,
        collider_b: &Collider,
    ) -> CollisionResult {
        match (&collider_a.shape, &collider_b.shape) {
            (CollisionShape::Sphere { radius: r_a }, CollisionShape::Sphere { radius: r_b }) => {
                self.sphere_sphere_collision(body_a, *r_a, body_b, *r_b)
            }
            (CollisionShape::Box { half_extents: he_a }, CollisionShape::Box { half_extents: he_b }) => {
                self.box_box_collision(body_a, he_a, body_b, he_b)
            }
            (CollisionShape::Sphere { radius }, CollisionShape::Box { half_extents }) => {
                self.sphere_box_collision(body_a, *radius, body_b, half_extents)
            }
            (CollisionShape::Box { half_extents }, CollisionShape::Sphere { radius }) => {
                // Swap and negate result
                match self.sphere_box_collision(body_b, *radius, body_a, half_extents) {
                    CollisionResult::Collision(mut contacts) => {
                        for contact in &mut contacts {
                            contact.normal = -contact.normal;
                            std::mem::swap(&mut contact.body_a, &mut contact.body_b);
                        }
                        CollisionResult::Collision(contacts)
                    }
                    CollisionResult::NoCollision => CollisionResult::NoCollision,
                }
            }
            _ => CollisionResult::NoCollision, // Other combinations not implemented yet
        }
    }

    fn sphere_sphere_collision(
        &self,
        body_a: &super::RigidBody,
        radius_a: f64,
        body_b: &super::RigidBody,
        radius_b: f64,
    ) -> CollisionResult {
        let ab = body_b.position - body_a.position;
        let distance_squared = ab.magnitude_squared();
        let radius_sum = radius_a + radius_b;

        if distance_squared > radius_sum * radius_sum {
            return CollisionResult::NoCollision;
        }

        let distance = distance_squared.sqrt();
        let normal = if distance > 0.0 { ab / distance } else { Vec3::new(1.0, 0.0, 0.0) };
        let penetration = radius_sum - distance;
        let contact_point = body_a.position + normal * radius_a;

        let contact = Contact {
            point: contact_point,
            normal,
            penetration,
            body_a: body_a.clone(),
            body_b: body_b.clone(),
        };

        CollisionResult::Collision(vec![contact])
    }

    fn box_box_collision(
        &self,
        _body_a: &super::RigidBody,
        _half_extents_a: &Vec3,
        _body_b: &super::RigidBody,
        _half_extents_b: &Vec3,
    ) -> CollisionResult {
        // SAT (Separating Axis Theorem) implementation would go here
        // For now, return no collision
        CollisionResult::NoCollision
    }

    fn sphere_box_collision(
        &self,
        _sphere_body: &super::RigidBody,
        _sphere_radius: f64,
        _box_body: &super::RigidBody,
        _box_half_extents: &Vec3,
    ) -> CollisionResult {
        // Sphere-box collision detection would go here
        // For now, return no collision
        CollisionResult::NoCollision
    }
}

/// Collision resolver for handling contact constraints
pub struct CollisionResolver {
    iterations: usize,
    event_dispatcher: Option<tpt_core::ThreadSafeEventDispatcher>,
}

impl CollisionResolver {
    pub fn new(iterations: usize) -> Self {
        Self {
            iterations,
            event_dispatcher: None,
        }
    }

    pub fn with_event_dispatcher(mut self, dispatcher: tpt_core::ThreadSafeEventDispatcher) -> Self {
        self.event_dispatcher = Some(dispatcher);
        self
    }

    pub fn resolve_contacts(&self, contacts: &[Contact], dt: f64) {
        for _ in 0..self.iterations {
            for contact in contacts {
                self.resolve_contact(contact, dt);
            }
        }
    }

    fn resolve_contact(&self, contact: &Contact, dt: f64) {
        let body_a = &contact.body_a;
        let body_b = &contact.body_b;

        // Skip if both bodies are static
        if body_a.is_static && body_b.is_static {
            return;
        }

        // Calculate relative velocity
        let relative_velocity = body_b.get_velocity_at_point(contact.point) -
                               body_a.get_velocity_at_point(contact.point);

        // Calculate separating velocity
        let separating_velocity = relative_velocity.dot(&contact.normal);

        // Check if bodies are separating
        if separating_velocity > 0.0 {
            return;
        }

        // Calculate restitution
        let restitution = body_a.force_accumulator.magnitude().min(body_b.force_accumulator.magnitude()) * 0.01; // Simplified

        // Calculate impulse
        let total_inv_mass = body_a.inv_mass + body_b.inv_mass;
        if total_inv_mass <= 0.0 {
            return;
        }

        let impulse_magnitude = -(1.0 + restitution) * separating_velocity / total_inv_mass;
        let impulse = contact.normal * impulse_magnitude;

        // Dispatch collision event
        if let Some(ref dispatcher) = self.event_dispatcher {
            let collision_event = tpt_core::CollisionEvent {
                entity_a: 0, // Would need to be passed in from higher level
                entity_b: 1, // Would need to be passed in from higher level
                contact_points: vec![tpt_core::ContactPoint {
                    point: contact.point,
                    normal: contact.normal,
                    penetration: contact.penetration,
                    friction: 0.4, // Default friction
                    restitution,
                }],
                relative_velocity: relative_velocity.magnitude(),
                impulse: impulse_magnitude,
            };
            dispatcher.queue_event(collision_event);
        }

        // Apply impulse
        if !body_a.is_static {
            body_a.apply_impulse_at_point(-impulse, contact.point);
        }
        if !body_b.is_static {
            body_b.apply_impulse_at_point(impulse, contact.point);
        }

        // Resolve interpenetration
        self.resolve_interpenetration(contact);
    }

    fn resolve_interpenetration(&self, contact: &Contact) {
        let body_a = &contact.body_a;
        let body_b = &contact.body_b;

        if body_a.is_static && body_b.is_static {
            return;
        }

        let total_inv_mass = body_a.inv_mass + body_b.inv_mass;
        if total_inv_mass <= 0.0 {
            return;
        }

        let move_per_inv_mass = contact.normal * (contact.penetration / total_inv_mass);

        if !body_a.is_static {
            body_a.position -= move_per_inv_mass * body_a.inv_mass;
        }
        if !body_b.is_static {
            body_b.position += move_per_inv_mass * body_b.inv_mass;
        }
    }
}
