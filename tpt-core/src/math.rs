//! Mathematics utilities for the physics engine

use nalgebra::{Vector2, Vector3, Matrix3, Matrix4, Quaternion, UnitQuaternion};
use serde::{Serialize, Deserialize};

/// 2D vector type
pub type Vec2 = Vector2<f64>;

/// 3D vector type
pub type Vec3 = Vector3<f64>;

/// 2D point type (alias for Vec2)
pub type Point2 = Vec2;

/// 3D point type (alias for Vec3)
pub type Point3 = Vec3;

/// 2x2 matrix for 2D transformations
pub type Mat2 = Matrix3<f64>; // Note: nalgebra uses Matrix3 for 2x2 matrices

/// 3x3 matrix for 2D transformations
pub type Mat3 = Matrix3<f64>;

/// 4x4 matrix for 3D transformations
pub type Mat4 = Matrix4<f64>;

/// Quaternion for 3D rotations
pub type Quat = UnitQuaternion<f64>;

/// Common mathematical constants
pub mod constants {
    pub const PI: f64 = std::f64::consts::PI;
    pub const TWO_PI: f64 = 2.0 * PI;
    pub const HALF_PI: f64 = PI / 2.0;
    pub const EPSILON: f64 = 1e-6;
}

/// Utility functions for vectors
pub mod vec_utils {
    use super::*;

    /// Check if two vectors are approximately equal
    pub fn approx_eq(a: &Vec3, b: &Vec3, epsilon: f64) -> bool {
        (a - b).magnitude() < epsilon
    }

    /// Clamp vector magnitude
    pub fn clamp_magnitude(v: &Vec3, max_magnitude: f64) -> Vec3 {
        let mag = v.magnitude();
        if mag > max_magnitude {
            v.normalize() * max_magnitude
        } else {
            *v
        }
    }

    /// Project vector onto plane defined by normal
    pub fn project_onto_plane(v: &Vec3, normal: &Vec3) -> Vec3 {
        v - normal * v.dot(normal)
    }
}

/// Axis-aligned bounding box
#[derive(Debug, Clone)]
pub struct AABB {
    pub min: Vec3,
    pub max: Vec3,
}

impl AABB {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn extents(&self) -> Vec3 {
        (self.max - self.min) * 0.5
    }

    pub fn contains_point(&self, point: &Vec3) -> bool {
        point.x >= self.min.x && point.x <= self.max.x &&
        point.y >= self.min.y && point.y <= self.max.y &&
        point.z >= self.min.z && point.z <= self.max.z
    }

    pub fn intersects(&self, other: &AABB) -> bool {
        self.min.x <= other.max.x && self.max.x >= other.min.x &&
        self.min.y <= other.max.y && self.max.y >= other.min.y &&
        self.min.z <= other.max.z && self.max.z >= other.min.z
    }

    /// Union of two AABBs
    pub fn union(&self, other: &AABB) -> AABB {
        AABB {
            min: Vec3::new(
                self.min.x.min(other.min.x),
                self.min.y.min(other.min.y),
                self.min.z.min(other.min.z),
            ),
            max: Vec3::new(
                self.max.x.max(other.max.x),
                self.max.y.max(other.max.y),
                self.max.z.max(other.max.z),
            ),
        }
    }

    /// Volume of the AABB
    pub fn volume(&self) -> f64 {
        let size = self.max - self.min;
        size.x * size.y * size.z
    }

    /// Check if this AABB contains another AABB
    pub fn contains_bounds(&self, other: &AABB) -> bool {
        other.min.x >= self.min.x && other.max.x <= self.max.x &&
        other.min.y >= self.min.y && other.max.y <= self.max.y &&
        other.min.z >= self.min.z && other.max.z <= self.max.z
    }
}

/// Bounding sphere (3D)
#[derive(Debug, Clone)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64) -> Self {
        Self { center, radius }
    }

    pub fn contains_point(&self, point: &Vec3) -> bool {
        (point - self.center).magnitude_squared() <= self.radius * self.radius
    }

    pub fn intersects(&self, other: &Sphere) -> bool {
        let distance_squared = (self.center - other.center).magnitude_squared();
        let radius_sum = self.radius + other.radius;
        distance_squared <= radius_sum * radius_sum
    }
}

/// 2D axis-aligned bounding box
#[derive(Debug, Clone)]
pub struct AABB2D {
    pub min: Vec2,
    pub max: Vec2,
}

impl AABB2D {
    pub fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }

    pub fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    pub fn extents(&self) -> Vec2 {
        (self.max - self.min) * 0.5
    }

    pub fn contains_point(&self, point: &Vec2) -> bool {
        point.x >= self.min.x && point.x <= self.max.x &&
        point.y >= self.min.y && point.y <= self.max.y
    }

    pub fn intersects(&self, other: &AABB2D) -> bool {
        self.min.x <= other.max.x && self.max.x >= other.min.x &&
        self.min.y <= other.max.y && self.max.y >= other.min.y
    }

    /// Check if this AABB2D contains another AABB2D
    pub fn contains_bounds(&self, other: &AABB2D) -> bool {
        other.min.x >= self.min.x && other.max.x <= self.max.x &&
        other.min.y >= self.min.y && other.max.y <= self.max.y
    }
}

/// 2D bounding circle
#[derive(Debug, Clone)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f64,
}

impl Circle {
    pub fn new(center: Vec2, radius: f64) -> Self {
        Self { center, radius }
    }

    pub fn contains_point(&self, point: &Vec2) -> bool {
        (point - self.center).magnitude_squared() <= self.radius * self.radius
    }

    pub fn intersects(&self, other: &Circle) -> bool {
        let distance_squared = (self.center - other.center).magnitude_squared();
        let radius_sum = self.radius + other.radius;
        distance_squared <= radius_sum * radius_sum
    }
}
