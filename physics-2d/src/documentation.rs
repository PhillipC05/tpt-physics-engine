//! Documentation and Examples Module
//!
//! This module provides comprehensive documentation and examples including:
//! - API documentation for all physics modules
//! - Tutorial series for different physics domains
//! - Example projects demonstrating real-world applications
//! - Visualization tools for simulation results
//! - Research paper on engine capabilities

use tpt_core::Vec2;
use std::collections::HashMap;

/// API Documentation Generator
pub struct APIDocumentation {
    /// Module documentation
    pub modules: HashMap<String, ModuleDocumentation>,
    /// Function documentation
    pub functions: HashMap<String, FunctionDocumentation>,
    /// Class documentation
    pub classes: HashMap<String, ClassDocumentation>,
    /// Example code snippets
    pub examples: Vec<CodeExample>,
}

impl APIDocumentation {
    /// Create a new API documentation generator
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            functions: HashMap::new(),
            classes: HashMap::new(),
            examples: Vec::new(),
        }
    }

    /// Generate comprehensive API documentation
    pub fn generate_full_documentation(&mut self) {
        self.generate_physics_modules();
        self.generate_core_functions();
        self.generate_class_documentation();
        self.generate_examples();
    }

    /// Generate physics module documentation
    fn generate_physics_modules(&mut self) {
        // Rigid Body Physics
        self.modules.insert("rigid_body".to_string(), ModuleDocumentation {
            name: "Rigid Body Physics".to_string(),
            description: "Classical mechanics for rigid body dynamics including collision detection, constraints, and integration methods.".to_string(),
            functions: vec![
                "create_rigid_body(position, velocity, mass, shape)".to_string(),
                "apply_force(body_id, force_vector)".to_string(),
                "apply_torque(body_id, torque_vector)".to_string(),
                "update_physics(time_step)".to_string(),
                "detect_collisions()".to_string(),
                "resolve_constraints()".to_string(),
            ],
            examples: vec![
                "Basic rigid body simulation".to_string(),
                "Collision response".to_string(),
                "Constraint systems".to_string(),
            ],
        });

        // Fluid Dynamics
        self.modules.insert("fluid_dynamics".to_string(), ModuleDocumentation {
            name: "Fluid Dynamics".to_string(),
            description: "Computational fluid dynamics with SPH and grid-based solvers for incompressible and compressible flows.".to_string(),
            functions: vec![
                "create_fluid_domain(width, height, cell_size)".to_string(),
                "add_fluid_particles(positions, velocities, densities)".to_string(),
                "set_boundary_conditions(boundaries)".to_string(),
                "solve_pressure_poisson_equation()".to_string(),
                "advect_velocity_field()".to_string(),
                "apply_surface_tension()".to_string(),
            ],
            examples: vec![
                "Dam break simulation".to_string(),
                "Smoke plume".to_string(),
                "Wave propagation".to_string(),
            ],
        });

        // Electromagnetism
        self.modules.insert("electromagnetism".to_string(), ModuleDocumentation {
            name: "Electromagnetism".to_string(),
            description: "Maxwell's equations solver with charge and current systems, electromagnetic forces, and wave propagation.".to_string(),
            functions: vec![
                "add_electric_charge(position, charge)".to_string(),
                "add_current_source(position, current)".to_string(),
                "calculate_electric_field(position)".to_string(),
                "calculate_magnetic_field(position)".to_string(),
                "solve_maxwell_equations(time_step)".to_string(),
                "calculate_lorentz_force(charge, velocity)".to_string(),
            ],
            examples: vec![
                "Electric field visualization".to_string(),
                "Electromagnetic wave propagation".to_string(),
                "Particle accelerator simulation".to_string(),
            ],
        });

        // Quantum Mechanics
        self.modules.insert("quantum_mechanics".to_string(), ModuleDocumentation {
            name: "Quantum Mechanics".to_string(),
            description: "Schrödinger equation solver with quantum tunneling, wave-particle duality, and quantum statistics.".to_string(),
            functions: vec![
                "create_quantum_state(mass, num_points, x_min, x_max)".to_string(),
                "set_potential_barrier(potential_function)".to_string(),
                "solve_time_dependent_schrodinger()".to_string(),
                "calculate_tunneling_probability(energy)".to_string(),
                "compute_expectation_values()".to_string(),
                "apply_quantum_statistics(temperature)".to_string(),
            ],
            examples: vec![
                "Particle in a box".to_string(),
                "Quantum tunneling".to_string(),
                "Wave function visualization".to_string(),
            ],
        });

        // Astrophysics
        self.modules.insert("astrophysics".to_string(), ModuleDocumentation {
            name: "Astrophysics".to_string(),
            description: "N-body gravitational simulation with orbital mechanics, stellar evolution, and cosmological expansion.".to_string(),
            functions: vec![
                "create_celestial_body(position, velocity, mass, radius)".to_string(),
                "calculate_orbital_elements(position, velocity)".to_string(),
                "simulate_stellar_evolution(star_mass, age)".to_string(),
                "solve_n_body_gravitation(time_step)".to_string(),
                "calculate_cosmic_expansion(redshift)".to_string(),
                "model_dark_matter_halo(parameters)".to_string(),
            ],
            examples: vec![
                "Solar system simulation".to_string(),
                "Galaxy collision".to_string(),
                "Stellar evolution tracks".to_string(),
            ],
        });
    }

    /// Generate core function documentation
    fn generate_core_functions(&mut self) {
        self.functions.insert("create_world".to_string(), FunctionDocumentation {
            name: "create_world".to_string(),
            signature: "create_world() -> World".to_string(),
            description: "Creates a new physics simulation world with default settings.".to_string(),
            parameters: vec![],
            returns: "World".to_string(),
            examples: vec![
                "world = create_world()".to_string(),
                "world.step(0.016)".to_string(),
            ],
        });

        self.functions.insert("step_simulation".to_string(), FunctionDocumentation {
            name: "step_simulation".to_string(),
            signature: "step_simulation(world: World, time_step: f64)".to_string(),
            description: "Advances the physics simulation by the specified time step.".to_string(),
            parameters: vec![
                "world: The physics world to update".to_string(),
                "time_step: Time step in seconds".to_string(),
            ],
            returns: "void".to_string(),
            examples: vec![
                "step_simulation(world, 0.016)".to_string(),
                "for _ in 0..1000 { step_simulation(world, 0.01) }".to_string(),
            ],
        });
    }

    /// Generate class documentation
    fn generate_class_documentation(&mut self) {
        self.classes.insert("RigidBody".to_string(), ClassDocumentation {
            name: "RigidBody".to_string(),
            description: "Represents a rigid body in 3D space with mass, position, velocity, and orientation.".to_string(),
            properties: vec![
                "position: Vec3 - Current position".to_string(),
                "velocity: Vec3 - Current velocity".to_string(),
                "acceleration: Vec3 - Current acceleration".to_string(),
                "orientation: Quat - Current orientation".to_string(),
                "mass: f64 - Body mass in kg".to_string(),
                "inertia_tensor: Mat3 - Moment of inertia tensor".to_string(),
            ],
            methods: vec![
                "apply_force(force: Vec3)".to_string(),
                "apply_torque(torque: Vec3)".to_string(),
                "get_transform() -> Transform".to_string(),
                "set_transform(transform: Transform)".to_string(),
            ],
            examples: vec![
                "body = RigidBody::new(position, velocity, mass)".to_string(),
                "body.apply_force(Vec3::new(0.0, 0.0, -9.81 * mass))".to_string(),
            ],
        });
    }

    /// Generate example code snippets
    fn generate_examples(&mut self) {
        self.examples.push(CodeExample {
            title: "Basic Rigid Body Simulation".to_string(),
            description: "Creates and simulates a simple rigid body falling under gravity.".to_string(),
            code: r#"
// Create a physics world
let mut world = PhysicsWorld::new();

// Create a rigid body
let body_id = world.add_rigid_body(
    Vec3::new(0.0, 10.0, 0.0),  // position
    Vec3::new(0.0, 0.0, 0.0),   // velocity
    1.0,                         // mass
    0.5                          // radius
);

// Simulation loop
for _ in 0..1000 {
    // Apply gravity
    world.apply_force_to_rigid_body(body_id, Vec3::new(0.0, -9.81, 0.0));

    // Step simulation
    world.step(0.016);

    // Print position
    let position = world.get_rigid_body_position(body_id);
    println!("Position: {:?}", position);
}
"#.to_string(),
            tags: vec!["rigid_body".to_string(), "gravity".to_string(), "basic".to_string()],
        });

        self.examples.push(CodeExample {
            title: "SPH Fluid Simulation".to_string(),
            description: "Sets up a smoothed particle hydrodynamics fluid simulation.".to_string(),
            code: r#"
// Create fluid simulation
let mut fluid = SPHSimulation::new();

// Set fluid properties
fluid.set_particle_mass(0.01);
fluid.set_rest_density(1000.0);
fluid.set_gas_constant(20.0);

// Create particles in a grid
let particles_per_row = 20;
for i in 0..particles_per_row {
    for j in 0..particles_per_row {
        let position = Vec2::new(
            i as f64 * 0.1 - 1.0,
            j as f64 * 0.1 - 1.0
        );
        fluid.add_particle(position, Vec2::zeros());
    }
}

// Simulation loop
for frame in 0..1000 {
    fluid.update(0.016);

    // Save particle positions for visualization
    let positions = fluid.get_particle_positions();
    save_to_file(format!("frame_{}.csv", frame), &positions);
}
"#.to_string(),
            tags: vec!["fluid".to_string(), "SPH".to_string(), "particles".to_string()],
        });
    }

    /// Export documentation to various formats
    pub fn export_documentation(&self, format: DocumentationFormat) -> String {
        match format {
            DocumentationFormat::Markdown => self.export_markdown(),
            DocumentationFormat::HTML => self.export_html(),
            DocumentationFormat::JSON => self.export_json(),
        }
    }

    /// Export as Markdown
    fn export_markdown(&self) -> String {
        let mut output = String::new();

        output.push_str("# TPT Physics Engine API Documentation\n\n");

        // Modules
        output.push_str("## Modules\n\n");
        for (name, module) in &self.modules {
            output.push_str(&format!("### {}\n\n", module.name));
            output.push_str(&format!("{}\n\n", module.description));

            output.push_str("**Functions:**\n");
            for function in &module.functions {
                output.push_str(&format!("- `{}`\n", function));
            }
            output.push_str("\n");

            output.push_str("**Examples:**\n");
            for example in &module.examples {
                output.push_str(&format!("- {}\n", example));
            }
            output.push_str("\n");
        }

        // Classes
        output.push_str("## Classes\n\n");
        for (name, class) in &self.classes {
            output.push_str(&format!("### {}\n\n", class.name));
            output.push_str(&format!("{}\n\n", class.description));

            output.push_str("**Properties:**\n");
            for property in &class.properties {
                output.push_str(&format!("- {}\n", property));
            }
            output.push_str("\n");

            output.push_str("**Methods:**\n");
            for method in &class.methods {
                output.push_str(&format!("- `{}`\n", method));
            }
            output.push_str("\n");
        }

        // Examples
        output.push_str("## Examples\n\n");
        for example in &self.examples {
            output.push_str(&format!("### {}\n\n", example.title));
            output.push_str(&format!("{}\n\n", example.description));
            output.push_str("```rust\n");
            output.push_str(&example.code);
            output.push_str("\n```\n\n");
        }

        output
    }

    /// Export as HTML
    fn export_html(&self) -> String {
        let mut output = String::new();

        output.push_str("<!DOCTYPE html>\n");
        output.push_str("<html>\n<head>\n");
        output.push_str("<title>TPT Physics Engine Documentation</title>\n");
        output.push_str("<style>\n");
        output.push_str("body { font-family: Arial, sans-serif; margin: 40px; }\n");
        output.push_str("h1, h2, h3 { color: #333; }\n");
        output.push_str("code { background: #f4f4f4; padding: 2px 4px; border-radius: 4px; }\n");
        output.push_str("pre { background: #f4f4f4; padding: 10px; border-radius: 4px; overflow-x: auto; }\n");
        output.push_str("</style>\n</head>\n<body>\n");

        output.push_str("<h1>TPT Physics Engine API Documentation</h1>\n");

        // Similar structure as Markdown but with HTML tags
        output.push_str("<h2>Modules</h2>\n");
        for (name, module) in &self.modules {
            output.push_str(&format!("<h3>{}</h3>\n", module.name));
            output.push_str(&format!("<p>{}</p>\n", module.description));

            output.push_str("<h4>Functions:</h4>\n<ul>\n");
            for function in &module.functions {
                output.push_str(&format!("<li><code>{}</code></li>\n", function));
            }
            output.push_str("</ul>\n");
        }

        output.push_str("</body>\n</html>\n");

        output
    }

    /// Export as JSON
    fn export_json(&self) -> String {
        // Simplified JSON export
        format!(
            r#"{{
  "modules": {},
  "functions": {},
  "classes": {},
  "examples": {}
}}"#,
            self.modules.len(),
            self.functions.len(),
            self.classes.len(),
            self.examples.len()
        )
    }
}

