//! Collision detection for 2D physics

use tpt_core::{Vec2, AABB2D, Circle};

/// Collision shape types for 2D
#[derive(Debug, Clone)]
pub enum CollisionShape {
    Circle { radius: f64 },
    Polygon { vertices: Vec<Vec2> },
    Edge { start: Vec2, end: Vec2 },
}

impl CollisionShape {
    /// Calculate bounding circle for the shape
    pub fn bounding_circle(&self, position: Vec2) -> Circle {
        match self {
            CollisionShape::Circle { radius } => Circle::new(position, *radius),
            CollisionShape::Polygon { vertices } => {
                // Calculate bounding circle of polygon
                let mut min = Vec2::new(f64::INFINITY, f64::INFINITY);
                let mut max = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);

                for vertex in vertices {
                    min = min.inf(vertex);
                    max = max.sup(vertex);
                }

                let center = (min + max) * 0.5;
                let radius = (max - min).magnitude() * 0.5;

                Circle::new(position + center, radius)
            }
            CollisionShape::Edge { start, end } => {
                let center = (start + end) * 0.5;
                let radius = (end - start).magnitude() * 0.5;
                Circle::new(position + center, radius)
            }
        }
    }

    /// Calculate AABB for the shape
    pub fn bounding_box(&self, position: Vec2, orientation: f64) -> AABB2D {
        match self {
            CollisionShape::Circle { radius } => {
                let r_vec = Vec2::new(*radius, *radius);
                AABB2D::new(position - r_vec, position + r_vec)
            }
            CollisionShape::Polygon { vertices } => {
                let mut min = Vec2::new(f64::INFINITY, f64::INFINITY);
                let mut max = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);

                let cos = orientation.cos();
                let sin = orientation.sin();

                for vertex in vertices {
                    // Rotate vertex by orientation
                    let rotated = Vec2::new(
                        vertex.x * cos - vertex.y * sin,
                        vertex.x * sin + vertex.y * cos,
                    );
                    let world_vertex = position + rotated;

                    min = min.inf(&world_vertex);
                    max = max.sup(&world_vertex);
                }

                AABB2D::new(min, max)
            }
            CollisionShape::Edge { start, end } => {
                let cos = orientation.cos();
                let sin = orientation.sin();

                // Rotate edge points
                let rotated_start = Vec2::new(
                    start.x * cos - start.y * sin,
                    start.x * sin + start.y * cos,
                );
                let rotated_end = Vec2::new(
                    end.x * cos - end.y * sin,
                    end.x * sin + end.y * cos,
                );

                let world_start = position + rotated_start;
                let world_end = position + rotated_end;

                let min = Vec2::new(world_start.x.min(world_end.x), world_start.y.min(world_end.y));
                let max = Vec2::new(world_start.x.max(world_end.x), world_end.y.max(world_end.y));

                AABB2D::new(min, max)
            }
        }
    }
}

/// Collider component
#[derive(Debug, Clone)]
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
            density: 1000.0, // kg/m²
        }
    }

    pub fn circle(radius: f64) -> Self {
        Self::new(CollisionShape::Circle { radius })
    }

    pub fn polygon(vertices: Vec<Vec2>) -> Self {
        Self::new(CollisionShape::Polygon { vertices })
    }

    pub fn edge(start: Vec2, end: Vec2) -> Self {
        Self::new(CollisionShape::Edge { start, end })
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
    pub point: Vec2,
    pub normal: Vec2,
    pub penetration: f64,
    pub body_a_index: usize,
    pub body_b_index: usize,
}

/// Collision detection result
#[derive(Debug)]
pub enum CollisionResult {
    NoCollision,
    Collision(Vec<Contact>),
}

/// Spatial object wrapper for 2D collision detection
#[derive(Clone)]
pub struct CollisionObject2D {
    pub id: usize,
    pub bounds: tpt_core::AABB2D,
    pub body_index: usize,
}

