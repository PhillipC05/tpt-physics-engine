//! Fluid dynamics simulation using Smoothed Particle Hydrodynamics (SPH)

use tpt_core::Vec2;

/// Individual fluid particle
#[derive(Debug, Clone)]
pub struct FluidParticle {
    /// Current position
    pub position: Vec2,
    /// Velocity
    pub velocity: Vec2,
    /// Acceleration
    pub acceleration: Vec2,

    /// Mass of the particle
    pub mass: f64,
    /// Density at particle position
    pub density: f64,
    /// Pressure at particle position
    pub pressure: f64,

    /// Smoothing length (h) for kernel functions
    pub smoothing_length: f64,

    /// Particle type (fluid, boundary, etc.)
    pub particle_type: ParticleType,

    /// User data
    pub user_data: u64,
}

impl FluidParticle {
    /// Create a new fluid particle
    pub fn new(position: Vec2, velocity: Vec2, mass: f64, smoothing_length: f64) -> Self {
        Self {
            position,
            velocity,
            acceleration: Vec2::zeros(),
            mass,
            density: 0.0,
            pressure: 0.0,
            smoothing_length,
            particle_type: ParticleType::Fluid,
            user_data: 0,
        }
    }

    /// Create a boundary particle
    pub fn boundary(position: Vec2, mass: f64, smoothing_length: f64) -> Self {
        Self {
            position,
            velocity: Vec2::zeros(),
            acceleration: Vec2::zeros(),
            mass,
            density: 0.0,
            pressure: 0.0,
            smoothing_length,
            particle_type: ParticleType::Boundary,
            user_data: 0,
        }
    }
}

/// Particle types for different behaviors
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleType {
    /// Normal fluid particle
    Fluid,
    /// Boundary particle (fixed)
    Boundary,
    /// Air particle (less dense)
    Air,
}

/// SPH kernel functions for interpolation
pub struct SPHKernel;

impl SPHKernel {
    /// Poly6 kernel for density estimation
    pub fn poly6_kernel(r: f64, h: f64) -> f64 {
        if r >= h {
            return 0.0;
        }

        let h_squared = h * h;
        let r_squared = r * r;
        let diff = h_squared - r_squared;

        (315.0 / (64.0 * std::f64::consts::PI * h_squared * h_squared * h)) * diff * diff * diff
    }

    /// Spiky kernel gradient for pressure forces
    pub fn spiky_kernel_gradient(r: Vec2, h: f64) -> Vec2 {
        let r_magnitude = r.magnitude();

        if r_magnitude >= h || r_magnitude == 0.0 {
            return Vec2::zeros();
        }

        let diff = h - r_magnitude;
        let factor = (45.0 / (std::f64::consts::PI * h * h * h * h * h * h)) * diff * diff;

        -(r / r_magnitude) * factor
    }

    /// Viscosity kernel laplacian for viscosity forces
    pub fn viscosity_kernel_laplacian(r_magnitude: f64, h: f64) -> f64 {
        if r_magnitude >= h {
            return 0.0;
        }

        (45.0 / (std::f64::consts::PI * h * h * h * h * h * h)) * (h - r_magnitude)
    }
}

/// SPH fluid solver
pub struct SPHFluidSolver {
    /// Rest density of the fluid
    pub rest_density: f64,
    /// Gas constant for pressure calculation
    pub gas_constant: f64,
    /// Viscosity coefficient
    pub viscosity: f64,
    /// Time step
    pub time_step: f64,

    /// Gravity force
    pub gravity: Vec2,

    /// Surface tension coefficient
    pub surface_tension: f64,

    /// Particles in the simulation
    particles: Vec<FluidParticle>,

    /// Neighbor list for optimization
    neighbor_list: Vec<Vec<usize>>,
}

impl SPHFluidSolver {
    /// Create a new SPH fluid solver
    pub fn new() -> Self {
        Self {
            rest_density: 1000.0, // Water density
            gas_constant: 20.0,
            viscosity: 0.1,
            time_step: 1.0 / 60.0,
            gravity: Vec2::new(0.0, -9.81),
            surface_tension: 0.072, // Water surface tension
            particles: Vec::new(),
            neighbor_list: Vec::new(),
        }
    }

    /// Add a particle to the simulation
    pub fn add_particle(&mut self, particle: FluidParticle) {
        self.particles.push(particle);
    }

    /// Update the fluid simulation
    pub fn update(&mut self) {
        // Build neighbor list
        self.build_neighbor_list();

        // Compute density and pressure
        self.compute_density_and_pressure();

        // Compute forces
        self.compute_forces();

        // Integrate positions and velocities
        self.integrate();
    }

    /// Build neighbor list for each particle
    fn build_neighbor_list(&mut self) {
        self.neighbor_list = vec![Vec::new(); self.particles.len()];

        for i in 0..self.particles.len() {
            for j in (i + 1)..self.particles.len() {
                let r = self.particles[j].position - self.particles[i].position;
                let distance = r.magnitude();

                let h_i = self.particles[i].smoothing_length;
                let h_j = self.particles[j].smoothing_length;
                let max_h = h_i.max(h_j);

                if distance <= max_h {
                    self.neighbor_list[i].push(j);
                    self.neighbor_list[j].push(i);
                }
            }
        }
    }

    /// Compute density and pressure for all particles
    fn compute_density_and_pressure(&mut self) {
        for i in 0..self.particles.len() {
            let mut density = 0.0;

            // Self contribution
            let h = self.particles[i].smoothing_length;
            density += self.particles[i].mass * SPHKernel::poly6_kernel(0.0, h);

            // Neighbor contributions
            for &j in &self.neighbor_list[i] {
                let r = self.particles[j].position - self.particles[i].position;
                let distance = r.magnitude();
                let h_ij = (self.particles[i].smoothing_length + self.particles[j].smoothing_length) / 2.0;

                density += self.particles[j].mass * SPHKernel::poly6_kernel(distance, h_ij);
            }

            self.particles[i].density = density;

            // Compute pressure using ideal gas equation
            let pressure = self.gas_constant * (density - self.rest_density);
            self.particles[i].pressure = pressure.max(0.0); // No negative pressure
        }
    }

    /// Compute forces for all particles
    fn compute_forces(&mut self) {
        for i in 0..self.particles.len() {
            if matches!(self.particles[i].particle_type, ParticleType::Boundary) {
                continue; // Boundary particles don't move
            }

            let mut force = Vec2::zeros();

            // Gravity force
            force += self.gravity * self.particles[i].mass;

            // Pressure and viscosity forces from neighbors
            for &j in &self.neighbor_list[i] {
                let r = self.particles[j].position - self.particles[i].position;
                let distance = r.magnitude();

                if distance == 0.0 {
                    continue;
                }

                let h_ij = (self.particles[i].smoothing_length + self.particles[j].smoothing_length) / 2.0;

                // Pressure force
                let pressure_force = -self.particles[j].mass *
                    (self.particles[i].pressure / (self.particles[i].density * self.particles[i].density) +
                     self.particles[j].pressure / (self.particles[j].density * self.particles[j].density)) *
                    SPHKernel::spiky_kernel_gradient(r, h_ij);

                force += pressure_force;

                // Viscosity force
                let viscosity_force = self.viscosity * self.particles[j].mass *
                    ((self.particles[j].velocity - self.particles[i].velocity) / self.particles[j].density) *
                    SPHKernel::viscosity_kernel_laplacian(distance, h_ij);

                force += viscosity_force;
            }

            self.particles[i].acceleration = force / self.particles[i].mass;
        }
    }

    /// Integrate positions and velocities
    fn integrate(&mut self) {
        for particle in &mut self.particles {
            if matches!(particle.particle_type, ParticleType::Boundary) {
                continue; // Boundary particles don't move
            }

            // Update velocity
            particle.velocity += particle.acceleration * self.time_step;

            // Update position
            particle.position += particle.velocity * self.time_step;

            // Reset acceleration
            particle.acceleration = Vec2::zeros();
        }
    }

    /// Get all particles
    pub fn particles(&self) -> &[FluidParticle] {
        &self.particles
    }

    /// Get mutable access to particles
    pub fn particles_mut(&mut self) -> &mut [FluidParticle] {
        &mut self.particles
    }

    /// Get particle count
    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }

    /// Clear all particles
    pub fn clear(&mut self) {
        self.particles.clear();
        self.neighbor_list.clear();
    }

    /// Set gravity
    pub fn set_gravity(&mut self, gravity: Vec2) {
        self.gravity = gravity;
    }

    /// Set time step
    pub fn set_time_step(&mut self, dt: f64) {
        self.time_step = dt;
    }
}

/// Fluid container for boundary handling
pub struct FluidContainer {
    /// Container bounds
    pub min_bounds: Vec2,
    pub max_bounds: Vec2,

    /// Boundary particle spacing
    pub boundary_spacing: f64,
}

impl FluidContainer {
    /// Create a new fluid container
    pub fn new(min_bounds: Vec2, max_bounds: Vec2, boundary_spacing: f64) -> Self {
        Self {
            min_bounds,
            max_bounds,
            boundary_spacing,
        }
    }

