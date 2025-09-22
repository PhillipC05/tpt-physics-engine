//! Soft body and deformable object simulation for 2D physics

use tpt_core::Vec2;
use std::f64::consts::PI;

/// Individual mass point in a soft body system
#[derive(Debug, Clone)]
pub struct MassPoint {
    /// Current position
    pub position: Vec2,
    /// Previous position (for Verlet integration)
    pub prev_position: Vec2,
    /// Velocity
    pub velocity: Vec2,
    /// Acceleration
    pub acceleration: Vec2,

    /// Mass of this point
    pub mass: f64,
    /// Inverse mass (for efficiency)
    pub inv_mass: f64,

    /// Whether this point is fixed/anchored
    pub is_fixed: bool,

    /// Damping coefficient
    pub damping: f64,

    /// User data
    pub user_data: u64,
}

impl MassPoint {
    /// Create a new mass point
    pub fn new(position: Vec2, mass: f64) -> Self {
        Self {
            position,
            prev_position: position,
            velocity: Vec2::zeros(),
            acceleration: Vec2::zeros(),
            mass,
            inv_mass: 1.0 / mass,
            is_fixed: false,
            damping: 0.99,
            user_data: 0,
        }
    }

    /// Create a fixed/anchored mass point
    pub fn fixed(position: Vec2) -> Self {
        Self {
            position,
            prev_position: position,
            velocity: Vec2::zeros(),
            acceleration: Vec2::zeros(),
            mass: f64::INFINITY,
            inv_mass: 0.0,
            is_fixed: true,
            damping: 1.0,
            user_data: 0,
        }
    }

    /// Apply force to this mass point
    pub fn apply_force(&mut self, force: Vec2) {
        if !self.is_fixed {
            self.acceleration += force * self.inv_mass;
        }
    }

    /// Update position using Verlet integration
    pub fn verlet_integrate(&mut self, dt: f64) {
        if self.is_fixed {
            return;
        }

        // Store current position
        let current_pos = self.position;

        // Verlet integration: x_new = 2*x - x_prev + a*dt²
        self.position = 2.0 * self.position - self.prev_position + self.acceleration * dt * dt;

        // Update velocity (approximate)
        self.velocity = (self.position - self.prev_position) / (2.0 * dt);

        // Apply damping
        self.velocity *= self.damping;

        // Update previous position
        self.prev_position = current_pos;

        // Reset acceleration
        self.acceleration = Vec2::zeros();
    }

    /// Update position using Euler integration (alternative)
    pub fn euler_integrate(&mut self, dt: f64) {
        if self.is_fixed {
            return;
        }

        // Euler integration
        self.velocity += self.acceleration * dt;
        self.position += self.velocity * dt;

        // Apply damping
        self.velocity *= self.damping;

        // Reset acceleration
        self.acceleration = Vec2::zeros();
    }
}

/// Spring constraint between two mass points
#[derive(Debug, Clone)]
pub struct SpringConstraint {
    /// Index of first mass point
    pub point_a: usize,
    /// Index of second mass point
    pub point_b: usize,

    /// Rest length of the spring
    pub rest_length: f64,
    /// Spring stiffness (k)
    pub stiffness: f64,
    /// Damping coefficient
    pub damping: f64,

    /// Whether this constraint is active
    pub is_active: bool,

    /// Break threshold (maximum stretch before breaking)
    pub break_threshold: Option<f64>,
}

impl SpringConstraint {
    /// Create a new spring constraint
    pub fn new(point_a: usize, point_b: usize, stiffness: f64, damping: f64) -> Self {
        Self {
            point_a,
            point_b,
            rest_length: 0.0, // Will be calculated from initial positions
            stiffness,
            damping,
            is_active: true,
            break_threshold: None,
        }
    }