impl tpt_core::SpatialObject2D for CollisionObject2D {
    fn get_bounds(&self) -> tpt_core::AABB2D {
        self.bounds
    }

    fn get_id(&self) -> usize {
        self.id
    }
}

/// Broad phase collision detection using spatial partitioning
pub struct BroadPhase {
    quadtree: Option<tpt_core::Quadtree<CollisionObject2D>>,
    world_bounds: tpt_core::AABB2D,
    max_objects_per_node: usize,
    max_depth: usize,
}

impl BroadPhase {
    pub fn new(world_bounds: tpt_core::AABB2D) -> Self {
        Self {
            quadtree: Some(tpt_core::Quadtree::new(world_bounds, 8, 6)),
            world_bounds,
            max_objects_per_node: 8,
            max_depth: 6,
        }
    }

    pub fn with_params(world_bounds: tpt_core::AABB2D, max_objects_per_node: usize, max_depth: usize) -> Self {
        Self {
            quadtree: Some(tpt_core::Quadtree::new(world_bounds, max_objects_per_node, max_depth)),
            world_bounds,
            max_objects_per_node,
            max_depth,
        }
    }

    pub fn update_objects(&mut self, bodies: &[(&super::RigidBody, &Collider)]) {
        // Clear and rebuild the quadtree
        if let Some(ref mut quadtree) = self.quadtree {
            quadtree.clear();

            for (i, (body, collider)) in bodies.iter().enumerate() {
                // Skip static/kinematic objects for collision detection
                if body.is_static || body.is_kinematic {
                    continue;
                }

                let bounds = collider.shape.bounding_box(body.position, body.orientation);

                // Expand world bounds if necessary
                if !self.world_bounds.contains_bounds(&bounds) {
                    self.world_bounds = self.world_bounds.union(&bounds);
                    // Recreate quadtree with expanded bounds
                    *quadtree = tpt_core::Quadtree::new(self.world_bounds, self.max_objects_per_node, self.max_depth);
                }

                let collision_obj = CollisionObject2D {
                    id: i,
                    bounds,
                    body_index: i,
                };

                quadtree.insert(collision_obj);
            }
        }
    }

    pub fn find_potential_collisions(&self) -> Vec<(usize, usize)> {
        if let Some(ref quadtree) = self.quadtree {
            quadtree.find_potential_collisions()
        } else {
            Vec::new()
        }
    }

    /// Alternative brute force method for comparison/testing
    pub fn find_potential_collisions_brute_force(&self, bodies: &[(&super::RigidBody, &Collider)]) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();

        for i in 0..bodies.len() {
            for j in (i + 1)..bodies.len() {
                let (body_a, collider_a) = bodies[i];
                let (body_b, collider_b) = bodies[j];

                // Skip if both are static or kinematic
                if (body_a.is_static || body_a.is_kinematic) && (body_b.is_static || body_b.is_kinematic) {
                    continue;
                }

                let aabb_a = collider_a.shape.bounding_box(body_a.position, body_a.orientation);
                let aabb_b = collider_b.shape.bounding_box(body_b.position, body_b.orientation);

                if aabb_a.intersects(&aabb_b) {
                    pairs.push((i, j));
                }
            }
        }