    /// Generate boundary particles for the container
    pub fn generate_boundary_particles(&self, mass: f64, smoothing_length: f64) -> Vec<FluidParticle> {
        let mut boundary_particles = Vec::new();

        let width = self.max_bounds.x - self.min_bounds.x;
        let height = self.max_bounds.y - self.min_bounds.y;

        let num_x = ((width / self.boundary_spacing).ceil() as usize).max(2);
        let num_y = ((height / self.boundary_spacing).ceil() as usize).max(2);

        // Bottom boundary
        for i in 0..num_x {
            let x = self.min_bounds.x + (i as f64) * (width / (num_x - 1) as f64);
            let y = self.min_bounds.y;
            let position = Vec2::new(x, y);
            boundary_particles.push(FluidParticle::boundary(position, mass, smoothing_length));
        }

        // Top boundary
        for i in 0..num_x {
            let x = self.min_bounds.x + (i as f64) * (width / (num_x - 1) as f64);
            let y = self.max_bounds.y;
            let position = Vec2::new(x, y);
            boundary_particles.push(FluidParticle::boundary(position, mass, smoothing_length));
        }

        // Left boundary (excluding corners)
        for i in 1..(num_y - 1) {
            let x = self.min_bounds.x;
            let y = self.min_bounds.y + (i as f64) * (height / (num_y - 1) as f64);
            let position = Vec2::new(x, y);
            boundary_particles.push(FluidParticle::boundary(position, mass, smoothing_length));
        }

        // Right boundary (excluding corners)
        for i in 1..(num_y - 1) {
            let x = self.max_bounds.x;
            let y = self.min_bounds.y + (i as f64) * (height / (num_y - 1) as f64);
            let position = Vec2::new(x, y);
            boundary_particles.push(FluidParticle::boundary(position, mass, smoothing_length));
        }

        boundary_particles
    }

    /// Check if a position is inside the container
    pub fn contains(&self, position: Vec2) -> bool {
        position.x >= self.min_bounds.x && position.x <= self.max_bounds.x &&
        position.y >= self.min_bounds.y && position.y <= self.max_bounds.y
    }
}

/// Grid cell for MAC method
#[derive(Debug, Clone)]
pub struct GridCell {
    /// Pressure in the cell
    pub pressure: f64,
    /// Density in the cell
    pub density: f64,
    /// Temperature in the cell
    pub temperature: f64,
    /// Cell type (fluid, air, solid)
    pub cell_type: CellType,
    /// Divergence of velocity field
    pub divergence: f64,
}

impl GridCell {
    pub fn new() -> Self {
        Self {
            pressure: 0.0,
            density: 1.0, // Air density
            temperature: 293.15, // Room temperature in Kelvin
            cell_type: CellType::Air,
            divergence: 0.0,
        }
    }
}

/// Cell types for different materials
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellType {
    /// Fluid cell
    Fluid,
    /// Air cell
    Air,
    /// Solid boundary
    Solid,
}

/// MAC (Marker and Cell) grid for fluid simulation
pub struct MACGrid {
    /// Grid dimensions
    pub width: usize,
    pub height: usize,

    /// Cell size
    pub cell_size: f64,

    /// Grid bounds
    pub min_bounds: Vec2,
    pub max_bounds: Vec2,

    /// Grid cells
    pub cells: Vec<Vec<GridCell>>,

    /// Velocity components (staggered grid)
    /// u[i][j] is velocity in x-direction at (i+0.5, j)
    pub u_velocity: Vec<Vec<f64>>,
    /// v[i][j] is velocity in y-direction at (i, j+0.5)
    pub v_velocity: Vec<Vec<f64>>,

    /// Previous velocity components for advection
    pub u_velocity_prev: Vec<Vec<f64>>,
    pub v_velocity_prev: Vec<Vec<f64>>,
}

impl MACGrid {
    /// Create a new MAC grid
    pub fn new(width: usize, height: usize, cell_size: f64, min_bounds: Vec2) -> Self {
        let max_bounds = min_bounds + Vec2::new(width as f64 * cell_size, height as f64 * cell_size);

        let mut cells = vec![vec![GridCell::new(); height]; width];
        let mut u_velocity = vec![vec![0.0; height]; width + 1];
        let mut v_velocity = vec![vec![0.0; width]; height + 1];
        let mut u_velocity_prev = vec![vec![0.0; height]; width + 1];
        let mut v_velocity_prev = vec![vec![0.0; width]; height + 1];

        Self {
            width,
            height,
            cell_size,
            min_bounds,
            max_bounds,
            cells,
            u_velocity,
            v_velocity,
            u_velocity_prev,
            v_velocity_prev,
        }
    }

    /// Get cell indices from world position
    pub fn world_to_grid(&self, position: Vec2) -> (isize, isize) {
        let local_pos = position - self.min_bounds;
        let i = (local_pos.x / self.cell_size).floor() as isize;
        let j = (local_pos.y / self.cell_size).floor() as isize;
        (i, j)
    }

    /// Get world position from cell indices
    pub fn grid_to_world(&self, i: usize, j: usize) -> Vec2 {
        self.min_bounds + Vec2::new(
            (i as f64 + 0.5) * self.cell_size,
            (j as f64 + 0.5) * self.cell_size,
        )
    }

    /// Check if indices are valid
    pub fn is_valid_cell(&self, i: isize, j: isize) -> bool {
        i >= 0 && i < self.width as isize && j >= 0 && j < self.height as isize
    }

    /// Get velocity at a world position using bilinear interpolation
    pub fn get_velocity_at_position(&self, position: Vec2) -> Vec2 {
        let (i, j) = self.world_to_grid(position);

        if !self.is_valid_cell(i, j) {
            return Vec2::zeros();
        }

        let i = i as usize;
        let j = j as usize;

        // Get velocities from staggered grid
        let u_left = if i > 0 { self.u_velocity[i][j] } else { 0.0 };
        let u_right = if i < self.width { self.u_velocity[i + 1][j] } else { 0.0 };
        let v_bottom = if j > 0 { self.v_velocity[i][j] } else { 0.0 };
        let v_top = if j < self.height { self.v_velocity[i][j + 1] } else { 0.0 };

        // Bilinear interpolation
        let local_x = (position.x - self.min_bounds.x) / self.cell_size - i as f64;
        let local_y = (position.y - self.min_bounds.y) / self.cell_size - j as f64;

        let u = u_left * (1.0 - local_x) + u_right * local_x;
        let v = v_bottom * (1.0 - local_y) + v_top * local_y;

        Vec2::new(u, v)
    }

    /// Set velocity at a grid location
    pub fn set_velocity_at_grid(&mut self, i: usize, j: usize, velocity: Vec2) {
        if i < self.u_velocity.len() && j < self.u_velocity[i].len() {
            self.u_velocity[i][j] = velocity.x;
        }
        if i < self.v_velocity.len() && j < self.v_velocity[i].len() {
            self.v_velocity[i][j] = velocity.y;
        }
    }

    /// Add fluid to a region
    pub fn add_fluid_region(&mut self, min_pos: Vec2, max_pos: Vec2, density: f64) {
        let (i_min, j_min) = self.world_to_grid(min_pos);
        let (i_max, j_max) = self.world_to_grid(max_pos);

        for i in i_min.max(0)..=(i_max.min(self.width as isize - 1)) {
            for j in j_min.max(0)..=(j_max.min(self.height as isize - 1)) {
                let i = i as usize;
                let j = j as usize;

                self.cells[i][j].density = density;
                self.cells[i][j].cell_type = CellType::Fluid;
            }
        }
    }

    /// Set solid boundaries
    pub fn set_solid_boundary(&mut self, min_pos: Vec2, max_pos: Vec2) {
        let (i_min, j_min) = self.world_to_grid(min_pos);
        let (i_max, j_max) = self.world_to_grid(max_pos);

        for i in i_min.max(0)..=(i_max.min(self.width as isize - 1)) {
            for j in j_min.max(0)..=(j_max.min(self.height as isize - 1)) {
                let i = i as usize;
                let j = j as usize;

                self.cells[i][j].cell_type = CellType::Solid;
            }
        }
    }

    /// Compute divergence of velocity field
    pub fn compute_divergence(&mut self) {
        for i in 0..self.width {
            for j in 0..self.height {
                if matches!(self.cells[i][j].cell_type, CellType::Solid) {
                    self.cells[i][j].divergence = 0.0;
                    continue;
                }

                let u_right = if i + 1 < self.u_velocity.len() { self.u_velocity[i + 1][j] } else { 0.0 };
                let u_left = if i > 0 { self.u_velocity[i][j] } else { 0.0 };
                let v_top = if j + 1 < self.v_velocity[i].len() { self.v_velocity[i][j + 1] } else { 0.0 };
                let v_bottom = if j > 0 { self.v_velocity[i][j] } else { 0.0 };

                let divergence = (u_right - u_left + v_top - v_bottom) / self.cell_size;
                self.cells[i][j].divergence = divergence;
            }
        }
    }