    /// Calculate and apply spring force
    pub fn apply_force(&self, points: &mut [MassPoint]) {
        if !self.is_active {
            return;
        }

        // Calculate current distance and direction
        let delta = points[self.point_b].position - points[self.point_a].position;
        let distance = delta.magnitude();

        if distance < 1e-6 {
            return; // Avoid division by zero
        }

        let direction = delta / distance;

        // Calculate spring force using Hooke's law: F = -k * (current_length - rest_length)
        let displacement = distance - self.rest_length;
        let spring_force = -self.stiffness * displacement;

        // Calculate damping force: F_damping = -damping * relative_velocity
        let relative_velocity = points[self.point_b].velocity - points[self.point_a].velocity;
        let velocity_along_spring = relative_velocity.dot(&direction);
        let damping_force = -self.damping * velocity_along_spring;

        // Total force
        let total_force = (spring_force + damping_force) * direction;

        // Apply forces (equal and opposite)
        if !points[self.point_a].is_fixed {
            points[self.point_a].apply_force(-total_force);
        }
        if !points[self.point_b].is_fixed {
            points[self.point_b].apply_force(total_force);
        }
    }

    /// Check if constraint should break
    pub fn should_break(&self, points: &[MassPoint]) -> bool {
        if let Some(threshold) = self.break_threshold {
            let point_a = &points[self.point_a];
            let point_b = &points[self.point_b];
            let distance = (point_b.position - point_a.position).magnitude();
            let stretch_ratio = distance / self.rest_length;
            stretch_ratio > threshold
        } else {
            false
        }
    }

    /// Initialize rest length from current positions
    pub fn initialize_rest_length(&mut self, points: &[MassPoint]) {
        let point_a = &points[self.point_a];
        let point_b = &points[self.point_b];
        self.rest_length = (point_b.position - point_a.position).magnitude();
    }
}

/// Soft body made of mass points connected by springs
#[derive(Debug, Clone)]
pub struct SoftBody {
    /// Mass points
    pub points: Vec<MassPoint>,
    /// Spring constraints
    pub springs: Vec<SpringConstraint>,

    /// Global gravity force
    pub gravity: Vec2,
    /// Air resistance/damping
    pub air_damping: f64,

    /// Integration method
    pub use_verlet: bool,

    /// Whether the soft body is active
    pub is_active: bool,
}

impl SoftBody {
    /// Create a new soft body
    pub fn new() -> Self {
        Self {
            points: Vec::new(),
            springs: Vec::new(),
            gravity: Vec2::new(0.0, -9.81),
            air_damping: 0.99,
            use_verlet: true,
            is_active: true,
        }
    }

    /// Add a mass point
    pub fn add_point(&mut self, point: MassPoint) {
        self.points.push(point);
    }

    /// Add a spring constraint
    pub fn add_spring(&mut self, spring: SpringConstraint) {
        let mut spring = spring;
        spring.initialize_rest_length(&self.points);
        self.springs.push(spring);
    }

    /// Create a simple rectangular soft body
    pub fn create_rectangle(center: Vec2, width: f64, height: f64, mass_per_point: f64, stiffness: f64) -> Self {
        let mut soft_body = Self::new();

        // Create mass points in a grid
        let cols = 5;
        let rows = 3;
        let point_mass = mass_per_point;

        for row in 0..rows {
            for col in 0..cols {
                let x = center.x - width / 2.0 + (col as f64) * (width / (cols - 1) as f64);
                let y = center.y - height / 2.0 + (row as f64) * (height / (rows - 1) as f64);
                let position = Vec2::new(x, y);

                let mut point = MassPoint::new(position, point_mass);

                // Fix corners
                if (row == 0 || row == rows - 1) && (col == 0 || col == cols - 1) {
                    point.is_fixed = true;
                }

                soft_body.add_point(point);
            }
        }

        // Create springs between adjacent points
        for row in 0..rows {
            for col in 0..cols {
                let current_idx = row * cols + col;

                // Connect to right neighbor
                if col < cols - 1 {
                    let right_idx = current_idx + 1;
                    let spring = SpringConstraint::new(current_idx, right_idx, stiffness, 0.1);
                    soft_body.add_spring(spring);
                }

                // Connect to bottom neighbor
                if row < rows - 1 {
                    let bottom_idx = current_idx + cols;
                    let spring = SpringConstraint::new(current_idx, bottom_idx, stiffness, 0.1);
                    soft_body.add_spring(spring);
                }

                // Connect diagonally (for stability)
                if col < cols - 1 && row < rows - 1 {
                    let diagonal_idx = current_idx + cols + 1;
                    let spring = SpringConstraint::new(current_idx, diagonal_idx, stiffness * 0.5, 0.05);
                    soft_body.add_spring(spring);
                }
            }
        }

        soft_body
    }