/// Module documentation
pub struct ModuleDocumentation {
    /// Module name
    pub name: String,
    /// Description
    pub description: String,
    /// Functions
    pub functions: Vec<String>,
    /// Examples
    pub examples: Vec<String>,
}

/// Function documentation
pub struct FunctionDocumentation {
    /// Function name
    pub name: String,
    /// Function signature
    pub signature: String,
    /// Description
    pub description: String,
    /// Parameters
    pub parameters: Vec<String>,
    /// Return type
    pub returns: String,
    /// Examples
    pub examples: Vec<String>,
}

/// Class documentation
pub struct ClassDocumentation {
    /// Class name
    pub name: String,
    /// Description
    pub description: String,
    /// Properties
    pub properties: Vec<String>,
    /// Methods
    pub methods: Vec<String>,
    /// Examples
    pub examples: Vec<String>,
}

/// Code example
pub struct CodeExample {
    /// Example title
    pub title: String,
    /// Description
    pub description: String,
    /// Code snippet
    pub code: String,
    /// Tags for categorization
    pub tags: Vec<String>,
}

/// Documentation format
pub enum DocumentationFormat {
    /// Markdown format
    Markdown,
    /// HTML format
    HTML,
    /// JSON format
    JSON,
}

/// Tutorial series generator
pub struct TutorialSeries {
    /// Tutorials
    pub tutorials: Vec<Tutorial>,
    /// Current tutorial index
    pub current_index: usize,
}