    /// Solve pressure using Jacobi iteration
    pub fn solve_pressure(&mut self, max_iterations: usize, tolerance: f64) {
        let mut residual = vec![vec![0.0; self.height]; self.width];

        for _ in 0..max_iterations {
            let mut max_residual = 0.0;

            for i in 0..self.width {
                for j in 0..self.height {
                    if matches!(self.cells[i][j].cell_type, CellType::Solid) {
                        continue;
                    }

                    // Get neighboring pressures
                    let p_left = if i > 0 { self.cells[i - 1][j].pressure } else { self.cells[i][j].pressure };
                    let p_right = if i + 1 < self.width { self.cells[i + 1][j].pressure } else { self.cells[i][j].pressure };
                    let p_bottom = if j > 0 { self.cells[i][j - 1].pressure } else { self.cells[i][j].pressure };
                    let p_top = if j + 1 < self.height { self.cells[i][j + 1].pressure } else { self.cells[i][j].pressure };

                    // Jacobi iteration for Poisson equation: ∇²p = -ρ * divergence
                    let new_pressure = (p_left + p_right + p_bottom + p_top - self.cells[i][j].divergence * self.cell_size * self.cell_size) / 4.0;

                    residual[i][j] = (new_pressure - self.cells[i][j].pressure).abs();
                    self.cells[i][j].pressure = new_pressure;

                    max_residual = max_residual.max(residual[i][j]);
                }
            }

            if max_residual < tolerance {
                break;
            }
        }
    }

    /// Apply pressure gradient to velocity field
    pub fn apply_pressure_gradient(&mut self, dt: f64) {
        for i in 0..self.width {
            for j in 0..self.height {
                if matches!(self.cells[i][j].cell_type, CellType::Solid) {
                    continue;
                }

                let p_center = self.cells[i][j].pressure;
                let p_left = if i > 0 { self.cells[i - 1][j].pressure } else { p_center };
                let p_right = if i + 1 < self.width { self.cells[i + 1][j].pressure } else { p_center };
                let p_bottom = if j > 0 { self.cells[i][j - 1].pressure } else { p_center };
                let p_top = if j + 1 < self.height { self.cells[i][j + 1].pressure } else { p_center };

                // Apply pressure gradient: du/dt = -∇p/ρ
                let grad_p_x = (p_right - p_left) / (2.0 * self.cell_size);
                let grad_p_y = (p_top - p_bottom) / (2.0 * self.cell_size);

                if i < self.u_velocity.len() && j < self.u_velocity[i].len() {
                    self.u_velocity[i][j] -= grad_p_x * dt / self.cells[i][j].density;
                }
                if i < self.v_velocity.len() && j < self.v_velocity[i].len() {
                    self.v_velocity[i][j] -= grad_p_y * dt / self.cells[i][j].density;
                }
            }
        }
    }

    /// Advect velocity field using semi-Lagrangian method
    pub fn advect_velocity(&mut self, dt: f64) {
        // Store current velocities
        for i in 0..self.u_velocity.len() {
            for j in 0..self.u_velocity[i].len() {
                self.u_velocity_prev[i][j] = self.u_velocity[i][j];
            }
        }
        for i in 0..self.v_velocity.len() {
            for j in 0..self.v_velocity[i].len() {
                self.v_velocity_prev[i][j] = self.v_velocity[i][j];
            }
        }

        // Advect u velocities
        for i in 0..self.u_velocity.len() {
            for j in 0..self.u_velocity[i].len() {
                // Position of u velocity component
                let pos_x = self.min_bounds.x + i as f64 * self.cell_size;
                let pos_y = self.min_bounds.y + (j as f64 + 0.5) * self.cell_size;
                let position = Vec2::new(pos_x, pos_y);

                // Get velocity at this position
                let velocity = self.get_velocity_at_position(position);

                // Trace back to find source position
                let source_pos = position - velocity * dt;

                // Interpolate velocity from previous time step
                let source_velocity = self.get_velocity_at_position_prev(source_pos);

                self.u_velocity[i][j] = source_velocity.x;
            }
        }

        // Advect v velocities
        for i in 0..self.v_velocity.len() {
            for j in 0..self.v_velocity[i].len() {
                // Position of v velocity component
                let pos_x = self.min_bounds.x + (i as f64 + 0.5) * self.cell_size;
                let pos_y = self.min_bounds.y + j as f64 * self.cell_size;
                let position = Vec2::new(pos_x, pos_y);

                // Get velocity at this position
                let velocity = self.get_velocity_at_position(position);

                // Trace back to find source position
                let source_pos = position - velocity * dt;

                // Interpolate velocity from previous time step
                let source_velocity = self.get_velocity_at_position_prev(source_pos);

                self.v_velocity[i][j] = source_velocity.y;
            }
        }
    }

    /// Get velocity at position from previous time step
    fn get_velocity_at_position_prev(&self, position: Vec2) -> Vec2 {
        let (i, j) = self.world_to_grid(position);

        if !self.is_valid_cell(i, j) {
            return Vec2::zeros();
        }

        let i = i as usize;
        let j = j as usize;

        // Get velocities from previous time step
        let u_left = if i > 0 && j < self.u_velocity_prev[i].len() { self.u_velocity_prev[i][j] } else { 0.0 };
        let u_right = if i + 1 < self.u_velocity_prev.len() && j < self.u_velocity_prev[i + 1].len() { self.u_velocity_prev[i + 1][j] } else { 0.0 };
        let v_bottom = if j > 0 && i < self.v_velocity_prev[i].len() { self.v_velocity_prev[i][j] } else { 0.0 };
        let v_top = if j + 1 < self.v_velocity_prev[i].len() { self.v_velocity_prev[i][j + 1] } else { 0.0 };

        // Bilinear interpolation
        let local_x = (position.x - self.min_bounds.x) / self.cell_size - i as f64;
        let local_y = (position.y - self.min_bounds.y) / self.cell_size - j as f64;

        let u = u_left * (1.0 - local_x) + u_right * local_x;
        let v = v_bottom * (1.0 - local_y) + v_top * local_y;

        Vec2::new(u, v)
    }

    /// Apply boundary conditions
    pub fn apply_boundary_conditions(&mut self) {
        // Solid boundaries - set velocity to zero
        for i in 0..self.width {
            for j in 0..self.height {
                if matches!(self.cells[i][j].cell_type, CellType::Solid) {
                    // Set adjacent velocities to zero
                    if i < self.u_velocity.len() && j < self.u_velocity[i].len() {
                        self.u_velocity[i][j] = 0.0;
                    }
                    if i + 1 < self.u_velocity.len() && j < self.u_velocity[i + 1].len() {
                        self.u_velocity[i + 1][j] = 0.0;
                    }
                    if i < self.v_velocity.len() && j < self.v_velocity[i].len() {
                        self.v_velocity[i][j] = 0.0;
                    }
                    if i < self.v_velocity.len() && j + 1 < self.v_velocity[i].len() {
                        self.v_velocity[i][j + 1] = 0.0;
                    }
                }
            }
        }
    }

    /// Add external forces (like gravity)
    pub fn add_external_forces(&mut self, force: Vec2, dt: f64) {
        for i in 0..self.u_velocity.len() {
            for j in 0..self.u_velocity[i].len() {
                self.u_velocity[i][j] += force.x * dt;
            }
        }
        for i in 0..self.v_velocity.len() {
            for j in 0..self.v_velocity[i].len() {
                self.v_velocity[i][j] += force.y * dt;
            }
        }
    }
}

/// MAC (Marker and Cell) fluid solver
pub struct MACFluidSolver {
    /// Grid for fluid simulation
    pub grid: MACGrid,

    /// Time step
    pub time_step: f64,

    /// Gravity force
    pub gravity: Vec2,

    /// Fluid density
    pub fluid_density: f64,

    /// Viscosity
    pub viscosity: f64,

    /// Maximum iterations for pressure solve
    pub max_pressure_iterations: usize,

    /// Pressure solver tolerance
    pub pressure_tolerance: f64,

    /// Turbulence manager
    pub turbulence_manager: Option<TurbulenceManager>,
}

impl MACFluidSolver {
    /// Create a new MAC fluid solver
    pub fn new(grid: MACGrid) -> Self {
        Self {
            grid,
            time_step: 1.0 / 60.0,
            gravity: Vec2::new(0.0, -9.81),
            fluid_density: 1000.0,
            viscosity: 0.001, // Water viscosity
            max_pressure_iterations: 100,
            pressure_tolerance: 1e-6,
            turbulence_manager: None,
        }
    }

    /// Update the fluid simulation
    pub fn update(&mut self) {
        // 1. Apply external forces
        self.grid.add_external_forces(self.gravity, self.time_step);

        // 2. Apply viscosity (simplified)
        self.apply_viscosity();

        // 3. Advect velocity field
        self.grid.advect_velocity(self.time_step);

        // 4. Apply boundary conditions
        self.grid.apply_boundary_conditions();

        // 5. Compute divergence
        self.grid.compute_divergence();

        // 6. Solve pressure
        self.grid.solve_pressure(self.max_pressure_iterations, self.pressure_tolerance);

        // 7. Apply pressure gradient
        self.grid.apply_pressure_gradient(self.time_step);

        // 8. Apply boundary conditions again
        self.grid.apply_boundary_conditions();
    }