    /// Update the soft body physics
    pub fn update(&mut self, dt: f64) {
        if !self.is_active {
            return;
        }

        // Apply global forces
        for point in &mut self.points {
            if !point.is_fixed {
                point.apply_force(self.gravity * point.mass);
            }
        }

        // Apply spring forces
        for spring in &self.springs {
            spring.apply_force(&mut self.points);
        }

        // Integrate positions
        for point in &mut self.points {
            if self.use_verlet {
                point.verlet_integrate(dt);
            } else {
                point.euler_integrate(dt);
            }

            // Apply air damping
            if !point.is_fixed {
                point.velocity *= self.air_damping;
            }
        }

        // Check for broken springs
        self.springs.retain(|spring| !spring.should_break(&self.points));
    }

    /// Apply force to all points in an area
    pub fn apply_force_in_area(&mut self, force: Vec2, center: Vec2, radius: f64) {
        for point in &mut self.points {
            if !point.is_fixed {
                let distance = (point.position - center).magnitude();
                if distance <= radius {
                    let falloff = 1.0 - (distance / radius);
                    point.apply_force(force * falloff);
                }
            }
        }
    }

    /// Get the center of mass
    pub fn center_of_mass(&self) -> Vec2 {
        let mut total_mass = 0.0;
        let mut weighted_position = Vec2::zeros();

        for point in &self.points {
            total_mass += point.mass;
            weighted_position += point.position * point.mass;
        }

        if total_mass > 0.0 {
            weighted_position / total_mass
        } else {
            Vec2::zeros()
        }
    }

    /// Get total kinetic energy
    pub fn kinetic_energy(&self) -> f64 {
        let mut energy = 0.0;
        for point in &self.points {
            let speed_squared = point.velocity.magnitude_squared();
            energy += 0.5 * point.mass * speed_squared;
        }
        energy
    }

    /// Get total potential energy (simplified)
    pub fn potential_energy(&self) -> f64 {
        let mut energy = 0.0;
        let center = self.center_of_mass();

        for point in &self.points {
            // Simplified potential energy based on height
            energy += point.mass * (point.position.y - center.y).abs() * 9.81;
        }
        energy
    }
}

/// Cloth simulation (specialized soft body)
pub struct Cloth {
    soft_body: SoftBody,
    pub width_points: usize,
    pub height_points: usize,
}

