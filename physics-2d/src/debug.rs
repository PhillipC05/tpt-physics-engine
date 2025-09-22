//! Debugging and visualization utilities for 2D physics

use tpt_core::Vec2;

/// Debug drawing commands for 2D physics visualization
#[derive(Debug, Clone)]
pub enum DebugDrawCommand {
    /// Draw a line from start to end
    Line { start: Vec2, end: Vec2, color: [f32; 4] },
    /// Draw a circle at center with radius
    Circle { center: Vec2, radius: f64, color: [f32; 4] },
    /// Draw a filled circle at center with radius
    FilledCircle { center: Vec2, radius: f64, color: [f32; 4] },
    /// Draw a polygon with vertices
    Polygon { vertices: Vec<Vec2>, color: [f32; 4] },
    /// Draw a filled polygon with vertices
    FilledPolygon { vertices: Vec<Vec2>, color: [f32; 4] },
    /// Draw an arrow from start to end
    Arrow { start: Vec2, end: Vec2, color: [f32; 4] },
    /// Draw text at position
    Text { position: Vec2, text: String, color: [f32; 4] },
}

/// Debug renderer for 2D physics
pub struct DebugRenderer {
    commands: Vec<DebugDrawCommand>,
}

impl DebugRenderer {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.commands.clear();
    }

    pub fn draw_line(&mut self, start: Vec2, end: Vec2, color: [f32; 4]) {
        self.commands.push(DebugDrawCommand::Line { start, end, color });
    }

    pub fn draw_circle(&mut self, center: Vec2, radius: f64, color: [f32; 4]) {
        self.commands.push(DebugDrawCommand::Circle { center, radius, color });
    }

    pub fn draw_filled_circle(&mut self, center: Vec2, radius: f64, color: [f32; 4]) {
        self.commands.push(DebugDrawCommand::FilledCircle { center, radius, color });
    }

    pub fn draw_polygon(&mut self, vertices: Vec<Vec2>, color: [f32; 4]) {
        self.commands.push(DebugDrawCommand::Polygon { vertices, color });
    }

    pub fn draw_filled_polygon(&mut self, vertices: Vec<Vec2>, color: [f32; 4]) {
        self.commands.push(DebugDrawCommand::FilledPolygon { vertices, color });
    }

    pub fn draw_arrow(&mut self, start: Vec2, end: Vec2, color: [f32; 4]) {
        self.commands.push(DebugDrawCommand::Arrow { start, end, color });
    }

    pub fn draw_text(&mut self, position: Vec2, text: String, color: [f32; 4]) {
        self.commands.push(DebugDrawCommand::Text { position, text, color });
    }

    pub fn commands(&self) -> &[DebugDrawCommand] {
        &self.commands
    }
}

/// Physics debugger for visualizing rigid bodies and collision shapes
pub struct PhysicsDebugger {
    renderer: DebugRenderer,
    velocity_scale: f64,
    force_scale: f64,
}

impl PhysicsDebugger {
    pub fn new() -> Self {
        Self {
            renderer: DebugRenderer::new(),
            velocity_scale: 0.1,
            force_scale: 0.01,
        }
    }

    pub fn with_scales(velocity_scale: f64, force_scale: f64) -> Self {
        Self {
            renderer: DebugRenderer::new(),
            velocity_scale,
            force_scale,
        }
    }

    pub fn debug_rigid_body(&mut self, body: &super::RigidBody) {
        // Draw position
        self.renderer.draw_filled_circle(body.position, 0.05, [0.0, 1.0, 0.0, 1.0]);

        // Draw velocity vector
        if body.velocity.magnitude() > 0.01 {
            let velocity_end = body.position + body.velocity * self.velocity_scale;
            self.renderer.draw_arrow(body.position, velocity_end, [0.0, 0.0, 1.0, 1.0]);
        }

        // Draw orientation
        let orientation_end = body.position + Vec2::new(
            body.orientation.cos() * 0.5,
            body.orientation.sin() * 0.5,
        );
        self.renderer.draw_line(body.position, orientation_end, [1.0, 0.0, 0.0, 1.0]);
    }

    pub fn debug_collider(&mut self, body: &super::RigidBody, collider: &super::Collider) {
        match &collider.shape {
            super::CollisionShape::Circle { radius } => {
                self.renderer.draw_circle(body.position, *radius, [1.0, 1.0, 1.0, 1.0]);
            }
            super::CollisionShape::Polygon { vertices } => {
                let world_vertices: Vec<Vec2> = vertices.iter().map(|v| {
                    let cos = body.orientation.cos();
                    let sin = body.orientation.sin();
                    body.position + Vec2::new(
                        v.x * cos - v.y * sin,
                        v.x * sin + v.y * cos,
                    )
                }).collect();

                self.renderer.draw_polygon(world_vertices, [1.0, 1.0, 1.0, 1.0]);
            }
            super::CollisionShape::Edge { start, end } => {
                let cos = body.orientation.cos();
                let sin = body.orientation.sin();
                let world_start = body.position + Vec2::new(
                    start.x * cos - start.y * sin,
                    start.x * sin + start.y * cos,
                );
                let world_end = body.position + Vec2::new(
                    end.x * cos - end.y * sin,
                    end.x * sin + end.y * cos,
                );

                self.renderer.draw_line(world_start, world_end, [1.0, 1.0, 1.0, 1.0]);
            }
        }
    }

    pub fn debug_contact(&mut self, contact: &super::Contact) {
        // Draw contact point
        self.renderer.draw_filled_circle(contact.point, 0.03, [1.0, 0.0, 1.0, 1.0]);

        // Draw contact normal
        let normal_end = contact.point + contact.normal * 0.2;
        self.renderer.draw_arrow(contact.point, normal_end, [1.0, 0.0, 1.0, 1.0]);

        // Draw penetration depth as text
        self.renderer.draw_text(
            contact.point + Vec2::new(0.1, 0.1),
            format!("{:.3}", contact.penetration),
            [1.0, 1.0, 1.0, 1.0],
        );
    }

    pub fn debug_aabb(&mut self, aabb: &tpt_core::AABB2D, color: [f32; 4]) {
        let min = aabb.min;
        let max = aabb.max;

        let vertices = vec![
            Vec2::new(min.x, min.y),
            Vec2::new(max.x, min.y),
            Vec2::new(max.x, max.y),
            Vec2::new(min.x, max.y),
        ];

        self.renderer.draw_polygon(vertices, color);
    }

    pub fn clear(&mut self) {
        self.renderer.clear();
    }

    pub fn renderer(&self) -> &DebugRenderer {
        &self.renderer
    }

    pub fn renderer_mut(&mut self) -> &mut DebugRenderer {
        &mut self.renderer
    }
}

/// Common colors for debugging
pub mod colors {
    pub const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
    pub const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
    pub const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
    pub const YELLOW: [f32; 4] = [1.0, 1.0, 0.0, 1.0];
    pub const MAGENTA: [f32; 4] = [1.0, 0.0, 1.0, 1.0];
    pub const CYAN: [f32; 4] = [0.0, 1.0, 1.0, 1.0];
    pub const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
    pub const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
    pub const GRAY: [f32; 4] = [0.5, 0.5, 0.5, 1.0];
    pub const TRANSPARENT_RED: [f32; 4] = [1.0, 0.0, 0.0, 0.5];
    pub const TRANSPARENT_GREEN: [f32; 4] = [0.0, 1.0, 0.0, 0.5];
    pub const TRANSPARENT_BLUE: [f32; 4] = [0.0, 0.0, 1.0, 0.5];
}