    /// Apply viscosity to velocity field
    fn apply_viscosity(&mut self) {
        // Simplified viscosity implementation
        // In a full implementation, this would solve the diffusion equation
        let viscosity_factor = self.viscosity * self.time_step / (self.grid.cell_size * self.grid.cell_size);

        if viscosity_factor > 0.0 {
            for i in 0..self.grid.u_velocity.len() {
                for j in 0..self.grid.u_velocity[i].len() {
                    self.grid.u_velocity[i][j] *= (1.0 - viscosity_factor).max(0.0);
                }
            }
            for i in 0..self.grid.v_velocity.len() {
                for j in 0..self.grid.v_velocity[i].len() {
                    self.grid.v_velocity[i][j] *= (1.0 - viscosity_factor).max(0.0);
                }
            }
        }
    }

    /// Add fluid source
    pub fn add_fluid_source(&mut self, position: Vec2, size: Vec2, density: f64) {
        self.grid.add_fluid_region(position, position + size, density);
    }

    /// Set solid boundary
    pub fn set_solid_boundary(&mut self, position: Vec2, size: Vec2) {
        self.grid.set_solid_boundary(position, position + size);
    }

    /// Get velocity at position
    pub fn get_velocity_at(&self, position: Vec2) -> Vec2 {
        self.grid.get_velocity_at_position(position)
    }

    /// Get pressure at grid cell
    pub fn get_pressure_at(&self, i: usize, j: usize) -> f64 {
        if i < self.grid.cells.len() && j < self.grid.cells[i].len() {
            self.grid.cells[i][j].pressure
        } else {
            0.0
        }
    }

    /// Get density at grid cell
    pub fn get_density_at(&self, i: usize, j: usize) -> f64 {
        if i < self.grid.cells.len() && j < self.grid.cells[i].len() {
            self.grid.cells[i][j].density
        } else {
            0.0
        }
    }
}

/// Multiphase fluid types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FluidPhase {
    /// Primary fluid (e.g., water)
    Primary,
    /// Secondary fluid (e.g., oil)
    Secondary,
    /// Gas phase (e.g., air)
    Gas,
    /// Solid particles in fluid
    Solid,
}

/// Multiphase fluid properties
#[derive(Debug, Clone)]
pub struct MultiphaseProperties {
    /// Phase type
    pub phase_type: FluidPhase,
    /// Density of this phase
    pub density: f64,
    /// Viscosity of this phase
    pub viscosity: f64,
    /// Surface tension with other phases
    pub surface_tension: f64,
    /// Color for visualization
    pub color: [f32; 3],
}

/// Volume of fluid (VOF) method for interface tracking
#[derive(Debug, Clone)]
pub struct VOFCell {
    /// Volume fraction of primary phase (0.0 to 1.0)
    pub volume_fraction: f64,
    /// Interface normal vector
    pub normal: Vec2,
    /// Interface curvature
    pub curvature: f64,
    /// Phase type in this cell
    pub phase: FluidPhase,
}

/// Multiphase fluid solver using VOF method
pub struct MultiphaseFluidSolver {
    /// MAC grid for velocity field
    pub grid: MACGrid,
    /// VOF cells for interface tracking
    pub vof_cells: Vec<Vec<VOFCell>>,
    /// Phase properties
    pub phase_properties: std::collections::HashMap<FluidPhase, MultiphaseProperties>,

    /// Time step
    pub time_step: f64,
    /// Gravity
    pub gravity: Vec2,
    /// Surface tension coefficient
    pub surface_tension: f64,
}

impl MultiphaseFluidSolver {
    /// Create a new multiphase fluid solver
    pub fn new(grid: MACGrid) -> Self {
        let mut vof_cells = vec![vec![VOFCell::new(); grid.height]; grid.width];

        let mut phase_properties = std::collections::HashMap::new();

        // Default phase properties
        phase_properties.insert(FluidPhase::Primary, MultiphaseProperties {
            phase_type: FluidPhase::Primary,
            density: 1000.0,    // Water
            viscosity: 0.001,   // Water viscosity
            surface_tension: 0.072,
            color: [0.0, 0.5, 1.0], // Blue
        });

        phase_properties.insert(FluidPhase::Secondary, MultiphaseProperties {
            phase_type: FluidPhase::Secondary,
            density: 800.0,     // Oil
            viscosity: 0.05,    // Oil viscosity
            surface_tension: 0.03,
            color: [1.0, 0.5, 0.0], // Orange
        });

        phase_properties.insert(FluidPhase::Gas, MultiphaseProperties {
            phase_type: FluidPhase::Gas,
            density: 1.2,       // Air
            viscosity: 1.8e-5,  // Air viscosity
            surface_tension: 0.0,
            color: [0.8, 0.8, 0.8], // Light gray
        });

        Self {
            grid,
            vof_cells,
            phase_properties,
            time_step: 1.0 / 60.0,
            gravity: Vec2::new(0.0, -9.81),
            surface_tension: 0.072,
        }
    }

    /// Update the multiphase fluid simulation
    pub fn update(&mut self) {
        // 1. Advect volume fractions
        self.advect_volume_fractions();

        // 2. Reconstruct interface
        self.reconstruct_interface();

        // 3. Apply surface tension forces
        self.apply_surface_tension();

        // 4. Solve momentum equation
        self.solve_momentum();

        // 5. Apply boundary conditions
        self.apply_boundary_conditions();
    }

    /// Advect volume fractions using velocity field
    fn advect_volume_fractions(&mut self) {
        let mut new_vof_cells = self.vof_cells.clone();

        for i in 1..self.grid.width - 1 {
            for j in 1..self.grid.height - 1 {
                // Get velocity at cell center
                let velocity = self.grid.get_velocity_at_position(
                    Vec2::new(
                        self.grid.min_bounds.x + (i as f64 + 0.5) * self.grid.cell_size,
                        self.grid.min_bounds.y + (j as f64 + 0.5) * self.grid.cell_size,
                    )
                );

                // Trace back to find source position
                let source_pos = Vec2::new(
                    self.grid.min_bounds.x + (i as f64 + 0.5) * self.grid.cell_size,
                    self.grid.min_bounds.y + (j as f64 + 0.5) * self.grid.cell_size,
                ) - velocity * self.time_step;

                // Interpolate volume fraction from source position
                let source_i = ((source_pos.x - self.grid.min_bounds.x) / self.grid.cell_size) as usize;
                let source_j = ((source_pos.y - self.grid.min_bounds.y) / self.grid.cell_size) as usize;

                if source_i < self.grid.width && source_j < self.grid.height {
                    new_vof_cells[i][j].volume_fraction = self.vof_cells[source_i][source_j].volume_fraction;
                }
            }
        }

        self.vof_cells = new_vof_cells;
    }

    /// Reconstruct interface using PLIC (Piecewise Linear Interface Calculation)
    fn reconstruct_interface(&mut self) {
        for i in 0..self.grid.width {
            for j in 0..self.grid.height {
                let cell = &mut self.vof_cells[i][j];

                if cell.volume_fraction > 0.0 && cell.volume_fraction < 1.0 {
                    // Interface cell - reconstruct interface
                    self.reconstruct_interface_cell(i, j);
                } else if cell.volume_fraction >= 1.0 {
                    cell.phase = FluidPhase::Primary;
                } else {
                    cell.phase = FluidPhase::Gas;
                }
            }
        }
    }

    /// Reconstruct interface for a single cell
    fn reconstruct_interface_cell(&mut self, i: usize, j: usize) {
        // Simple normal calculation from neighboring cells
        let mut normal = Vec2::zeros();

        if i > 0 && i < self.grid.width - 1 {
            normal.x = self.vof_cells[i + 1][j].volume_fraction - self.vof_cells[i - 1][j].volume_fraction;
        }
        if j > 0 && j < self.grid.height - 1 {
            normal.y = self.vof_cells[i][j + 1].volume_fraction - self.vof_cells[i][j - 1].volume_fraction;
        }

        let magnitude = normal.magnitude();
        if magnitude > 1e-10 {
            normal = normal / magnitude;
        }

        self.vof_cells[i][j].normal = normal;

        // Simple curvature calculation (second derivative)
        let mut curvature = 0.0;
        if i > 1 && i < self.grid.width - 2 {
            let d2f_dx2 = self.vof_cells[i + 1][j].volume_fraction
                        - 2.0 * self.vof_cells[i][j].volume_fraction
                        + self.vof_cells[i - 1][j].volume_fraction;
            curvature += d2f_dx2;
        }
        if j > 1 && j < self.grid.height - 2 {
            let d2f_dy2 = self.vof_cells[i][j + 1].volume_fraction
                        - 2.0 * self.vof_cells[i][j].volume_fraction
                        + self.vof_cells[i][j - 1].volume_fraction;
            curvature += d2f_dy2;
        }

        self.vof_cells[i][j].curvature = curvature / (self.grid.cell_size * self.grid.cell_size);
    }

    /// Apply surface tension forces
    fn apply_surface_tension(&mut self) {
        for i in 0..self.grid.width {
            for j in 0..self.grid.height {
                let cell = &self.vof_cells[i][j];

                if cell.volume_fraction > 0.0 && cell.volume_fraction < 1.0 {
                    // Calculate surface tension force: F = σ * κ * ∇C
                    let surface_tension_force = self.surface_tension * cell.curvature * cell.normal;

                    // Apply force to velocity field
                    let cell_center = Vec2::new(
                        self.grid.min_bounds.x + (i as f64 + 0.5) * self.grid.cell_size,
                        self.grid.min_bounds.y + (j as f64 + 0.5) * self.grid.cell_size,
                    );

                    // Convert force to velocity change
                    let velocity_change = surface_tension_force * self.time_step;

                    self.grid.set_velocity_at_grid(i, j, self.grid.get_velocity_at_position(cell_center) + velocity_change);
                }
            }
        }
    }