impl Cloth {
    /// Create a cloth rectangle
    pub fn new(top_left: Vec2, width: f64, height: f64, points_x: usize, points_y: usize, mass_per_point: f64, stiffness: f64) -> Self {
        let mut soft_body = SoftBody::new();

        // Create grid of points
        for y in 0..points_y {
            for x in 0..points_x {
                let px = top_left.x + (x as f64) * (width / (points_x - 1) as f64);
                let py = top_left.y + (y as f64) * (height / (points_y - 1) as f64);
                let position = Vec2::new(px, py);

                let mut point = MassPoint::new(position, mass_per_point);

                // Fix top row
                if y == 0 {
                    point.is_fixed = true;
                }

                soft_body.add_point(point);
            }
        }

        // Create structural springs (horizontal and vertical)
        for y in 0..points_y {
            for x in 0..points_x {
                let current_idx = y * points_x + x;

                // Horizontal spring
                if x < points_x - 1 {
                    let right_idx = current_idx + 1;
                    let spring = SpringConstraint::new(current_idx, right_idx, stiffness, 0.1);
                    soft_body.add_spring(spring);
                }

                // Vertical spring
                if y < points_y - 1 {
                    let bottom_idx = current_idx + points_x;
                    let spring = SpringConstraint::new(current_idx, bottom_idx, stiffness, 0.1);
                    soft_body.add_spring(spring);
                }
            }
        }

        // Create shear springs (diagonal)
        for y in 0..points_y {
            for x in 0..points_x {
                let current_idx = y * points_x + x;

                // Diagonal springs
                if x < points_x - 1 && y < points_y - 1 {
                    let diagonal_idx = current_idx + points_x + 1;
                    let spring = SpringConstraint::new(current_idx, diagonal_idx, stiffness * 0.5, 0.05);
                    soft_body.add_spring(spring);
                }

                if x > 0 && y < points_y - 1 {
                    let diagonal_idx = current_idx + points_x - 1;
                    let spring = SpringConstraint::new(current_idx, diagonal_idx, stiffness * 0.5, 0.05);
                    soft_body.add_spring(spring);
                }
            }
        }

        Self {
            soft_body,
            width_points: points_x,
            height_points: points_y,
        }
    }

    /// Update cloth physics
    pub fn update(&mut self, dt: f64) {
        self.soft_body.update(dt);
    }

    /// Apply wind force to cloth
    pub fn apply_wind(&mut self, wind_force: Vec2) {
        for point in &mut self.soft_body.points {
            if !point.is_fixed {
                point.apply_force(wind_force);
            }
        }
    }

    /// Get cloth points for rendering
    pub fn points(&self) -> &[MassPoint] {
        &self.soft_body.points
    }

    /// Get cloth springs for rendering
    pub fn springs(&self) -> &[SpringConstraint] {
        &self.soft_body.springs
    }
}

/// Finite Element for 2D continuum mechanics
#[derive(Debug, Clone)]
pub struct FiniteElement {
    /// Indices of the three nodes that make up this triangular element
    pub node_indices: [usize; 3],
    /// Material properties
    pub youngs_modulus: f64,    // E - Young's modulus
    pub poissons_ratio: f64,    // ν - Poisson's ratio
    pub thickness: f64,         // h - element thickness
    /// Element area
    pub area: f64,
    /// Strain-displacement matrix (B matrix)
    pub b_matrix: [[f64; 6]; 3], // 3x6 matrix for 2D plane stress
    /// Constitutive matrix (D matrix)
    pub d_matrix: [[f64; 3]; 3],
    /// Local stiffness matrix
    pub stiffness_matrix: [[f64; 6]; 6],
}

impl FiniteElement {
    /// Create a new triangular finite element
    pub fn new(node_indices: [usize; 3], youngs_modulus: f64, poissons_ratio: f64, thickness: f64) -> Self {
        let mut element = Self {
            node_indices,
            youngs_modulus,
            poissons_ratio,
            thickness,
            area: 0.0,
            b_matrix: [[0.0; 6]; 3],
            d_matrix: [[0.0; 3]; 3],
            stiffness_matrix: [[0.0; 6]; 6],
        };

        element.compute_matrices();
        element
    }

    /// Compute the B matrix (strain-displacement matrix) and D matrix (constitutive matrix)
    pub fn compute_matrices(&mut self) {
        // For a triangular element, we need the coordinates of the three nodes
        // This will be called after the element is added to a mesh with node positions

        // Constitutive matrix for plane stress
        let e = self.youngs_modulus;
        let nu = self.poissons_ratio;
        let factor = e / (1.0 - nu * nu);

        self.d_matrix[0][0] = factor;
        self.d_matrix[0][1] = factor * nu;
        self.d_matrix[1][0] = factor * nu;
        self.d_matrix[1][1] = factor;
        self.d_matrix[2][2] = factor * (1.0 - nu) / 2.0;
    }