impl TutorialSeries {
    /// Create a new tutorial series
    pub fn new() -> Self {
        Self {
            tutorials: Vec::new(),
            current_index: 0,
        }
    }

    /// Add a tutorial
    pub fn add_tutorial(&mut self, tutorial: Tutorial) {
        self.tutorials.push(tutorial);
    }

    /// Generate complete tutorial series
    pub fn generate_tutorial_series(&mut self) {
        // Tutorial 1: Getting Started
        self.add_tutorial(Tutorial {
            title: "Getting Started with TPT Physics Engine".to_string(),
            difficulty: Difficulty::Beginner,
            duration: 30,
            prerequisites: vec![],
            objectives: vec![
                "Set up a new Rust project with TPT Physics".to_string(),
                "Create your first physics simulation".to_string(),
                "Understand the basic API structure".to_string(),
            ],
            content: r#"
# Getting Started with TPT Physics Engine

Welcome to the TPT Physics Engine! This tutorial will guide you through creating your first physics simulation.

## Prerequisites

- Rust 1.70 or later
- Basic understanding of Rust programming

## Step 1: Project Setup

Create a new Rust project:

```bash
cargo new physics_simulation
cd physics_simulation
```

Add TPT Physics to your Cargo.toml:

```toml
[dependencies]
tpt-physics = "0.1.0"
```

## Step 2: Basic Simulation

Here's a simple rigid body simulation:

```rust
use tpt_physics::{PhysicsWorld, Vec3};

fn main() {
    // Create physics world
    let mut world = PhysicsWorld::new();

    // Add a rigid body
    let body_id = world.add_rigid_body(
        Vec3::new(0.0, 10.0, 0.0),
        Vec3::new(0.0, 0.0, 0.0),
        1.0,
        0.5
    );

    // Simulation loop
    for _ in 0..100 {
        // Apply gravity
        world.apply_force_to_rigid_body(body_id, Vec3::new(0.0, -9.81, 0.0));

        // Step simulation
        world.step(0.016);

        // Print position
        let position = world.get_rigid_body_position(body_id);
        println!("Position: {:?}", position);
    }
}
```

## Step 3: Running the Simulation

Run your simulation:

```bash
cargo run
```

You should see the object falling under gravity!

## What's Next?

- Try adding more objects
- Experiment with different forces
- Add collision detection
"#.to_string(),
            exercises: vec![
                "Modify the mass and see how it affects the motion".to_string(),
                "Add multiple objects with different initial velocities".to_string(),
                "Implement air resistance as a velocity-dependent force".to_string(),
            ],
        });

        // Tutorial 2: Advanced Rigid Body Physics
        self.add_tutorial(Tutorial {
            title: "Advanced Rigid Body Physics".to_string(),
            difficulty: Difficulty::Intermediate,
            duration: 60,
            prerequisites: vec!["Getting Started".to_string()],
            objectives: vec![
                "Implement collision detection and response".to_string(),
                "Add constraint systems (joints, springs)".to_string(),
                "Create complex articulated bodies".to_string(),
            ],
            content: r#"
# Advanced Rigid Body Physics

This tutorial covers advanced rigid body simulation techniques.

## Collision Detection

TPT Physics provides efficient collision detection:

```rust
// Create two colliding objects
let body1_id = world.add_rigid_body(Vec3::new(-1.0, 0.0, 0.0), Vec3::zeros(), 1.0, 0.5);
let body2_id = world.add_rigid_body(Vec3::new(1.0, 0.0, 0.0), Vec3::zeros(), 1.0, 0.5);

// Apply forces to make them collide
world.apply_force_to_rigid_body(body1_id, Vec3::new(1.0, 0.0, 0.0));
world.apply_force_to_rigid_body(body2_id, Vec3::new(-1.0, 0.0, 0.0));

// The physics engine handles collision response automatically
```

## Constraint Systems

Add joints and constraints:

```rust
// Create a distance constraint (like a rod)
let constraint_id = world.add_distance_constraint(body1_id, body2_id, 2.0);

// Create a hinge joint
let hinge_id = world.add_hinge_joint(
    body1_id,
    body2_id,
    Vec3::new(0.0, 0.0, 0.0),  // pivot point
    Vec3::new(0.0, 0.0, 1.0)   // hinge axis
);
```

## Exercises

1. Create a double pendulum
2. Simulate a car with wheel constraints
3. Build a ragdoll character with joint constraints
"#.to_string(),
            exercises: vec![
                "Create a double pendulum simulation".to_string(),
                "Implement a simple car physics model".to_string(),
                "Build a bridge with multiple constraints".to_string(),
            ],
        });

        // Tutorial 3: Fluid Dynamics
        self.add_tutorial(Tutorial {
            title: "Fluid Dynamics Simulation".to_string(),
            difficulty: Difficulty::Advanced,
            duration: 90,
            prerequisites: vec!["Advanced Rigid Body Physics".to_string()],
            objectives: vec![
                "Set up SPH fluid simulation".to_string(),
                "Implement boundary conditions".to_string(),
                "Create realistic fluid behaviors".to_string(),
            ],
            content: r#"
# Fluid Dynamics Simulation

Learn to simulate realistic fluid behavior using Smoothed Particle Hydrodynamics (SPH).

## SPH Basics

SPH represents fluids as particles:

```rust
// Create SPH simulation
let mut sph = SPHSimulation::new();

// Set simulation parameters
sph.set_particle_mass(0.01);
sph.set_rest_density(1000.0);
sph.set_gas_constant(20.0);
sph.set_viscosity(0.1);

// Create fluid particles
for i in 0..20 {
    for j in 0..20 {
        let position = Vec2::new(i as f64 * 0.05, j as f64 * 0.05);
        sph.add_particle(position, Vec2::zeros());
    }
}
```

## Boundary Conditions

Add walls and obstacles:

```rust
// Add boundary particles (fixed)
for i in 0..40 {
    // Bottom boundary
    sph.add_boundary_particle(Vec2::new(i as f64 * 0.05, 0.0));
    // Top boundary
    sph.add_boundary_particle(Vec2::new(i as f64 * 0.05, 1.0));
}
```

## Exercises

1. Create a dam break simulation
2. Implement surface tension effects
3. Add temperature-dependent viscosity
"#.to_string(),
            exercises: vec![
                "Implement a dam break scenario".to_string(),
                "Add surface tension to create droplet effects".to_string(),
                "Create a fluid with temperature-dependent properties".to_string(),
            ],
        });
    }