    /// Solve momentum equation for multiphase flow
    fn solve_momentum(&mut self) {
        // Apply gravity
        self.grid.add_external_forces(self.gravity, self.time_step);

        // Apply viscosity (simplified)
        self.apply_multiphase_viscosity();

        // Advect velocity field
        self.grid.advect_velocity(self.time_step);

        // Compute divergence
        self.grid.compute_divergence();

        // Solve pressure
        self.grid.solve_pressure(50, 1e-6);

        // Apply pressure gradient
        self.grid.apply_pressure_gradient(self.time_step);
    }

    /// Apply viscosity for multiphase flow
    fn apply_multiphase_viscosity(&mut self) {
        for i in 0..self.grid.u_velocity.len() {
            for j in 0..self.grid.u_velocity[i].len() {
                // Get phase at this location
                let grid_i = if i > 0 { i - 1 } else { 0 };
                let grid_j = j;

                if grid_i < self.vof_cells.len() && grid_j < self.vof_cells[grid_i].len() {
                    let phase = self.vof_cells[grid_i][grid_j].phase;

                    if let Some(properties) = self.phase_properties.get(&phase) {
                        // Apply viscosity damping
                        let viscosity_factor = properties.viscosity * self.time_step / (self.grid.cell_size * self.grid.cell_size);
                        self.grid.u_velocity[i][j] *= (1.0 - viscosity_factor).max(0.0);
                    }
                }
            }
        }

        for i in 0..self.grid.v_velocity.len() {
            for j in 0..self.grid.v_velocity[i].len() {
                // Get phase at this location
                let grid_i = i;
                let grid_j = if j > 0 { j - 1 } else { 0 };

                if grid_i < self.vof_cells.len() && grid_j < self.vof_cells[grid_i].len() {
                    let phase = self.vof_cells[grid_i][grid_j].phase;

                    if let Some(properties) = self.phase_properties.get(&phase) {
                        // Apply viscosity damping
                        let viscosity_factor = properties.viscosity * self.time_step / (self.grid.cell_size * self.grid.cell_size);
                        self.grid.v_velocity[i][j] *= (1.0 - viscosity_factor).max(0.0);
                    }
                }
            }
        }
    }

    /// Apply boundary conditions
    fn apply_boundary_conditions(&mut self) {
        self.grid.apply_boundary_conditions();
    }

    /// Add fluid region with specific phase
    pub fn add_fluid_region(&mut self, min_pos: Vec2, max_pos: Vec2, phase: FluidPhase, volume_fraction: f64) {
        let (i_min, j_min) = self.grid.world_to_grid(min_pos);
        let (i_max, j_max) = self.grid.world_to_grid(max_pos);

        for i in i_min.max(0)..=(i_max.min(self.grid.width as isize - 1)) {
            for j in j_min.max(0)..=(j_max.min(self.grid.height as isize - 1)) {
                let i = i as usize;
                let j = j as usize;

                self.vof_cells[i][j].volume_fraction = volume_fraction;
                self.vof_cells[i][j].phase = phase;

                // Set density based on phase
                if let Some(properties) = self.phase_properties.get(&phase) {
                    self.grid.cells[i][j].density = properties.density;
                    self.grid.cells[i][j].cell_type = CellType::Fluid;
                }
            }
        }
    }

    /// Get volume fraction at grid location
    pub fn get_volume_fraction(&self, i: usize, j: usize) -> f64 {
        if i < self.vof_cells.len() && j < self.vof_cells[i].len() {
            self.vof_cells[i][j].volume_fraction
        } else {
            0.0
        }
    }

    /// Get phase at grid location
    pub fn get_phase(&self, i: usize, j: usize) -> FluidPhase {
        if i < self.vof_cells.len() && j < self.vof_cells[i].len() {
            self.vof_cells[i][j].phase
        } else {
            FluidPhase::Gas
        }
    }

    /// Set phase properties
    pub fn set_phase_properties(&mut self, phase: FluidPhase, properties: MultiphaseProperties) {
        self.phase_properties.insert(phase, properties);
    }
}

impl VOFCell {
    /// Create a new VOF cell
    pub fn new() -> Self {
        Self {
            volume_fraction: 0.0,
            normal: Vec2::zeros(),
            curvature: 0.0,
            phase: FluidPhase::Gas,
        }
    }
}

/// Turbulence model types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TurbulenceModel {
    /// No turbulence model (laminar flow)
    None,
    /// k-epsilon turbulence model
    KEpsilon,
    /// k-omega turbulence model
    KOmega,
    /// Large Eddy Simulation (LES)
    LES,
    /// Reynolds Stress Model (RSM)
    RSM,
}

/// Turbulence variables for k-epsilon model
#[derive(Debug, Clone)]
pub struct TurbulenceKEpsilon {
    /// Turbulent kinetic energy (k)
    pub k: Vec<Vec<f64>>,
    /// Turbulent dissipation rate (epsilon)
    pub epsilon: Vec<Vec<f64>>,
    /// Turbulent viscosity
    pub nut: Vec<Vec<f64>>,
}

/// Turbulence variables for k-omega model
#[derive(Debug, Clone)]
pub struct TurbulenceKOmega {
    /// Turbulent kinetic energy (k)
    pub k: Vec<Vec<f64>>,
    /// Specific dissipation rate (omega)
    pub omega: Vec<Vec<f64>>,
    /// Turbulent viscosity
    pub nut: Vec<Vec<f64>>,
}

/// LES turbulence model variables
#[derive(Debug, Clone)]
pub struct TurbulenceLES {
    /// Subgrid-scale stress tensor components
    pub tau_xx: Vec<Vec<f64>>,
    pub tau_xy: Vec<Vec<f64>>,
    pub tau_yy: Vec<Vec<f64>>,
    /// Smagorinsky constant
    pub cs: f64,
}

/// Turbulence model manager
pub struct TurbulenceManager {
    model_type: TurbulenceModel,
    k_epsilon_model: Option<TurbulenceKEpsilon>,
    k_omega_model: Option<TurbulenceKOmega>,
    les_model: Option<TurbulenceLES>,

    /// Model constants
    c_mu: f64,        // k-epsilon constant
    c1_epsilon: f64,  // k-epsilon constant
    c2_epsilon: f64,  // k-epsilon constant
    sigma_k: f64,     // k-epsilon constant
    sigma_epsilon: f64, // k-epsilon constant

    beta_star: f64,   // k-omega constant
    beta: f64,        // k-omega constant
    gamma: f64,       // k-omega constant
    sigma: f64,       // k-omega constant
    sigma_star: f64,  // k-omega constant
}

impl TurbulenceManager {
    /// Create a new turbulence manager
    pub fn new(model_type: TurbulenceModel, grid_width: usize, grid_height: usize) -> Self {
        let mut manager = Self {
            model_type,
            k_epsilon_model: None,
            k_omega_model: None,
            les_model: None,

            // Standard k-epsilon constants
            c_mu: 0.09,
            c1_epsilon: 1.44,
            c2_epsilon: 1.92,
            sigma_k: 1.0,
            sigma_epsilon: 1.3,

            // Standard k-omega constants
            beta_star: 0.09,
            beta: 0.075,
            gamma: 0.55,
            sigma: 0.5,
            sigma_star: 0.6,
        };

        match model_type {
            TurbulenceModel::KEpsilon => {
                manager.initialize_k_epsilon(grid_width, grid_height);
            }
            TurbulenceModel::KOmega => {
                manager.initialize_k_omega(grid_width, grid_height);
            }
            TurbulenceModel::LES => {
                manager.initialize_les(grid_width, grid_height);
            }
            TurbulenceModel::RSM => {
                // RSM would require more complex initialization
            }
            TurbulenceModel::None => {}
        }

        manager
    }

    /// Initialize k-epsilon model
    fn initialize_k_epsilon(&mut self, width: usize, height: usize) {
        let mut k = vec![vec![0.0; height]; width];
        let mut epsilon = vec![vec![0.0; height]; width];
        let mut nut = vec![vec![0.0; height]; width];

        // Initialize with small values to avoid division by zero
        for i in 0..width {
            for j in 0..height {
                k[i][j] = 1e-6;      // Small initial turbulent kinetic energy
                epsilon[i][j] = 1e-8; // Small initial dissipation rate
                nut[i][j] = 0.0;      // Initial turbulent viscosity
            }
        }

        self.k_epsilon_model = Some(TurbulenceKEpsilon { k, epsilon, nut });
    }

    /// Initialize k-omega model
    fn initialize_k_omega(&mut self, width: usize, height: usize) {
        let mut k = vec![vec![0.0; height]; width];
        let mut omega = vec![vec![0.0; height]; width];
        let mut nut = vec![vec![0.0; height]; width];

        // Initialize with small values
        for i in 0..width {
            for j in 0..height {
                k[i][j] = 1e-6;      // Small initial turbulent kinetic energy
                omega[i][j] = 1e-4;   // Small initial specific dissipation rate
                nut[i][j] = 0.0;      // Initial turbulent viscosity
            }
        }

        self.k_omega_model = Some(TurbulenceKOmega { k, omega, nut });
    }