        pairs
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
        body_a_index: usize,
        body_a: &super::RigidBody,
        collider_a: &Collider,
        body_b_index: usize,
        body_b: &super::RigidBody,
        collider_b: &Collider,
    ) -> CollisionResult {
        match (&collider_a.shape, &collider_b.shape) {
            (CollisionShape::Circle { radius: r_a }, CollisionShape::Circle { radius: r_b }) => {
                match self.circle_circle_collision(body_a, *r_a, body_b, *r_b) {
                    CollisionResult::Collision(mut contacts) => {
                        for contact in &mut contacts {
                            contact.body_a_index = body_a_index;
                            contact.body_b_index = body_b_index;
                        }
                        CollisionResult::Collision(contacts)
                    }
                    CollisionResult::NoCollision => CollisionResult::NoCollision,
                }
            }
            (CollisionShape::Circle { radius }, CollisionShape::Polygon { vertices }) => {
                match self.circle_polygon_collision(body_a, *radius, body_b, vertices) {
                    CollisionResult::Collision(mut contacts) => {
                        for contact in &mut contacts {
                            contact.body_a_index = body_a_index;
                            contact.body_b_index = body_b_index;
                        }
                        CollisionResult::Collision(contacts)
                    }
                    CollisionResult::NoCollision => CollisionResult::NoCollision,
                }
            }
            (CollisionShape::Polygon { vertices }, CollisionShape::Circle { radius }) => {
                // Swap and negate result
                match self.circle_polygon_collision(body_b, *radius, body_a, vertices) {
                    CollisionResult::Collision(mut contacts) => {
                        for contact in &mut contacts {
                            contact.normal = -contact.normal;
                            contact.body_a_index = body_b_index; // Swapped
                            contact.body_b_index = body_a_index; // Swapped
                        }
                        CollisionResult::Collision(contacts)
                    }
                    CollisionResult::NoCollision => CollisionResult::NoCollision,
                }
            }
            (CollisionShape::Polygon { vertices: verts_a }, CollisionShape::Polygon { vertices: verts_b }) => {
                self.polygon_polygon_collision(body_a, verts_a, body_b, verts_b)
            }
            _ => CollisionResult::NoCollision, // Other combinations not implemented yet
        }
    }

    fn circle_circle_collision(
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
        let normal = if distance > 0.0 { ab / distance } else { Vec2::new(1.0, 0.0) };
        let penetration = radius_sum - distance;
        let contact_point = body_a.position + normal * radius_a;

        let contact = Contact {
            point: contact_point,
            normal,
            penetration,
            body_a_index: 0, // Will be set by caller
            body_b_index: 1, // Will be set by caller
        };

        CollisionResult::Collision(vec![contact])
    }

    fn circle_polygon_collision(
        &self,
        circle_body: &super::RigidBody,
        circle_radius: f64,
        polygon_body: &super::RigidBody,
        polygon_vertices: &[Vec2],
    ) -> CollisionResult {
        // Transform circle center to polygon local space
        let cos = polygon_body.orientation.cos();
        let sin = polygon_body.orientation.sin();
        let local_circle_center = Vec2::new(
            (circle_body.position.x - polygon_body.position.x) * cos + (circle_body.position.y - polygon_body.position.y) * sin,
            -(circle_body.position.x - polygon_body.position.x) * sin + (circle_body.position.y - polygon_body.position.y) * cos,
        );

        // Find closest edge
        let mut min_distance = f64::INFINITY;
        let mut closest_point = Vec2::zeros();
        let mut normal = Vec2::zeros();

        for i in 0..polygon_vertices.len() {
            let j = (i + 1) % polygon_vertices.len();
            let edge_start = polygon_vertices[i];
            let edge_end = polygon_vertices[j];

            let edge = edge_end - edge_start;
            let to_circle = local_circle_center - edge_start;

            let edge_length_squared = edge.magnitude_squared();
            let t = if edge_length_squared > 0.0 {
                (to_circle.dot(&edge) / edge_length_squared).clamp(0.0, 1.0)
            } else {
                0.0
            };

            let closest = edge_start + edge * t;
            let distance_vec = local_circle_center - closest;
            let distance = distance_vec.magnitude();

            if distance < min_distance {
                min_distance = distance;
                closest_point = closest;
                normal = if distance > 0.0 { distance_vec / distance } else { Vec2::new(0.0, -1.0) };
            }
        }

        if min_distance > circle_radius {
            return CollisionResult::NoCollision;
        }

        let penetration = circle_radius - min_distance;
        let contact_point_local = closest_point + normal * circle_radius;

        // Transform back to world space
        let world_contact_point = Vec2::new(
            polygon_body.position.x + contact_point_local.x * cos - contact_point_local.y * sin,
            polygon_body.position.y + contact_point_local.x * sin + contact_point_local.y * cos,
        );

        let world_normal = Vec2::new(
            normal.x * cos - normal.y * sin,
            normal.x * sin + normal.y * cos,
        );

        let contact = Contact {
            point: world_contact_point,
            normal: world_normal,
            penetration,
            body_a_index: 0, // Will be set by caller
            body_b_index: 1, // Will be set by caller
        };

        CollisionResult::Collision(vec![contact])
    }

    fn polygon_polygon_collision(
        &self,
        _body_a: &super::RigidBody,
        _vertices_a: &[Vec2],
        _body_b: &super::RigidBody,
        _vertices_b: &[Vec2],
    ) -> CollisionResult {
        // SAT (Separating Axis Theorem) implementation would go here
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

    pub fn resolve_contacts(&self, contacts: &[Contact], bodies: &mut [super::RigidBody], _dt: f64) {
        for _ in 0..self.iterations {
            for contact in contacts {
                self.resolve_contact(contact, bodies);
            }
        }
    }

    fn resolve_contact(&self, contact: &Contact, bodies: &mut [super::RigidBody]) {
        // Skip if both bodies are static
        if bodies[contact.body_a_index].is_static && bodies[contact.body_b_index].is_static {
            return;
        }

        // Calculate relative velocity
        let relative_velocity = bodies[contact.body_b_index].get_velocity_at_point(contact.point) -
                               bodies[contact.body_a_index].get_velocity_at_point(contact.point);

        // Calculate separating velocity
        let separating_velocity = relative_velocity.dot(&contact.normal);

        // Check if bodies are separating
        if separating_velocity > 0.0 {
            return;
        }

        // Calculate restitution (simplified)
        let restitution = 0.2;

        // Calculate impulse
        let total_inv_mass = bodies[contact.body_a_index].inv_mass + bodies[contact.body_b_index].inv_mass;
        if total_inv_mass <= 0.0 {
            return;
        }

        let impulse_magnitude = -(1.0 + restitution) * separating_velocity / total_inv_mass;
        let impulse = contact.normal * impulse_magnitude;

        // Dispatch collision event
        if let Some(ref dispatcher) = self.event_dispatcher {
            let collision_event = tpt_core::CollisionEvent {
                entity_a: contact.body_a_index,
                entity_b: contact.body_b_index,
                contact_points: vec![tpt_core::ContactPoint {
                    point: tpt_core::Vec3::new(contact.point.x, contact.point.y, 0.0), // Convert to 3D
                    normal: tpt_core::Vec3::new(contact.normal.x, contact.normal.y, 0.0), // Convert to 3D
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
        if !bodies[contact.body_a_index].is_static {
            bodies[contact.body_a_index].apply_impulse_at_point(-impulse, contact.point);
        }
        if !bodies[contact.body_b_index].is_static {
            bodies[contact.body_b_index].apply_impulse_at_point(impulse, contact.point);
        }

        // Resolve interpenetration
        self.resolve_interpenetration(contact, bodies);
    }

    fn resolve_interpenetration(&self, contact: &Contact, bodies: &mut [super::RigidBody]) {
        if bodies[contact.body_a_index].is_static && bodies[contact.body_b_index].is_static {
            return;
        }

        let total_inv_mass = bodies[contact.body_a_index].inv_mass + bodies[contact.body_b_index].inv_mass;
        if total_inv_mass <= 0.0 {
            return;
        }

        let move_per_inv_mass = contact.normal * (contact.penetration / total_inv_mass);

        if !bodies[contact.body_a_index].is_static {
            bodies[contact.body_a_index].position -= move_per_inv_mass * bodies[contact.body_a_index].inv_mass;
        }
        if !bodies[contact.body_b_index].is_static {
            bodies[contact.body_b_index].position += move_per_inv_mass * bodies[contact.body_b_index].inv_mass;
        }
    }
}