    /// Get tutorial by index
    pub fn get_tutorial(&self, index: usize) -> Option<&Tutorial> {
        self.tutorials.get(index)
    }

    /// Get next tutorial
    pub fn get_next_tutorial(&mut self) -> Option<&Tutorial> {
        if self.current_index < self.tutorials.len() {
            let tutorial = &self.tutorials[self.current_index];
            self.current_index += 1;
            Some(tutorial)
        } else {
            None
        }
    }

    /// Export tutorials to various formats
    pub fn export_tutorials(&self, format: DocumentationFormat) -> String {
        match format {
            DocumentationFormat::Markdown => self.export_tutorials_markdown(),
            DocumentationFormat::HTML => self.export_tutorials_html(),
            DocumentationFormat::JSON => self.export_tutorials_json(),
        }
    }

    /// Export tutorials as Markdown
    fn export_tutorials_markdown(&self) -> String {
        let mut output = String::new();

        output.push_str("# TPT Physics Engine Tutorials\n\n");

        for (i, tutorial) in self.tutorials.iter().enumerate() {
            output.push_str(&format!("## Tutorial {}: {}\n\n", i + 1, tutorial.title));
            output.push_str(&format!("**Difficulty:** {:?} | **Duration:** {} minutes\n\n", tutorial.difficulty, tutorial.duration));

            if !tutorial.prerequisites.is_empty() {
                output.push_str("**Prerequisites:**\n");
                for prereq in &tutorial.prerequisites {
                    output.push_str(&format!("- {}\n", prereq));
                }
                output.push_str("\n");
            }

            output.push_str("**Objectives:**\n");
            for objective in &tutorial.objectives {
                output.push_str(&format!("- {}\n", objective));
            }
            output.push_str("\n");

            output.push_str(&tutorial.content);
            output.push_str("\n");

            output.push_str("**Exercises:**\n");
            for exercise in &tutorial.exercises {
                output.push_str(&format!("- {}\n", exercise));
            }
            output.push_str("\n---\n\n");
        }

        output
    }