    /// Update B matrix based on current node positions
    pub fn update_b_matrix(&mut self, nodes: &[MassPoint]) {
        if self.node_indices.len() < 3 {
            return;
        }

        let p1 = nodes[self.node_indices[0]].position;
        let p2 = nodes[self.node_indices[1]].position;
        let p3 = nodes[self.node_indices[2]].position;

        // Calculate area using cross product
        let area = 0.5 * ((p2.x - p1.x) * (p3.y - p1.y) - (p2.y - p1.y) * (p3.x - p1.x)).abs();
        self.area = area;

        if area < 1e-10 {
            return; // Degenerate element
        }

        // Calculate derivatives of shape functions
        let b1 = (p2.y - p3.y) / (2.0 * area);
        let b2 = (p3.y - p1.y) / (2.0 * area);
        let b3 = (p1.y - p2.y) / (2.0 * area);

        let c1 = (p3.x - p2.x) / (2.0 * area);
        let c2 = (p1.x - p3.x) / (2.0 * area);
        let c3 = (p2.x - p1.x) / (2.0 * area);

        // B matrix for 2D plane stress (3x6)
        // ε = B * u, where u = [u1, v1, u2, v2, u3, v3]^T
        self.b_matrix[0] = [b1, 0.0, b2, 0.0, b3, 0.0];     // ∂u/∂x
        self.b_matrix[1] = [0.0, c1, 0.0, c2, 0.0, c3];     // ∂v/∂y
        self.b_matrix[2] = [c1, b1, c2, b2, c3, b3];         // ∂u/∂y + ∂v/∂x (γ_xy)
    }

    /// Compute local stiffness matrix: K = t * A * B^T * D * B
    pub fn compute_stiffness_matrix(&mut self) {
        // K = t * A * B^T * D * B
        let t = self.thickness;  // thickness
        let a = self.area;       // area

        // Compute B^T * D first (6x3 matrix)
        let mut bt_d = [[0.0; 3]; 6];
        for i in 0..6 {
            for j in 0..3 {
                for k in 0..3 {
                    bt_d[i][j] += self.b_matrix[k][i] * self.d_matrix[k][j];
                }
            }
        }

        // Compute B^T * D * B (6x6 matrix)
        for i in 0..6 {
            for j in 0..6 {
                self.stiffness_matrix[i][j] = 0.0;
                for k in 0..3 {
                    self.stiffness_matrix[i][j] += bt_d[i][k] * self.b_matrix[k][j];
                }
                self.stiffness_matrix[i][j] *= t * a;
            }
        }
    }

    /// Get the stiffness matrix contribution for this element
    pub fn get_stiffness_contribution(&self) -> &[[f64; 6]; 6] {
        &self.stiffness_matrix
    }
}

/// Finite Element Mesh for continuum mechanics simulation
#[derive(Debug)]
pub struct FiniteElementMesh {
    /// Nodes (mass points)
    pub nodes: Vec<MassPoint>,
    /// Finite elements
    pub elements: Vec<FiniteElement>,
    /// Global stiffness matrix (sparse representation would be better for large meshes)
    pub global_stiffness: Vec<Vec<f64>>,
    /// Displacement vector
    pub displacements: Vec<f64>,
    /// Force vector
    pub forces: Vec<f64>,
    /// Boundary conditions (node index -> (dof_x_fixed, dof_y_fixed))
    pub boundary_conditions: std::collections::HashMap<usize, (bool, bool)>,
    /// Material properties
    pub youngs_modulus: f64,
    pub poissons_ratio: f64,
    pub thickness: f64,
    /// Damping
    pub damping: f64,
}

impl FiniteElementMesh {
    /// Create a new finite element mesh
    pub fn new(youngs_modulus: f64, poissons_ratio: f64, thickness: f64) -> Self {
        Self {
            nodes: Vec::new(),
            elements: Vec::new(),
            global_stiffness: Vec::new(),
            displacements: Vec::new(),
            forces: Vec::new(),
            boundary_conditions: std::collections::HashMap::new(),
            youngs_modulus,
            poissons_ratio,
            thickness,
            damping: 0.99,
        }
    }