    /// Initialize LES model
    fn initialize_les(&mut self, width: usize, height: usize) {
        let tau_xx = vec![vec![0.0; height]; width];
        let tau_xy = vec![vec![0.0; height]; width];
        let tau_yy = vec![vec![0.0; height]; width];

        self.les_model = Some(TurbulenceLES {
            tau_xx,
            tau_xy,
            tau_yy,
            cs: 0.1, // Smagorinsky constant
        });
    }

    /// Update turbulence model
    pub fn update(&mut self, mac_grid: &mut MACGrid, dt: f64) {
        match self.model_type {
            TurbulenceModel::KEpsilon => {
                if let Some(ref mut model) = self.k_epsilon_model {
                    self.update_k_epsilon(model, mac_grid, dt);
                }
            }
            TurbulenceModel::KOmega => {
                if let Some(ref mut model) = self.k_omega_model {
                    self.update_k_omega(model, mac_grid, dt);
                }
            }
            TurbulenceModel::LES => {
                if let Some(ref mut model) = self.les_model {
                    self.update_les(model, mac_grid, dt);
                }
            }
            TurbulenceModel::RSM => {
                // RSM implementation would be more complex
            }
            TurbulenceModel::None => {}
        }
    }

    /// Update k-epsilon turbulence model
    fn update_k_epsilon(&self, model: &mut TurbulenceKEpsilon, mac_grid: &MACGrid, dt: f64) {
        let dx = mac_grid.cell_size;

        for i in 1..mac_grid.width - 1 {
            for j in 1..mac_grid.height - 1 {
                // Calculate strain rate magnitude
                let u_right = mac_grid.u_velocity[i + 1][j];
                let u_left = mac_grid.u_velocity[i][j];
                let v_top = mac_grid.v_velocity[i][j + 1];
                let v_bottom = mac_grid.v_velocity[i][j];

                let du_dx = (u_right - u_left) / dx;
                let dv_dy = (v_top - v_bottom) / dx;
                let du_dy = (mac_grid.u_velocity[i][j + 1] - mac_grid.u_velocity[i][j - 1]) / (2.0 * dx);
                let dv_dx = (mac_grid.v_velocity[i + 1][j] - mac_grid.v_velocity[i - 1][j]) / (2.0 * dx);

                let s_ij_s_ij = du_dx * du_dx + dv_dy * dv_dy + 0.5 * (du_dy + dv_dx) * (du_dy + dv_dx);
                let strain_rate = (2.0 * s_ij_s_ij).sqrt();

                // Production term
                let nut = model.nut[i][j];
                let p_k = nut * strain_rate * strain_rate;

                // Turbulent viscosity
                let k = model.k[i][j].max(1e-10);
                let epsilon = model.epsilon[i][j].max(1e-10);
                model.nut[i][j] = self.c_mu * k * k / epsilon;

                // Update k equation
                let dk_dt = p_k - epsilon;
                model.k[i][j] += dk_dt * dt;

                // Update epsilon equation
                let d_epsilon_dt = (self.c1_epsilon * p_k - self.c2_epsilon * epsilon) * epsilon / k;
                model.epsilon[i][j] += d_epsilon_dt * dt;

                // Ensure positive values
                model.k[i][j] = model.k[i][j].max(1e-10);
                model.epsilon[i][j] = model.epsilon[i][j].max(1e-10);
            }
        }
    }

    /// Update k-omega turbulence model
    fn update_k_omega(&self, model: &mut TurbulenceKOmega, mac_grid: &MACGrid, dt: f64) {
        let dx = mac_grid.cell_size;

        for i in 1..mac_grid.width - 1 {
            for j in 1..mac_grid.height - 1 {
                // Calculate strain rate magnitude
                let u_right = mac_grid.u_velocity[i + 1][j];
                let u_left = mac_grid.u_velocity[i][j];
                let v_top = mac_grid.v_velocity[i][j + 1];
                let v_bottom = mac_grid.v_velocity[i][j];

                let du_dx = (u_right - u_left) / dx;
                let dv_dy = (v_top - v_bottom) / dx;
                let du_dy = (mac_grid.u_velocity[i][j + 1] - mac_grid.u_velocity[i][j - 1]) / (2.0 * dx);
                let dv_dx = (mac_grid.v_velocity[i + 1][j] - mac_grid.v_velocity[i - 1][j]) / (2.0 * dx);

                let s_ij_s_ij = du_dx * du_dx + dv_dy * dv_dy + 0.5 * (du_dy + dv_dx) * (du_dy + dv_dx);
                let strain_rate = (2.0 * s_ij_s_ij).sqrt();

                // Production term
                let nut = model.nut[i][j];
                let p_k = nut * strain_rate * strain_rate;

                // Turbulent viscosity
                let k = model.k[i][j].max(1e-10);
                let omega = model.omega[i][j].max(1e-10);
                model.nut[i][j] = k / omega;

                // Update k equation
                let dk_dt = p_k - self.beta_star * k * omega;
                model.k[i][j] += dk_dt * dt;

                // Update omega equation
                let d_omega_dt = (self.gamma * p_k / nut - self.beta * omega * omega) * omega / k;
                model.omega[i][j] += d_omega_dt * dt;

                // Ensure positive values
                model.k[i][j] = model.k[i][j].max(1e-10);
                model.omega[i][j] = model.omega[i][j].max(1e-10);
            }
        }
    }

    /// Update LES turbulence model
    fn update_les(&self, model: &mut TurbulenceLES, mac_grid: &MACGrid, dt: f64) {
        let dx = mac_grid.cell_size;

        for i in 1..mac_grid.width - 1 {
            for j in 1..mac_grid.height - 1 {
                // Calculate velocity gradients
                let du_dx = (mac_grid.u_velocity[i + 1][j] - mac_grid.u_velocity[i - 1][j]) / (2.0 * dx);
                let du_dy = (mac_grid.u_velocity[i][j + 1] - mac_grid.u_velocity[i][j - 1]) / (2.0 * dx);
                let dv_dx = (mac_grid.v_velocity[i + 1][j] - mac_grid.v_velocity[i - 1][j]) / (2.0 * dx);
                let dv_dy = (mac_grid.v_velocity[i][j + 1] - mac_grid.v_velocity[i][j - 1]) / (2.0 * dx);

                // Calculate strain rate tensor components
                let s_xx = du_dx;
                let s_xy = 0.5 * (du_dy + dv_dx);
                let s_yy = dv_dy;

                // Calculate |S| (magnitude of strain rate)
                let s_magnitude = (2.0 * (s_xx * s_xx + 2.0 * s_xy * s_xy + s_yy * s_yy)).sqrt();

                // Smagorinsky model: τ_ij = -2 * (C_s * Δ)^2 * |S| * S_ij
                let delta = dx; // Grid filter width
                let eddy_viscosity = (model.cs * delta).powi(2) * s_magnitude;

                // Subgrid-scale stress tensor
                model.tau_xx[i][j] = -2.0 * eddy_viscosity * s_xx;
                model.tau_xy[i][j] = -2.0 * eddy_viscosity * s_xy;
                model.tau_yy[i][j] = -2.0 * eddy_viscosity * s_yy;
            }
        }
    }

    /// Get turbulent viscosity at a grid location
    pub fn get_turbulent_viscosity(&self, i: usize, j: usize) -> f64 {
        match self.model_type {
            TurbulenceModel::KEpsilon => {
                if let Some(ref model) = self.k_epsilon_model {
                    if i < model.nut.len() && j < model.nut[i].len() {
                        return model.nut[i][j];
                    }
                }
            }
            TurbulenceModel::KOmega => {
                if let Some(ref model) = self.k_omega_model {
                    if i < model.nut.len() && j < model.nut[i].len() {
                        return model.nut[i][j];
                    }
                }
            }
            TurbulenceModel::LES => {
                if let Some(ref model) = self.les_model {
                    // For LES, we can return an effective viscosity based on the SGS stresses
                    if i < model.tau_xx.len() && j < model.tau_xx[i].len() {
                        // Simplified: return magnitude of SGS stress tensor
                        let tau_magnitude = (model.tau_xx[i][j].powi(2) +
                                           2.0 * model.tau_xy[i][j].powi(2) +
                                           model.tau_yy[i][j].powi(2)).sqrt();
                        return tau_magnitude * 0.1; // Scaling factor
                    }
                }
            }
            _ => {}
        }
        0.0
    }

    /// Get turbulent kinetic energy at a grid location
    pub fn get_turbulent_ke(&self, i: usize, j: usize) -> f64 {
        match self.model_type {
            TurbulenceModel::KEpsilon => {
                if let Some(ref model) = self.k_epsilon_model {
                    if i < model.k.len() && j < model.k[i].len() {
                        return model.k[i][j];
                    }
                }
            }
            TurbulenceModel::KOmega => {
                if let Some(ref model) = self.k_omega_model {
                    if i < model.k.len() && j < model.k[i].len() {
                        return model.k[i][j];
                    }
                }
            }
            _ => {}
        }
        0.0
    }