    /// Export tutorials as HTML
    fn export_tutorials_html(&self) -> String {
        let mut output = String::new();

        output.push_str("<!DOCTYPE html>\n<html>\n<head>\n");
        output.push_str("<title>TPT Physics Tutorials</title>\n");
        output.push_str("<style>\n");
        output.push_str("body { font-family: Arial, sans-serif; margin: 40px; }\n");
        output.push_str("h1, h2, h3 { color: #333; }\n");
        output.push_str("code { background: #f4f4f4; padding: 2px 4px; border-radius: 4px; }\n");
        output.push_str("pre { background: #f4f4f4; padding: 10px; border-radius: 4px; overflow-x: auto; }\n");
        output.push_str(".tutorial { margin-bottom: 40px; border: 1px solid #ddd; padding: 20px; }\n");
        output.push_str("</style>\n</head>\n<body>\n");

        output.push_str("<h1>TPT Physics Engine Tutorials</h1>\n");

        for (i, tutorial) in self.tutorials.iter().enumerate() {
            output.push_str(&format!("<div class=\"tutorial\">\n"));
            output.push_str(&format!("<h2>Tutorial {}: {}</h2>\n", i + 1, tutorial.title));
            output.push_str(&format!("<p><strong>Difficulty:</strong> {:?} | <strong>Duration:</strong> {} minutes</p>\n", tutorial.difficulty, tutorial.duration));

            if !tutorial.prerequisites.is_empty() {
                output.push_str("<h3>Prerequisites</h3>\n<ul>\n");
                for prereq in &tutorial.prerequisites {
                    output.push_str(&format!("<li>{}</li>\n", prereq));
                }
                output.push_str("</ul>\n");
            }

            output.push_str("<h3>Objectives</h3>\n<ul>\n");
            for objective in &tutorial.objectives {
                output.push_str(&format!("<li>{}</li>\n", objective));
            }
            output.push_str("</ul>\n");

            // Convert markdown content to HTML (simplified)
            let html_content = tutorial.content
                .replace("# ", "<h1>")
                .replace("## ", "<h2>")
                .replace("### ", "<h3>")
                .replace("```rust", "<pre><code>")
                .replace("```", "</code></pre>")
                .replace("\n\n", "</p>\n<p>");

            output.push_str(&format!("<div class=\"content\">{}</div>\n", html_content));

            output.push_str("<h3>Exercises</h3>\n<ul>\n");
            for exercise in &tutorial.exercises {
                output.push_str(&format!("<li>{}</li>\n", exercise));
            }
            output.push_str("</ul>\n");

            output.push_str("</div>\n");
        }

        output.push_str("</body>\n</html>\n");

        output
    }

