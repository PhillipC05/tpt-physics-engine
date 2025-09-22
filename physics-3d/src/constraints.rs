//! Constraints and joints for rigid body dynamics

use tpt_core::{Component, Vec3, System, World, QueryMut, Result};

/// Constraint types
#[derive(Debug, Clone)]
pub enum ConstraintType {
    Distance { target_distance: f64 },
    BallSocket { anchor_a: Vec3, anchor_b: Vec3 },
    Hinge { anchor: Vec3, axis: Vec3 },
    Prismatic { anchor: Vec3, axis: Vec3 },
    Fixed,
}

/// Constraint component
#[derive(Debug, Clone)]
pub struct Constraint {
    pub entity_a: tpt_core::Entity,
    pub entity_b: tpt_core::Entity,
    pub constraint_type: ConstraintType,
    pub stiffness: f64,
    pub damping: f64,
    pub broken: bool,
    pub break_force: f64,
}

impl Constraint {
    pub fn new(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity, constraint_type: ConstraintType) -> Self {
        Self {
            entity_a,
            entity_b,
            constraint_type,
            stiffness: 1000.0,
            damping: 10.0,
            broken: false,
            break_force: f64::INFINITY,
        }
    }

    pub fn distance(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity, distance: f64) -> Self {
        Self::new(entity_a, entity_b, ConstraintType::Distance { target_distance: distance })
    }

    pub fn ball_socket(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity, anchor_a: Vec3, anchor_b: Vec3) -> Self {
        Self::new(entity_a, entity_b, ConstraintType::BallSocket { anchor_a, anchor_b })
    }

    pub fn hinge(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity, anchor: Vec3, axis: Vec3) -> Self {
        Self::new(entity_a, entity_b, ConstraintType::Hinge { anchor, axis })
    }

    pub fn fixed(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity) -> Self {
        Self::new(entity_a, entity_b, ConstraintType::Fixed)
    }

    pub fn with_stiffness(mut self, stiffness: f64) -> Self {
        self.stiffness = stiffness;
        self
    }

    pub fn with_damping(mut self, damping: f64) -> Self {
        self.damping = damping;
        self
    }

    pub fn breakable(mut self, break_force: f64) -> Self {
        self.break_force = break_force;
        self
    }
}



/// Constraint solver using Projected Gauss-Seidel
pub struct ConstraintSolver {
    iterations: usize,
}

impl ConstraintSolver {
    pub fn new(iterations: usize) -> Self {
        Self { iterations }
    }

    pub fn solve_constraints(&self, world: &mut World, dt: f64) -> Result<()> {
        let mut constraints = Vec::new();

        // Collect all constraints
        {
            let query = world.query::<Constraint>();
            for (_, constraint) in query.iter() {
                if !constraint.broken {
                    constraints.push(constraint.clone());
                }
            }
        }

        // Solve constraints iteratively
        for _ in 0..self.iterations {
            for constraint in &constraints {
                self.solve_constraint(world, constraint, dt);
            }
        }

        Ok(())
    }

    fn solve_constraint(&self, world: &mut World, constraint: &Constraint, dt: f64) {
        let entity_a = constraint.entity_a;
        let entity_b = constraint.entity_b;

        let mut body_a = match world.get_component_mut::<super::RigidBody>(entity_a) {
            Some(body) => body,
            None => return,
        };

        let mut body_b = match world.get_component_mut::<super::RigidBody>(entity_b) {
            Some(body) => body,
            None => return,
        };

        // Skip if both bodies are static
        if body_a.is_static && body_b.is_static {
            return;
        }

        match &constraint.constraint_type {
            ConstraintType::Distance { target_distance } => {
                self.solve_distance_constraint(&mut body_a, &mut body_b, *target_distance, constraint, dt);
            }
            ConstraintType::BallSocket { anchor_a, anchor_b } => {
                self.solve_ball_socket_constraint(&mut body_a, &mut body_b, *anchor_a, *anchor_b, constraint, dt);
            }
            ConstraintType::Hinge { anchor, axis } => {
                self.solve_hinge_constraint(&mut body_a, &mut body_b, *anchor, *axis, constraint, dt);
            }
            ConstraintType::Prismatic { anchor, axis } => {
                self.solve_prismatic_constraint(&mut body_a, &mut body_b, *anchor, *axis, constraint, dt);
            }
            ConstraintType::Fixed => {
                self.solve_fixed_constraint(&mut body_a, &mut body_b, constraint, dt);
            }
        }
    }

    fn solve_distance_constraint(
        &self,
        body_a: &mut super::RigidBody,
        body_b: &mut super::RigidBody,
        target_distance: f64,
        constraint: &Constraint,
        dt: f64,
    ) {
        let world_pos_a = body_a.position;
        let world_pos_b = body_b.position;

        let delta = world_pos_b - world_pos_a;
        let current_distance = delta.magnitude();

        if current_distance < 1e-6 {
            return; // Avoid division by zero
        }

        let normal = delta / current_distance;
        let error = current_distance - target_distance;

        // Spring-damper system
        let relative_velocity = body_b.velocity - body_a.velocity;
        let velocity_error = relative_velocity.dot(&normal);

        let spring_force = -constraint.stiffness * error;
        let damper_force = -constraint.damping * velocity_error;

        let total_force = spring_force + damper_force;
        let impulse = normal * total_force * dt;

        if !body_a.is_static {
            body_a.apply_impulse(-impulse);
        }
        if !body_b.is_static {
            body_b.apply_impulse(impulse);
        }
    }