    /// Apply turbulence effects to the MAC grid
    pub fn apply_to_grid(&self, mac_grid: &mut MACGrid) {
        match self.model_type {
            TurbulenceModel::KEpsilon | TurbulenceModel::KOmega => {
                // Add turbulent viscosity to the grid
                for i in 0..mac_grid.width {
                    for j in 0..mac_grid.height {
                        let nut = self.get_turbulent_viscosity(i, j);
                        // In a full implementation, this would modify the viscosity used in the momentum equation
                        // For now, we just store it in the cell for reference
                        mac_grid.cells[i][j].temperature = nut; // Using temperature field as placeholder
                    }
                }
            }
            TurbulenceModel::LES => {
                // Apply SGS stresses to momentum equation
                if let Some(ref model) = self.les_model {
                    for i in 1..mac_grid.width - 1 {
                        for j in 1..mac_grid.height - 1 {
                            // Apply SGS stress divergence to velocity
                            let d_tau_xx_dx = (model.tau_xx[i + 1][j] - model.tau_xx[i - 1][j]) / (2.0 * mac_grid.cell_size);
                            let d_tau_xy_dy = (model.tau_xy[i][j + 1] - model.tau_xy[i][j - 1]) / (2.0 * mac_grid.cell_size);
                            let d_tau_xy_dx = (model.tau_xy[i + 1][j] - model.tau_xy[i - 1][j]) / (2.0 * mac_grid.cell_size);
                            let d_tau_yy_dy = (model.tau_yy[i][j + 1] - model.tau_yy[i][j - 1]) / (2.0 * mac_grid.cell_size);

                            // Apply to u-velocity
                            if i < mac_grid.u_velocity.len() && j < mac_grid.u_velocity[i].len() {
                                mac_grid.u_velocity[i][j] += (d_tau_xx_dx + d_tau_xy_dy) * 0.01; // Small scaling
                            }

                            // Apply to v-velocity
                            if i < mac_grid.v_velocity.len() && j < mac_grid.v_velocity[i].len() {
                                mac_grid.v_velocity[i][j] += (d_tau_xy_dx + d_tau_yy_dy) * 0.01; // Small scaling
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

    /// Create a new MAC-based fluid simulation with turbulence
    pub fn new_mac_with_turbulence(container: FluidContainer, grid_width: usize, grid_height: usize, cell_size: f64, turbulence_model: TurbulenceModel) -> Self {
        let grid = MACGrid::new(grid_width, grid_height, cell_size, container.min_bounds);
        let mac_solver = MACFluidSolver::new(grid);
        let turbulence_manager = TurbulenceManager::new(turbulence_model, grid_width, grid_height);

        Self {
            solver: SPHFluidSolver::new(),
            container,
            mac_solver: Some(mac_solver),
            turbulence_manager: Some(turbulence_manager),
            use_mac_method: true,
        }
    }

    /// Enable turbulence model
    pub fn enable_turbulence(&mut self, model_type: TurbulenceModel) {
        if let Some(ref mut mac_solver) = self.mac_solver {
            let grid_width = mac_solver.grid.width;
            let grid_height = mac_solver.grid.height;
            self.turbulence_manager = Some(TurbulenceManager::new(model_type, grid_width, grid_height));
        }
    }

    /// Disable turbulence
    pub fn disable_turbulence(&mut self) {
        self.turbulence_manager = None;
    }

    /// Get turbulence kinetic energy at grid location
    pub fn get_turbulent_ke(&self, i: usize, j: usize) -> f64 {
        if let Some(ref turbulence) = self.turbulence_manager {
            turbulence.get_turbulent_ke(i, j)
        } else {
            0.0
        }
    }

    /// Get turbulent viscosity at grid location
    pub fn get_turbulent_viscosity(&self, i: usize, j: usize) -> f64 {
        if let Some(ref turbulence) = self.turbulence_manager {
            turbulence.get_turbulent_viscosity(i, j)
        } else {
            0.0
        }
    }

    /// Update turbulence models
    fn update_turbulence(&mut self, dt: f64) {
        if let (Some(ref mut turbulence), Some(ref mut mac_solver)) = (&mut self.turbulence_manager, &mut self.mac_solver) {
            turbulence.update(&mut mac_solver.grid, dt);
            turbulence.apply_to_grid(&mut mac_solver.grid);
        }
    }

    /// Create a new MAC-based fluid simulation
    pub fn new_mac(container: FluidContainer, grid_width: usize, grid_height: usize, cell_size: f64) -> Self {
        let grid = MACGrid::new(grid_width, grid_height, cell_size, container.min_bounds);
        let mac_solver = MACFluidSolver::new(grid);

        Self {
            solver: SPHFluidSolver::new(),
            container,
            mac_solver: Some(mac_solver),
            use_mac_method: true,
        }
    }

    /// Switch between SPH and MAC methods
    pub fn set_method(&mut self, use_mac: bool) {
        self.use_mac_method = use_mac;
    }

    /// Initialize MAC grid with fluid
    pub fn initialize_mac_fluid(&mut self, fluid_region: (Vec2, Vec2), density: f64) {
        if let Some(ref mut mac_solver) = self.mac_solver {
            mac_solver.add_fluid_source(fluid_region.0, fluid_region.1 - fluid_region.0, density);
        }
    }

    /// Set MAC boundary
    pub fn set_mac_boundary(&mut self, boundary_region: (Vec2, Vec2)) {
        if let Some(ref mut mac_solver) = self.mac_solver {
            mac_solver.set_solid_boundary(boundary_region.0, boundary_region.1 - boundary_region.0);
        }
    }

    /// Initialize fluid with particles in a region
    pub fn initialize_fluid(&mut self, fluid_region: (Vec2, Vec2), particle_spacing: f64, mass: f64, smoothing_length: f64) {
        let (min_pos, max_pos) = fluid_region;

        let width = max_pos.x - min_pos.x;
        let height = max_pos.y - min_pos.y;

        let num_x = ((width / particle_spacing).floor() as usize).max(1);
        let num_y = ((height / particle_spacing).floor() as usize).max(1);

        // Generate fluid particles
        for i in 0..num_x {
            for j in 0..num_y {
                let x = min_pos.x + (i as f64 + 0.5) * (width / num_x as f64);
                let y = min_pos.y + (j as f64 + 0.5) * (height / num_y as f64);
                let position = Vec2::new(x, y);

                if self.container.contains(position) {
                    let particle = FluidParticle::new(position, Vec2::zeros(), mass, smoothing_length);
                    self.solver.add_particle(particle);
                }
            }
        }

        // Generate boundary particles
        let boundary_particles = self.container.generate_boundary_particles(mass, smoothing_length);
        for particle in boundary_particles {
            self.solver.add_particle(particle);
        }
    }

    /// Update the simulation
    pub fn update(&mut self) {
        if self.use_mac_method {
            if let Some(ref mut mac_solver) = self.mac_solver {
                mac_solver.update();
            }
        } else {
            self.solver.update();
        }
    }

    /// Update MAC simulation specifically
    pub fn update_mac(&mut self) {
        if let Some(ref mut mac_solver) = self.mac_solver {
            mac_solver.update();
        }
    }

    /// Update SPH simulation specifically
    pub fn update_sph(&mut self) {
        self.solver.update();
    }

    /// Get access to the solver
    pub fn solver(&self) -> &SPHFluidSolver {
        &self.solver
    }

    /// Get mutable access to the solver
    pub fn solver_mut(&mut self) -> &mut SPHFluidSolver {
        &mut self.solver
    }

    /// Get fluid particles (excluding boundary particles)
    pub fn fluid_particles(&self) -> Vec<&FluidParticle> {
        self.solver.particles().iter()
            .filter(|p| matches!(p.particle_type, ParticleType::Fluid))
            .collect()
    }

    /// Get boundary particles
    pub fn boundary_particles(&self) -> Vec<&FluidParticle> {
        self.solver.particles().iter()
            .filter(|p| matches!(p.particle_type, ParticleType::Boundary))
            .collect()
    }

    /// Apply force to particles in an area
    pub fn apply_force_in_area(&mut self, force: Vec2, center: Vec2, radius: f64) {
        for particle in self.solver.particles_mut() {
            if matches!(particle.particle_type, ParticleType::Fluid) {
                let distance = (particle.position - center).magnitude();
                if distance <= radius {
                    let falloff = 1.0 - (distance / radius);
                    particle.acceleration += force * falloff;
                }
            }
        }
    }
}

/// Fluid simulation manager
pub struct FluidSimulation {
    solver: SPHFluidSolver,
    container: FluidContainer,
    mac_solver: Option<MACFluidSolver>,
    turbulence_manager: Option<TurbulenceManager>,
    multiphase_solver: Option<MultiphaseFluidSolver>,
    use_mac_method: bool,
    use_multiphase: bool,
}

impl FluidSimulation {
    /// Create a new fluid simulation
    pub fn new(container: FluidContainer) -> Self {
        Self {
            solver: SPHFluidSolver::new(),
            container,
            mac_solver: None,
            turbulence_manager: None,
            multiphase_solver: None,
            use_mac_method: false,
            use_multiphase: false,
        }
    }

    /// Create a new MAC-based fluid simulation
    pub fn new_mac(container: FluidContainer, grid_width: usize, grid_height: usize, cell_size: f64) -> Self {
        let grid = MACGrid::new(grid_width, grid_height, cell_size, container.min_bounds);
        let mac_solver = MACFluidSolver::new(grid);

        Self {
            solver: SPHFluidSolver::new(),
            container,
            mac_solver: Some(mac_solver),
            turbulence_manager: None,
            multiphase_solver: None,
            use_mac_method: true,
            use_multiphase: false,
        }
    }

    /// Create a new MAC-based fluid simulation with turbulence
    pub fn new_mac_with_turbulence(container: FluidContainer, grid_width: usize, grid_height: usize, cell_size: f64, turbulence_model: TurbulenceModel) -> Self {
        let grid = MACGrid::new(grid_width, grid_height, cell_size, container.min_bounds);
        let mac_solver = MACFluidSolver::new(grid);
        let turbulence_manager = TurbulenceManager::new(turbulence_model, grid_width, grid_height);

        Self {
            solver: SPHFluidSolver::new(),
            container,
            mac_solver: Some(mac_solver),
            turbulence_manager: Some(turbulence_manager),
            multiphase_solver: None,
            use_mac_method: true,
            use_multiphase: false,
        }
    }

    /// Create a new multiphase fluid simulation
    pub fn new_multiphase(container: FluidContainer, grid_width: usize, grid_height: usize, cell_size: f64) -> Self {
        let grid = MACGrid::new(grid_width, grid_height, cell_size, container.min_bounds);
        let multiphase_solver = MultiphaseFluidSolver::new(grid);

        Self {
            solver: SPHFluidSolver::new(),
            container,
            mac_solver: None,
            turbulence_manager: None,
            multiphase_solver: Some(multiphase_solver),
            use_mac_method: false,
            use_multiphase: true,
        }
    }

    /// Switch between SPH and MAC methods
    pub fn set_method(&mut self, use_mac: bool) {
        self.use_mac_method = use_mac;
        self.use_multiphase = false;
    }

    /// Switch to multiphase method
    pub fn set_multiphase(&mut self, use_multiphase: bool) {
        self.use_multiphase = use_multiphase;
        self.use_mac_method = false;
    }

    /// Enable turbulence model
    pub fn enable_turbulence(&mut self, model_type: TurbulenceModel) {
        if let Some(ref mut mac_solver) = self.mac_solver {
            let grid_width = mac_solver.grid.width;
            let grid_height = mac_solver.grid.height;
            self.turbulence_manager = Some(TurbulenceManager::new(model_type, grid_width, grid_height));
        }
    }

    /// Disable turbulence
    pub fn disable_turbulence(&mut self) {
        self.turbulence_manager = None;
    }

    /// Get turbulence kinetic energy at grid location
    pub fn get_turbulent_ke(&self, i: usize, j: usize) -> f64 {
        if let Some(ref turbulence) = self.turbulence_manager {
            turbulence.get_turbulent_ke(i, j)
        } else {
            0.0
        }
    }

    /// Get turbulent viscosity at grid location
    pub fn get_turbulent_viscosity(&self, i: usize, j: usize) -> f64 {
        if let Some(ref turbulence) = self.turbulence_manager {
            turbulence.get_turbulent_viscosity(i, j)
        } else {
            0.0
        }
    }

    /// Update turbulence models
    fn update_turbulence(&mut self, dt: f64) {
        if let (Some(ref mut turbulence), Some(ref mut mac_solver)) = (&mut self.turbulence_manager, &mut self.mac_solver) {
            turbulence.update(&mut mac_solver.grid, dt);
            turbulence.apply_to_grid(&mut mac_solver.grid);
        }
    }

    /// Initialize MAC grid with fluid
    pub fn initialize_mac_fluid(&mut self, fluid_region: (Vec2, Vec2), density: f64) {
        if let Some(ref mut mac_solver) = self.mac_solver {
            mac_solver.add_fluid_source(fluid_region.0, fluid_region.1 - fluid_region.0, density);
        }
    }

    /// Set MAC boundary
    pub fn set_mac_boundary(&mut self, boundary_region: (Vec2, Vec2)) {
        if let Some(ref mut mac_solver) = self.mac_solver {
            mac_solver.set_solid_boundary(boundary_region.0, boundary_region.1 - boundary_region.0);
        }
    }

    /// Initialize multiphase fluid
    pub fn initialize_multiphase_fluid(&mut self, fluid_region: (Vec2, Vec2), phase: FluidPhase, volume_fraction: f64) {
        if let Some(ref mut multiphase_solver) = self.multiphase_solver {
            multiphase_solver.add_fluid_region(fluid_region.0, fluid_region.1, phase, volume_fraction);
        }
    }

    /// Set multiphase boundary
    pub fn set_multiphase_boundary(&mut self, boundary_region: (Vec2, Vec2)) {
        if let Some(ref mut multiphase_solver) = self.multiphase_solver {
            multiphase_solver.grid.set_solid_boundary(boundary_region.0, boundary_region.1 - boundary_region.0);
        }
    }

    /// Initialize fluid with particles in a region
    pub fn initialize_fluid(&mut self, fluid_region: (Vec2, Vec2), particle_spacing: f64, mass: f64, smoothing_length: f64) {
        let (min_pos, max_pos) = fluid_region;

        let width = max_pos.x - min_pos.x;
        let height = max_pos.y - min_pos.y;

        let num_x = ((width / particle_spacing).floor() as usize).max(1);
        let num_y = ((height / particle_spacing).floor() as usize).max(1);

        // Generate fluid particles
        for i in 0..num_x {
            for j in 0..num_y {
                let x = min_pos.x + (i as f64 + 0.5) * (width / num_x as f64);
                let y = min_pos.y + (j as f64 + 0.5) * (height / num_y as f64);
                let position = Vec2::new(x, y);

                if self.container.contains(position) {
                    let particle = FluidParticle::new(position, Vec2::zeros(), mass, smoothing_length);
                    self.solver.add_particle(particle);
                }
            }
        }

        // Generate boundary particles
        let boundary_particles = self.container.generate_boundary_particles(mass, smoothing_length);
        for particle in boundary_particles {
            self.solver.add_particle(particle);
        }
    }

    /// Update the simulation
    pub fn update(&mut self) {
        if self.use_multiphase {
            if let Some(ref mut multiphase_solver) = self.multiphase_solver {
                multiphase_solver.update();
            }
        } else if self.use_mac_method {
            if let Some(ref mut mac_solver) = self.mac_solver {
                mac_solver.update();
            }
            self.update_turbulence(1.0 / 60.0);
        } else {
            self.solver.update();
        }
    }

    /// Update MAC simulation specifically
    pub fn update_mac(&mut self) {
        if let Some(ref mut mac_solver) = self.mac_solver {
            mac_solver.update();
        }
        self.update_turbulence(1.0 / 60.0);
    }

    /// Update SPH simulation specifically
    pub fn update_sph(&mut self) {
        self.solver.update();
    }

    /// Update multiphase simulation specifically
    pub fn update_multiphase(&mut self) {
        if let Some(ref mut multiphase_solver) = self.multiphase_solver {
            multiphase_solver.update();
        }
    }

    /// Get access to the solver
    pub fn solver(&self) -> &SPHFluidSolver {
        &self.solver
    }

    /// Get mutable access to the solver
    pub fn solver_mut(&mut self) -> &mut SPHFluidSolver {
        &mut self.solver
    }

    /// Get fluid particles (excluding boundary particles)
    pub fn fluid_particles(&self) -> Vec<&FluidParticle> {
        self.solver.particles().iter()
            .filter(|p| matches!(p.particle_type, ParticleType::Fluid))
            .collect()
    }

    /// Get boundary particles
    pub fn boundary_particles(&self) -> Vec<&FluidParticle> {
        self.solver.particles().iter()
            .filter(|p| matches!(p.particle_type, ParticleType::Boundary))
            .collect()
    }

    /// Apply force to particles in an area
    pub fn apply_force_in_area(&mut self, force: Vec2, center: Vec2, radius: f64) {
        for particle in self.solver.particles_mut() {
            if matches!(particle.particle_type, ParticleType::Fluid) {
                let distance = (particle.position - center).magnitude();
                if distance <= radius {
                    let falloff = 1.0 - (distance / radius);
                    particle.acceleration += force * falloff;
                }
            }
        }
    }

    /// Get volume fraction at grid location (for multiphase)
    pub fn get_volume_fraction(&self, i: usize, j: usize) -> f64 {
        if let Some(ref multiphase_solver) = self.multiphase_solver {
            multiphase_solver.get_volume_fraction(i, j)
        } else {
            0.0
        }
    }

    /// Get phase at grid location (for multiphase)
    pub fn get_phase(&self, i: usize, j: usize) -> FluidPhase {
        if let Some(ref multiphase_solver) = self.multiphase_solver {
            multiphase_solver.get_phase(i, j)
        } else {
            FluidPhase::Gas
        }
    }

    /// Set phase properties (for multiphase)
    pub fn set_phase_properties(&mut self, phase: FluidPhase, properties: MultiphaseProperties) {
        if let Some(ref mut multiphase_solver) = self.multiphase_solver {
            multiphase_solver.set_phase_properties(phase, properties);
        }
    }
}