    /// Export tutorials as JSON
    fn export_tutorials_json(&self) -> String {
        format!(
            r#"{{
  "tutorials": {},
  "total_duration": {}
}}"#,
            self.tutorials.len(),
            self.tutorials.iter().map(|t| t.duration).sum::<u32>()
        )
    }
}

/// Tutorial structure
pub struct Tutorial {
    /// Tutorial title
    pub title: String,
    /// Difficulty level
    pub difficulty: Difficulty,
    /// Duration in minutes
    pub duration: u32,
    /// Prerequisites
    pub prerequisites: Vec<String>,
    /// Learning objectives
    pub objectives: Vec<String>,
    /// Tutorial content (Markdown)
    pub content: String,
    /// Exercises
    pub exercises: Vec<String>,
}

/// Difficulty levels
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Difficulty {
    /// Beginner level
    Beginner,
    /// Intermediate level
    Intermediate,
    /// Advanced level
    Advanced,
    /// Expert level
    Expert,
}

/// Example project generator
pub struct ExampleProjectGenerator {
    /// Available project templates
    pub templates: HashMap<String, ProjectTemplate>,
}

impl ExampleProjectGenerator {
    /// Create a new example project generator
    pub fn new() -> Self {
        Self {
            templates: HashMap::new(),
        }
    }