    /// Add a node to the mesh
    pub fn add_node(&mut self, position: Vec2, mass: f64, is_fixed: bool) {
        let mut node = MassPoint::new(position, mass);
        node.is_fixed = is_fixed;
        self.nodes.push(node);
    }

    /// Add a triangular element to the mesh
    pub fn add_element(&mut self, node_indices: [usize; 3]) {
        let element = FiniteElement::new(
            node_indices,
            self.youngs_modulus,
            self.poissons_ratio,
            self.thickness,
        );
        self.elements.push(element);
    }

    /// Set boundary condition for a node
    pub fn set_boundary_condition(&mut self, node_index: usize, fix_x: bool, fix_y: bool) {
        self.boundary_conditions.insert(node_index, (fix_x, fix_y));
        if node_index < self.nodes.len() {
            self.nodes[node_index].is_fixed = fix_x && fix_y;
        }
    }

    /// Initialize the global matrices
    pub fn initialize_matrices(&mut self) {
        let num_dofs = self.nodes.len() * 2; // 2 DOFs per node (x, y)

        self.global_stiffness = vec![vec![0.0; num_dofs]; num_dofs];
        self.displacements = vec![0.0; num_dofs];
        self.forces = vec![0.0; num_dofs];

        // Update B matrices for all elements
        for element in &mut self.elements {
            element.update_b_matrix(&self.nodes);
            element.compute_stiffness_matrix();
        }

        // Assemble global stiffness matrix
        self.assemble_global_stiffness();
    }

    /// Assemble the global stiffness matrix from element contributions
    fn assemble_global_stiffness(&mut self) {
        for element in &self.elements {
            let k_local = element.get_stiffness_contribution();

            for i in 0..3 {
                for j in 0..3 {
                    let global_i = element.node_indices[i] * 2;
                    let global_j = element.node_indices[j] * 2;

                    // Add contributions for both x and y DOFs
                    for di in 0..2 {
                        for dj in 0..2 {
                            let gi = global_i + di;
                            let gj = global_j + dj;
                            let local_idx = i * 2 + di;
                            let local_jdx = j * 2 + dj;

                            if gi < self.global_stiffness.len() && gj < self.global_stiffness[gi].len() {
                                self.global_stiffness[gi][gj] += k_local[local_idx][local_jdx];
                            }
                        }
                    }
                }
            }
        }
    }

    /// Apply force to a node
    pub fn apply_force(&mut self, node_index: usize, force: Vec2) {
        if node_index >= self.nodes.len() {
            return;
        }

        let dof_x = node_index * 2;
        let dof_y = node_index * 2 + 1;

        if dof_x < self.forces.len() {
            self.forces[dof_x] += force.x;
        }
        if dof_y < self.forces.len() {
            self.forces[dof_y] += force.y;
        }
    }

    /// Apply gravity to all nodes
    pub fn apply_gravity(&mut self, gravity: Vec2) {
        for (i, node) in self.nodes.iter().enumerate() {
            if !node.is_fixed {
                self.apply_force(i, gravity * node.mass);
            }
        }
    }