    fn solve_ball_socket_constraint(
        &self,
        body_a: &mut super::RigidBody,
        body_b: &mut super::RigidBody,
        anchor_a: Vec3,
        anchor_b: Vec3,
        constraint: &Constraint,
        dt: f64,
    ) {
        // Transform anchors to world space
        let world_anchor_a = body_a.position + body_a.orientation * anchor_a;
        let world_anchor_b = body_b.position + body_b.orientation * anchor_b;

        let delta = world_anchor_b - world_anchor_a;
        let error = delta.magnitude();

        if error < 1e-6 {
            return;
        }

        let normal = delta / error;

        // Calculate relative velocity at anchor points
        let vel_a = body_a.get_velocity_at_point(world_anchor_a);
        let vel_b = body_b.get_velocity_at_point(world_anchor_b);
        let relative_velocity = vel_b - vel_a;
        let velocity_error = relative_velocity.dot(&normal);

        // Spring-damper
        let spring_force = -constraint.stiffness * error;
        let damper_force = -constraint.damping * velocity_error;
        let total_force = spring_force + damper_force;

        let impulse = normal * total_force * dt;

        if !body_a.is_static {
            body_a.apply_impulse_at_point(-impulse, world_anchor_a);
        }
        if !body_b.is_static {
            body_b.apply_impulse_at_point(impulse, world_anchor_b);
        }
    }

    fn solve_hinge_constraint(
        &self,
        body_a: &mut super::RigidBody,
        body_b: &mut super::RigidBody,
        anchor: Vec3,
        axis: Vec3,
        constraint: &Constraint,
        dt: f64,
    ) {
        // Simplified hinge - just maintain distance and angular constraint
        // Full hinge would require more complex angular constraints

        // First, maintain the anchor point constraint (like ball-socket)
        self.solve_ball_socket_constraint(body_a, body_b, anchor, anchor, constraint, dt);

        // Then, constrain angular motion around the axis
        // This is a simplified version - real hinges need proper angular constraints
        let axis_a = body_a.orientation * axis;
        let axis_b = body_b.orientation * axis;

        let angle_error = axis_a.cross(&axis_b).magnitude();

        if angle_error > 1e-6 {
            let correction_axis = axis_a.cross(&axis_b).normalize();
            let angular_impulse = correction_axis * constraint.stiffness * angle_error * dt;

            if !body_a.is_static {
                body_a.apply_angular_impulse(angular_impulse);
            }
            if !body_b.is_static {
                body_b.apply_angular_impulse(-angular_impulse);
            }
        }
    }

    fn solve_prismatic_constraint(
        &self,
        body_a: &mut super::RigidBody,
        body_b: &mut super::RigidBody,
        anchor: Vec3,
        axis: Vec3,
        constraint: &Constraint,
        dt: f64,
    ) {
        // Simplified prismatic - maintain anchor and allow motion along axis
        // Full prismatic would constrain motion perpendicular to axis
        self.solve_ball_socket_constraint(body_a, body_b, anchor, anchor, constraint, dt);
    }

    fn solve_fixed_constraint(
        &self,
        body_a: &mut super::RigidBody,
        body_b: &mut super::RigidBody,
        constraint: &Constraint,
        dt: f64,
    ) {
        // Fixed constraint - maintain both position and orientation
        // This is a simplified version - real fixed joints need full 6DOF constraints

        // Position constraint (like ball-socket)
        self.solve_ball_socket_constraint(body_a, body_b, Vec3::zeros(), Vec3::zeros(), constraint, dt);

        // Orientation constraint (simplified)
        let angle_error = (body_a.orientation.inverse() * body_b.orientation).angle();

        if angle_error > 1e-6 {
            let correction_axis = (body_a.orientation.inverse() * body_b.orientation).scaled_axis();
            let angular_impulse = correction_axis * constraint.stiffness * angle_error * dt;

            if !body_a.is_static {
                body_a.apply_angular_impulse(angular_impulse);
            }
            if !body_b.is_static {
                body_b.apply_angular_impulse(-angular_impulse);
            }
        }
    }
}

impl System for ConstraintSolver {
    fn update(&mut self, world: &mut World, dt: f64) -> Result<()> {
        self.solve_constraints(world, dt)
    }
}

/// Joint component (higher-level constraint wrapper)
#[derive(Debug, Clone)]
pub struct Joint {
    pub constraint: Constraint,
    pub joint_type: JointType,
}

#[derive(Debug, Clone)]
pub enum JointType {
    Distance,
    BallSocket,
    Hinge,
    Prismatic,
    Fixed,
}

impl Joint {
    pub fn distance(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity, distance: f64) -> Self {
        Self {
            constraint: Constraint::distance(entity_a, entity_b, distance),
            joint_type: JointType::Distance,
        }
    }

    pub fn ball_socket(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity, anchor_a: Vec3, anchor_b: Vec3) -> Self {
        Self {
            constraint: Constraint::ball_socket(entity_a, entity_b, anchor_a, anchor_b),
            joint_type: JointType::BallSocket,
        }
    }

    pub fn hinge(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity, anchor: Vec3, axis: Vec3) -> Self {
        Self {
            constraint: Constraint::hinge(entity_a, entity_b, anchor, axis),
            joint_type: JointType::Hinge,
        }
    }

    pub fn fixed(entity_a: tpt_core::Entity, entity_b: tpt_core::Entity) -> Self {
        Self {
            constraint: Constraint::fixed(entity_a, entity_b),
            joint_type: JointType::Fixed,
        }
    }
}

impl Component for Joint {}