    /// Generate example projects
    pub fn generate_example_projects(&mut self) {
        // Game Physics Example
        self.templates.insert("game_physics".to_string(), ProjectTemplate {
            name: "Game Physics Engine".to_string(),
            description: "Complete game physics implementation with collision detection, rigid bodies, and constraints.".to_string(),
            features: vec![
                "Rigid body dynamics".to_string(),
                "Collision detection and response".to_string(),
                "Joint constraints".to_string(),
                "Ray casting".to_string(),
                "Character controller".to_string(),
            ],
            files: vec![
                "src/main.rs".to_string(),
                "src/physics_world.rs".to_string(),
                "src/collision_system.rs".to_string(),
                "src/constraint_solver.rs".to_string(),
                "src/game_objects.rs".to_string(),
            ],
            code_example: r#"
// Game Physics Example
use tpt_physics::{PhysicsWorld, Vec3};

struct GameObject {
    body_id: usize,
    position: Vec3,
    velocity: Vec3,
}

impl GameObject {
    fn new(world: &mut PhysicsWorld, position: Vec3, mass: f64) -> Self {
        let body_id = world.add_rigid_body(position, Vec3::zeros(), mass, 0.5);

        Self {
            body_id,
            position,
            velocity: Vec3::zeros(),
        }
    }

    fn update(&mut self, world: &PhysicsWorld) {
        self.position = world.get_rigid_body_position(self.body_id);
        self.velocity = world.get_rigid_body_velocity(self.body_id);
    }

    fn jump(&self, world: &mut PhysicsWorld, force: f64) {
        world.apply_force_to_rigid_body(self.body_id, Vec3::new(0.0, force, 0.0));
    }
}

fn main() {
    let mut world = PhysicsWorld::new();

    // Create player character
    let mut player = GameObject::new(&mut world, Vec3::new(0.0, 1.0, 0.0), 70.0);

    // Create ground
    let ground_id = world.add_static_body(Vec3::new(0.0, -0.5, 0.0), Vec3::zeros(), 1000.0, Vec3::new(10.0, 1.0, 10.0));

    // Game loop
    loop {
        // Handle input
        if jump_button_pressed() {
            player.jump(&mut world, 500.0);
        }

        // Update physics
        world.step(1.0 / 60.0);

        // Update game objects
        player.update(&world);

        // Render
        render_game_object(&player);
    }
}
"#.to_string(),
        });

        // Research Simulation Example
        self.templates.insert("research_simulation".to_string(), ProjectTemplate {
            name: "Research Physics Simulation".to_string(),
            description: "Advanced physics simulation for research applications with data analysis and visualization.".to_string(),
            features: vec![
                "Multi-physics coupling".to_string(),
                "Data export and analysis".to_string(),
                "Real-time visualization".to_string(),
                "Parameter studies".to_string(),
                "Validation against experimental data".to_string(),
            ],
            files: vec![
                "src/main.rs".to_string(),
                "src/simulation.rs".to_string(),
                "src/data_analysis.rs".to_string(),
                "src/visualization.rs".to_string(),
                "src/validation.rs".to_string(),
            ],
            code_example: r#"
// Research Simulation Example
use tpt_physics::*;
use std::fs::File;
use std::io::Write;

struct ResearchSimulation {
    world: PhysicsWorld,
    data_points: Vec<SimulationData>,
    parameters: SimulationParameters,
}

struct SimulationData {
    time: f64,
    kinetic_energy: f64,
    potential_energy: f64,
    temperature: f64,
    pressure: f64,
}

impl ResearchSimulation {
    fn new() -> Self {
        Self {
            world: PhysicsWorld::new(),
            data_points: Vec::new(),
            parameters: SimulationParameters::default(),
        }
    }

    fn setup_experiment(&mut self) {
        // Set up molecular dynamics simulation
        for i in 0..1000 {
            let position = Vec3::new(
                (i % 10) as f64 * 0.1,
                ((i / 10) % 10) as f64 * 0.1,
                (i / 100) as f64 * 0.1
            );

            self.world.add_particle(position, Vec3::zeros(), 1.0);
        }

        // Set up Lennard-Jones potential
        self.world.set_potential(|r| {
            let sigma = 0.1;
            let epsilon = 1.0;
            let sr = sigma / r;
            let sr6 = sr.powi(6);
            let sr12 = sr6 * sr6;
            4.0 * epsilon * (sr12 - sr6)
        });
    }

    fn run_simulation(&mut self, steps: usize) {
        for step in 0..steps {
            let time = step as f64 * self.parameters.time_step;

            // Update physics
            self.world.step(self.parameters.time_step);

            // Collect data
            let data = SimulationData {
                time,
                kinetic_energy: self.world.total_kinetic_energy(),
                potential_energy: self.world.total_potential_energy(),
                temperature: self.world.calculate_temperature(),
                pressure: self.world.calculate_pressure(),
            };

            self.data_points.push(data);

            // Periodic data output
            if step % 100 == 0 {
                println!("Step {}: T={:.3}, P={:.3}", step, data.temperature, data.pressure);
            }
        }
    }

    fn export_data(&self, filename: &str) -> std::io::Result<()> {
        let mut file = File::create(filename)?;

        writeln!(file, "time,kinetic_energy,potential_energy,temperature,pressure")?;

        for data in &self.data_points {
            writeln!(file, "{},{},{},{},{}",
                data.time,
                data.kinetic_energy,
                data.potential_energy,
                data.temperature,
                data.pressure
            )?;
        }

        Ok(())
    }

    fn analyze_results(&self) {
        let avg_temp = self.data_points.iter().map(|d| d.temperature).sum::<f64>() / self.data_points.len() as f64;
        let avg_pressure = self.data_points.iter().map(|d| d.pressure).sum::<f64>() / self.data_points.len() as f64;

        println!("Average Temperature: {:.3} K", avg_temp);
        println!("Average Pressure: {:.3} Pa", avg_pressure);

        // Calculate specific heat
        let temp_variance = self.data_points.iter()
            .map(|d| (d.temperature - avg_temp).powi(2))
            .sum::<f64>() / self.data_points.len() as f64;

        let energy_variance = self.data_points.iter()
            .map(|d| (d.kinetic_energy - self.data_points.iter().map(|d| d.kinetic_energy).sum::<f64>() / self.data_points.len() as f64).powi(2))
            .sum::<f64>() / self.data_points.len() as f64;

        let specific_heat = energy_variance / (self.parameters.num_particles as f64 * temp_variance);
        println!("Specific Heat: {:.3} J/K", specific_heat);
    }
}

fn main() {
    let mut simulation = ResearchSimulation::new();
    simulation.setup_experiment();
    simulation.run_simulation(10000);
    simulation.export_data("simulation_results.csv").unwrap();
    simulation.analyze_results();
}
"#.to_string(),
        });
    }