    /// Solve the finite element system using conjugate gradient method
    pub fn solve_system(&mut self, max_iterations: usize, tolerance: f64) {
        let n = self.forces.len();

        // Apply boundary conditions
        for (node_idx, (fix_x, fix_y)) in &self.boundary_conditions {
            let dof_x = node_idx * 2;
            let dof_y = node_idx * 2 + 1;

            if *fix_x && dof_x < n {
                // Fix displacement to zero
                self.displacements[dof_x] = 0.0;
                // Clear row and column in stiffness matrix
                for i in 0..n {
                    self.global_stiffness[dof_x][i] = 0.0;
                    self.global_stiffness[i][dof_x] = 0.0;
                }
                self.global_stiffness[dof_x][dof_x] = 1.0;
                self.forces[dof_x] = 0.0;
            }

            if *fix_y && dof_y < n {
                self.displacements[dof_y] = 0.0;
                for i in 0..n {
                    self.global_stiffness[dof_y][i] = 0.0;
                    self.global_stiffness[i][dof_y] = 0.0;
                }
                self.global_stiffness[dof_y][dof_y] = 1.0;
                self.forces[dof_y] = 0.0;
            }
        }

        // Simple Jacobi iteration (for demonstration - conjugate gradient would be better)
        let mut residual = vec![0.0; n];
        let mut new_displacements = self.displacements.clone();

        for _ in 0..max_iterations {
            let mut max_residual = 0.0;

            for i in 0..n {
                if self.global_stiffness[i][i].abs() > 1e-10 {
                    let mut sum = 0.0;
                    for j in 0..n {
                        if j != i {
                            sum += self.global_stiffness[i][j] * self.displacements[j];
                        }
                    }
                    residual[i] = self.forces[i] - sum;
                    new_displacements[i] = self.displacements[i] + residual[i] / self.global_stiffness[i][i];
                    max_residual = max_residual.max(residual[i].abs());
                }
            }

            self.displacements.copy_from_slice(&new_displacements);

            if max_residual < tolerance {
                break;
            }
        }
    }

    /// Update node positions based on computed displacements
    pub fn update_positions(&mut self) {
        for (i, node) in self.nodes.iter_mut().enumerate() {
            if !node.is_fixed {
                let dof_x = i * 2;
                let dof_y = i * 2 + 1;

                if dof_x < self.displacements.len() && dof_y < self.displacements.len() {
                    node.position.x += self.displacements[dof_x];
                    node.position.y += self.displacements[dof_y];

                    // Update velocity (approximate)
                    node.velocity.x = self.displacements[dof_x];
                    node.velocity.y = self.displacements[dof_y];
                }
            }
        }
    }

    /// Update the FEM simulation
    pub fn update(&mut self, dt: f64) {
        // Reset forces
        self.forces.fill(0.0);

        // Apply gravity
        self.apply_gravity(Vec2::new(0.0, -9.81));

        // Solve the system
        self.solve_system(50, 1e-6);

        // Update positions
        self.update_positions();

        // Apply damping
        for node in &mut self.nodes {
            if !node.is_fixed {
                node.velocity *= self.damping;
            }
        }
    }

    /// Create a simple rectangular FEM mesh
    pub fn create_rectangle(center: Vec2, width: f64, height: f64, elements_x: usize, elements_y: usize) -> Self {
        let mut mesh = Self::new(1e7, 0.3, 0.1); // Typical rubber-like material

        let nodes_x = elements_x + 1;
        let nodes_y = elements_y + 1;

        // Create nodes
        for y in 0..nodes_y {
            for x in 0..nodes_x {
                let px = center.x - width / 2.0 + (x as f64) * (width / (nodes_x - 1) as f64);
                let py = center.y - height / 2.0 + (y as f64) * (height / (nodes_y - 1) as f64);
                let position = Vec2::new(px, py);

                let mass = 1.0;
                let is_fixed = (y == 0 || y == nodes_y - 1) && (x == 0 || x == nodes_x - 1); // Fix corners

                mesh.add_node(position, mass, is_fixed);
            }
        }

        // Create elements
        for y in 0..elements_y {
            for x in 0..elements_x {
                let n1 = y * nodes_x + x;
                let n2 = y * nodes_x + x + 1;
                let n3 = (y + 1) * nodes_x + x;
                let n4 = (y + 1) * nodes_x + x + 1;

                // Create two triangles per quad
                mesh.add_element([n1, n2, n3]);
                mesh.add_element([n2, n4, n3]);
            }
        }

        mesh.initialize_matrices();
        mesh
    }

    /// Get nodes for rendering
    pub fn nodes(&self) -> &[MassPoint] {
        &self.nodes
    }

    /// Get elements for rendering
    pub fn elements(&self) -> &[FiniteElement] {
        &self.elements
    }
}

/// Soft body system manager
pub struct SoftBodySystem {
    soft_bodies: Vec<SoftBody>,
    cloths: Vec<Cloth>,
    fem_meshes: Vec<FiniteElementMesh>,
}

impl SoftBodySystem {
    /// Create a new soft body system
    pub fn new() -> Self {
        Self {
            soft_bodies: Vec::new(),
            cloths: Vec::new(),
            fem_meshes: Vec::new(),
        }
    }

    /// Add a soft body
    pub fn add_soft_body(&mut self, soft_body: SoftBody) {
        self.soft_bodies.push(soft_body);
    }

    /// Add a cloth
    pub fn add_cloth(&mut self, cloth: Cloth) {
        self.cloths.push(cloth);
    }

    /// Add a finite element mesh
    pub fn add_fem_mesh(&mut self, mesh: FiniteElementMesh) {
        self.fem_meshes.push(mesh);
    }

    /// Update all soft bodies, cloths, and FEM meshes
    pub fn update(&mut self, dt: f64) {
        for soft_body in &mut self.soft_bodies {
            soft_body.update(dt);
        }

        for cloth in &mut self.cloths {
            cloth.update(dt);
        }

        for fem_mesh in &mut self.fem_meshes {
            fem_mesh.update(dt);
        }
    }

    /// Apply force to all soft bodies in an area
    pub fn apply_force_in_area(&mut self, force: Vec2, center: Vec2, radius: f64) {
        for soft_body in &mut self.soft_bodies {
            soft_body.apply_force_in_area(force, center, radius);
        }

        // Apply to FEM meshes
        for fem_mesh in &mut self.fem_meshes {
            for (i, node) in fem_mesh.nodes.iter().enumerate() {
                if !node.is_fixed {
                    let distance = (node.position - center).magnitude();
                    if distance <= radius {
                        let falloff = 1.0 - (distance / radius);
                        fem_mesh.apply_force(i, force * falloff);
                    }
                }
            }
        }
    }

    /// Get all soft bodies
    pub fn soft_bodies(&self) -> &[SoftBody] {
        &self.soft_bodies
    }

    /// Get all cloths
    pub fn cloths(&self) -> &[Cloth] {
        &self.cloths
    }

    /// Get all FEM meshes
    pub fn fem_meshes(&self) -> &[FiniteElementMesh] {
        &self.fem_meshes
    }

    /// Get mutable access to soft bodies
    pub fn soft_bodies_mut(&mut self) -> &mut [SoftBody] {
        &mut self.soft_bodies
    }

    /// Get mutable access to cloths
    pub fn cloths_mut(&mut self) -> &mut [Cloth] {
        &mut self.cloths
    }

    /// Get mutable access to FEM meshes
    pub fn fem_meshes_mut(&mut self) -> &mut [FiniteElementMesh] {
        &mut self.fem_meshes
    }

    /// Create a FEM-based soft body
    pub fn create_fem_soft_body(center: Vec2, width: f64, height: f64, elements_x: usize, elements_y: usize, youngs_modulus: f64, poissons_ratio: f64, thickness: f64) -> FiniteElementMesh {
        FiniteElementMesh::create_rectangle(center, width, height, elements_x, elements_y)
    }

    /// Get total energy of all systems
    pub fn total_energy(&self) -> f64 {
        let mut energy = 0.0;

        for soft_body in &self.soft_bodies {
            energy += soft_body.kinetic_energy() + soft_body.potential_energy();
        }

        for cloth in &self.cloths {
            energy += cloth.soft_body.kinetic_energy() + cloth.soft_body.potential_energy();
        }

        // FEM energy calculation would be more complex
        // For now, approximate with kinetic energy
        for fem_mesh in &self.fem_meshes {
            for node in &fem_mesh.nodes {
                let speed_squared = node.velocity.magnitude_squared();
                energy += 0.5 * node.mass * speed_squared;
            }
        }

        energy
    }
}