    /// Get project template
    pub fn get_template(&self, name: &str) -> Option<&ProjectTemplate> {
        self.templates.get(name)
    }

    /// Generate project from template
    pub fn generate_project(&self, template_name: &str, project_name: &str) -> Result<(), String> {
        if let Some(template) = self.get_template(template_name) {
            // Create project directory structure
            std::fs::create_dir_all(project_name).map_err(|e| format!("Failed to create directory: {}", e))?;

            // Create Cargo.toml
            let cargo_toml = format!(
                r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
tpt-physics = "0.1.0"
"#,
                project_name
            );

            std::fs::write(format!("{}/Cargo.toml", project_name), cargo_toml)
                .map_err(|e| format!("Failed to write Cargo.toml: {}", e))?;

            // Create src directory
            std::fs::create_dir_all(format!("{}/src", project_name))
                .map_err(|e| format!("Failed to create src directory: {}", e))?;

            // Create main.rs with template code
            std::fs::write(format!("{}/src/main.rs", project_name), &template.code_example)
                .map_err(|e| format!("Failed to write main.rs: {}", e))?;

            // Create additional files
            for file in &template.files {
                if file != "src/main.rs" {
                    std::fs::write(format!("{}/{}", project_name, file), format!("// {}\n", file))
                        .map_err(|e| format!("Failed to write {}: {}", file, e))?;
                }
            }

            println!("Generated project '{}' from template '{}'", project_name, template_name);
            Ok(())
        } else {
            Err(format!("Template '{}' not found", template_name))
        }
    }
}

/// Project template
pub struct ProjectTemplate {
    /// Template name
    pub name: String,
    /// Description
    pub description: String,
    /// Features included
    pub features: Vec<String>,
    /// Files to create
    pub files: Vec<String>,
    /// Example code
    pub code_example: String,
}

/// Simulation parameters
pub struct SimulationParameters {
    /// Time step
    pub time_step: f64,
    /// Number of particles
    pub num_particles: usize,
    /// Simulation duration
    pub duration: f64,
    /// Output frequency
    pub output_frequency: usize,
}

impl Default for SimulationParameters {
    fn default() -> Self {
        Self {
            time_step: 1e-15, // femtoseconds for molecular dynamics
            num_particles: 1000,
            duration: 1e-12, // picoseconds
            output_frequency: 100,
        }
    }
}
