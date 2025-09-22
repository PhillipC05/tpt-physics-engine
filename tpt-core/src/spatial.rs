//! Spatial partitioning data structures for efficient collision detection and physics queries

use crate::{Vec2, Vec3, AABB, AABB2D};
use std::collections::HashSet;

/// Trait for objects that can be spatially partitioned
pub trait SpatialObject {
    fn get_bounds(&self) -> AABB;
    fn get_id(&self) -> usize;
}

/// 2D spatial object trait
pub trait SpatialObject2D {
    fn get_bounds(&self) -> AABB2D;
    fn get_id(&self) -> usize;
}

/// Bounding Volume Hierarchy (BVH) node
#[derive(Debug, Clone)]
pub struct BVHNode<T> {
    pub bounds: AABB,
    pub objects: Vec<T>,
    pub children: Option<Box<(BVHNode<T>, BVHNode<T>)>>,
}

impl<T: SpatialObject + Clone> BVHNode<T> {
    pub fn new() -> Self {
        Self {
            bounds: AABB::new(Vec3::zeros(), Vec3::zeros()),
            objects: Vec::new(),
            children: None,
        }
    }

    pub fn is_leaf(&self) -> bool {
        self.children.is_none()
    }

    pub fn count_objects(&self) -> usize {
        if self.is_leaf() {
            self.objects.len()
        } else {
            if let Some(ref children) = self.children {
                children.0.count_objects() + children.1.count_objects()
            } else {
                0
            }
        }
    }
}

/// Bounding Volume Hierarchy for 3D spatial partitioning
#[derive(Debug)]
pub struct BVH<T: SpatialObject + Clone> {
    root: Option<BVHNode<T>>,
    max_objects_per_leaf: usize,
}

impl<T: SpatialObject + Clone> BVH<T> {
    pub fn new(max_objects_per_leaf: usize) -> Self {
        Self {
            root: None,
            max_objects_per_leaf,
        }
    }

    pub fn insert(&mut self, object: T) {
        if self.root.is_none() {
            let mut node = BVHNode::new();
            node.objects.push(object.clone());
            node.bounds = object.get_bounds();
            self.root = Some(node);
            return;
        }

        // Take the root temporarily to avoid borrowing issues
        if let Some(mut root) = self.root.take() {
            self.insert_into_node(&mut root, object);
            self.root = Some(root);
        }
    }

    fn insert_into_node(&mut self, node: &mut BVHNode<T>, object: T) {
        // Update node bounds
        node.bounds = node.bounds.union(&object.get_bounds());

        if node.is_leaf() {
            node.objects.push(object.clone());

            // Check if we need to split
            if node.objects.len() > self.max_objects_per_leaf {
                self.split_node(node);
            }
        } else {
            // Insert into appropriate child
            if let Some(ref mut children) = node.children {
                let obj_bounds = object.get_bounds();
                let left_enlargement = children.0.bounds.union(&obj_bounds).volume() - children.0.bounds.volume();
                let right_enlargement = children.1.bounds.union(&obj_bounds).volume() - children.1.bounds.volume();

                if left_enlargement < right_enlargement {
                    self.insert_into_node(&mut children.0, object);
                } else {
                    self.insert_into_node(&mut children.1, object);
                }
            }
        }
    }

    fn split_node(&mut self, node: &mut BVHNode<T>) {
        // Find the longest axis
        let size = node.bounds.max - node.bounds.min;
        let axis = if size.x > size.y && size.x > size.z {
            0 // X axis
        } else if size.y > size.z {
            1 // Y axis
        } else {
            2 // Z axis
        };

        // Sort objects along the chosen axis
        node.objects.sort_by(|a, b| {
            let a_center = a.get_bounds().center();
            let b_center = b.get_bounds().center();
            match axis {
                0 => a_center.x.partial_cmp(&b_center.x).unwrap(),
                1 => a_center.y.partial_cmp(&b_center.y).unwrap(),
                _ => a_center.z.partial_cmp(&b_center.z).unwrap(),
            }
        });

        // Split objects
        let mid = node.objects.len() / 2;
        let right_objects = node.objects.split_off(mid);
        let left_objects = std::mem::take(&mut node.objects);

        // Create child nodes
        let mut left_node = BVHNode::new();
        let mut right_node = BVHNode::new();

        for obj in left_objects {
            if left_node.objects.is_empty() {
                left_node.bounds = obj.get_bounds();
            } else {
                left_node.bounds = left_node.bounds.union(&obj.get_bounds());
            }
            left_node.objects.push(obj);
        }

        for obj in right_objects {
            if right_node.objects.is_empty() {
                right_node.bounds = obj.get_bounds();
            } else {
                right_node.bounds = right_node.bounds.union(&obj.get_bounds());
            }
            right_node.objects.push(obj);
        }

        node.children = Some(Box::new((left_node, right_node)));
    }

    pub fn query(&self, bounds: &AABB) -> Vec<&T> {
        let mut result = Vec::new();
        if let Some(ref root) = self.root {
            self.query_node(root, bounds, &mut result);
        }
        result
    }

    fn query_node<'a>(&'a self, node: &'a BVHNode<T>, bounds: &AABB, result: &mut Vec<&'a T>) {
        if !node.bounds.intersects(bounds) {
            return;
        }

        if node.is_leaf() {
            for obj in &node.objects {
                if obj.get_bounds().intersects(bounds) {
                    result.push(obj);
                }
            }
        } else {
            if let Some(ref children) = node.children {
                self.query_node(&children.0, bounds, result);
                self.query_node(&children.1, bounds, result);
            }
        }
    }

    pub fn find_potential_collisions(&self) -> Vec<(usize, usize)> {
        let mut pairs = HashSet::new();
        if let Some(ref root) = self.root {
            self.find_pairs_in_node(root, &mut pairs);
        }

        pairs.into_iter().collect()
    }

    fn find_pairs_in_node(&self, node: &BVHNode<T>, pairs: &mut HashSet<(usize, usize)>) {
        if node.is_leaf() {
            // Check all pairs within this leaf
            for i in 0..node.objects.len() {
                for j in (i + 1)..node.objects.len() {
                    let id_a = node.objects[i].get_id();
                    let id_b = node.objects[j].get_id();
                    if node.objects[i].get_bounds().intersects(&node.objects[j].get_bounds()) {
                        let pair = if id_a < id_b { (id_a, id_b) } else { (id_b, id_a) };
                        pairs.insert(pair);
                    }
                }
            }
        } else {
            if let Some(ref children) = node.children {
                // Check pairs between left and right children
                self.find_pairs_between_nodes(&children.0, &children.1, pairs);

                // Recursively check within each child
                self.find_pairs_in_node(&children.0, pairs);
                self.find_pairs_in_node(&children.1, pairs);
            }
        }
    }

    fn find_pairs_between_nodes(&self, left: &BVHNode<T>, right: &BVHNode<T>, pairs: &mut HashSet<(usize, usize)>) {
        if !left.bounds.intersects(&right.bounds) {
            return;
        }

        if left.is_leaf() && right.is_leaf() {
            // Check all pairs between the two leaves
            for obj_a in &left.objects {
                for obj_b in &right.objects {
                    let id_a = obj_a.get_id();
                    let id_b = obj_b.get_id();
                    if obj_a.get_bounds().intersects(&obj_b.get_bounds()) {
                        let pair = if id_a < id_b { (id_a, id_b) } else { (id_b, id_a) };
                        pairs.insert(pair);
                    }
                }
            }
        } else if left.is_leaf() {
            if let Some(ref right_children) = right.children {
                self.find_pairs_between_nodes(left, &right_children.0, pairs);
                self.find_pairs_between_nodes(left, &right_children.1, pairs);
            }
        } else if right.is_leaf() {
            if let Some(ref left_children) = left.children {
                self.find_pairs_between_nodes(&left_children.0, right, pairs);
                self.find_pairs_between_nodes(&left_children.1, right, pairs);
            }
        } else {
            if let (Some(ref left_children), Some(ref right_children)) = (&left.children, &right.children) {
                self.find_pairs_between_nodes(&left_children.0, &right_children.0, pairs);
                self.find_pairs_between_nodes(&left_children.0, &right_children.1, pairs);
                self.find_pairs_between_nodes(&left_children.1, &right_children.0, pairs);
                self.find_pairs_between_nodes(&left_children.1, &right_children.1, pairs);
            }
        }
    }

    pub fn clear(&mut self) {
        self.root = None;
    }

    pub fn rebuild(&mut self, objects: Vec<T>) {
        self.clear();
        for obj in objects {
            self.insert(obj);
        }
    }
}

/// Octree node for 3D spatial partitioning
#[derive(Debug, Clone)]
pub struct OctreeNode<T> {
    pub bounds: AABB,
    pub objects: Vec<T>,
    pub children: Option<Box<[OctreeNode<T>; 8]>>,
}

impl<T: SpatialObject + Clone> OctreeNode<T> {
    pub fn new(bounds: AABB) -> Self {
        Self {
            bounds,
            objects: Vec::new(),
            children: None,
        }
    }

    pub fn is_leaf(&self) -> bool {
        self.children.is_none()
    }
}

/// Octree for 3D spatial partitioning
#[derive(Debug)]
pub struct Octree<T: SpatialObject + Clone> {
    root: Option<OctreeNode<T>>,
    max_objects_per_node: usize,
    max_depth: usize,
}

impl<T: SpatialObject + Clone> Octree<T> {
    pub fn new(bounds: AABB, max_objects_per_node: usize, max_depth: usize) -> Self {
        Self {
            root: Some(OctreeNode::new(bounds)),
            max_objects_per_node,
            max_depth,
        }
    }

    pub fn insert(&mut self, object: T) {
        if let Some(mut root) = self.root.take() {
            self.insert_into_node(&mut root, object, 0);
            self.root = Some(root);
        }
    }

    fn insert_into_node(&mut self, node: &mut OctreeNode<T>, object: T, depth: usize) {
        if !node.bounds.contains_bounds(&object.get_bounds()) {
            return; // Object doesn't fit in this node
        }

        if node.is_leaf() {
            node.objects.push(object.clone());

            // Check if we need to split
            if node.objects.len() > self.max_objects_per_node && depth < self.max_depth {
                self.split_node(node, depth);
            }
        } else {
            // Insert into appropriate child
            if let Some(ref mut children) = node.children {
                let obj_center = object.get_bounds().center();
                let node_center = node.bounds.center();

                let child_index = self.get_child_index(obj_center, node_center);
                self.insert_into_node(&mut children[child_index], object, depth + 1);
            }
        }
    }

    fn split_node(&mut self, node: &mut OctreeNode<T>, depth: usize) {
        let center = node.bounds.center();
        let half_size = (node.bounds.max - node.bounds.min) * 0.5;

        let children = [
            // Bottom-front-left
            OctreeNode::new(AABB::new(
                Vec3::new(node.bounds.min.x, node.bounds.min.y, node.bounds.min.z),
                Vec3::new(center.x, center.y, center.z),
            )),
            // Bottom-front-right
            OctreeNode::new(AABB::new(
                Vec3::new(center.x, node.bounds.min.y, node.bounds.min.z),
                Vec3::new(node.bounds.max.x, center.y, center.z),
            )),
            // Bottom-back-left
            OctreeNode::new(AABB::new(
                Vec3::new(node.bounds.min.x, node.bounds.min.y, center.z),
                Vec3::new(center.x, center.y, node.bounds.max.z),
            )),
            // Bottom-back-right
            OctreeNode::new(AABB::new(
                Vec3::new(center.x, node.bounds.min.y, center.z),
                Vec3::new(node.bounds.max.x, center.y, node.bounds.max.z),
            )),
            // Top-front-left
            OctreeNode::new(AABB::new(
                Vec3::new(node.bounds.min.x, center.y, node.bounds.min.z),
                Vec3::new(center.x, node.bounds.max.y, center.z),
            )),
            // Top-front-right
            OctreeNode::new(AABB::new(
                Vec3::new(center.x, center.y, node.bounds.min.z),
                Vec3::new(node.bounds.max.x, node.bounds.max.y, center.z),
            )),
            // Top-back-left
            OctreeNode::new(AABB::new(
                Vec3::new(node.bounds.min.x, center.y, center.z),
                Vec3::new(center.x, node.bounds.max.y, node.bounds.max.z),
            )),
            // Top-back-right
            OctreeNode::new(AABB::new(
                Vec3::new(center.x, center.y, center.z),
                Vec3::new(node.bounds.max.x, node.bounds.max.y, node.bounds.max.z),
            )),
        ];

        node.children = Some(Box::new(children));

        // Reinsert objects into children
        let objects = std::mem::take(&mut node.objects);
        if let Some(ref mut children) = node.children {
            for obj in objects {
                let obj_center = obj.get_bounds().center();
                let child_index = self.get_child_index(obj_center, center);
                self.insert_into_node(&mut children[child_index], obj, depth + 1);
            }
        }
    }

    fn get_child_index(&self, point: Vec3, center: Vec3) -> usize {
        let x = if point.x > center.x { 1 } else { 0 };
        let y = if point.y > center.y { 1 } else { 0 };
        let z = if point.z > center.z { 1 } else { 0 };

        (x << 2) | (y << 1) | z
    }

    pub fn query(&self, bounds: &AABB) -> Vec<&T> {
        let mut result = Vec::new();
        if let Some(ref root) = self.root {
            self.query_node(root, bounds, &mut result);
        }
        result
    }

    fn query_node<'a>(&'a self, node: &'a OctreeNode<T>, bounds: &AABB, result: &mut Vec<&'a T>) {
        if !node.bounds.intersects(bounds) {
            return;
        }

        if node.is_leaf() {
            for obj in &node.objects {
                if obj.get_bounds().intersects(bounds) {
                    result.push(obj);
                }
            }
        } else {
            if let Some(ref children) = node.children {
                for child in children.iter() {
                    self.query_node(child, bounds, result);
                }
            }
        }
    }

    pub fn find_potential_collisions(&self) -> Vec<(usize, usize)> {
        let mut pairs = HashSet::new();
        if let Some(ref root) = self.root {
            self.find_pairs_in_node(root, &mut pairs);
        }

        pairs.into_iter().collect()
    }

    fn find_pairs_in_node(&self, node: &OctreeNode<T>, pairs: &mut HashSet<(usize, usize)>) {
        if node.is_leaf() {
            // Check all pairs within this leaf
            for i in 0..node.objects.len() {
                for j in (i + 1)..node.objects.len() {
                    let id_a = node.objects[i].get_id();
                    let id_b = node.objects[j].get_id();
                    if node.objects[i].get_bounds().intersects(&node.objects[j].get_bounds()) {
                        let pair = if id_a < id_b { (id_a, id_b) } else { (id_b, id_a) };
                        pairs.insert(pair);
                    }
                }
            }
        } else {
            if let Some(ref children) = node.children {
                // Check pairs between all child combinations
                for i in 0..8 {
                    for j in (i + 1)..8 {
                        self.find_pairs_between_nodes(&children[i], &children[j], pairs);
                    }
                    // Also check within each child
                    self.find_pairs_in_node(&children[i], pairs);
                }
            }
        }
    }

    fn find_pairs_between_nodes(&self, node_a: &OctreeNode<T>, node_b: &OctreeNode<T>, pairs: &mut HashSet<(usize, usize)>) {
        if !node_a.bounds.intersects(&node_b.bounds) {
            return;
        }

        if node_a.is_leaf() && node_b.is_leaf() {
            // Check all pairs between the two leaves
            for obj_a in &node_a.objects {
                for obj_b in &node_b.objects {
                    let id_a = obj_a.get_id();
                    let id_b = obj_b.get_id();
                    if obj_a.get_bounds().intersects(&obj_b.get_bounds()) {
                        let pair = if id_a < id_b { (id_a, id_b) } else { (id_b, id_a) };
                        pairs.insert(pair);
                    }
                }
            }
        } else if node_a.is_leaf() {
            if let Some(ref children_b) = node_b.children {
                for child_b in children_b.iter() {
                    self.find_pairs_between_nodes(node_a, child_b, pairs);
                }
            }
        } else if node_b.is_leaf() {
            if let Some(ref children_a) = node_a.children {
                for child_a in children_a.iter() {
                    self.find_pairs_between_nodes(child_a, node_b, pairs);
                }
            }
        } else {
            if let (Some(ref children_a), Some(ref children_b)) = (&node_a.children, &node_b.children) {
                for child_a in children_a.iter() {
                    for child_b in children_b.iter() {
                        self.find_pairs_between_nodes(child_a, child_b, pairs);
                    }
                }
            }
        }
    }

    pub fn clear(&mut self) {
        let bounds = self.root.as_ref().map(|r| r.bounds.clone()).unwrap_or(AABB::new(Vec3::zeros(), Vec3::zeros()));
        self.root = Some(OctreeNode::new(bounds));
    }
}

/// Quadtree node for 2D spatial partitioning
#[derive(Debug, Clone)]
pub struct QuadtreeNode<T> {
    pub bounds: AABB2D,
    pub objects: Vec<T>,
    pub children: Option<Box<[QuadtreeNode<T>; 4]>>,
}

impl<T: SpatialObject2D + Clone> QuadtreeNode<T> {
    pub fn new(bounds: AABB2D) -> Self {
        Self {
            bounds,
            objects: Vec::new(),
            children: None,
        }
    }

    pub fn is_leaf(&self) -> bool {
        self.children.is_none()
    }
}

/// Quadtree for 2D spatial partitioning
#[derive(Debug)]
pub struct Quadtree<T: SpatialObject2D + Clone> {
    root: Option<QuadtreeNode<T>>,
    max_objects_per_node: usize,
    max_depth: usize,
}

impl<T: SpatialObject2D + Clone> Quadtree<T> {
    pub fn new(bounds: AABB2D, max_objects_per_node: usize, max_depth: usize) -> Self {
        Self {
            root: Some(QuadtreeNode::new(bounds)),
            max_objects_per_node,
            max_depth,
        }
    }

    pub fn insert(&mut self, object: T) {
        if let Some(mut root) = self.root.take() {
            self.insert_into_node(&mut root, object, 0);
            self.root = Some(root);
        }
    }

    fn insert_into_node(&mut self, node: &mut QuadtreeNode<T>, object: T, depth: usize) {
        if !node.bounds.contains_bounds(&object.get_bounds()) {
            return; // Object doesn't fit in this node
        }

        if node.is_leaf() {
            node.objects.push(object.clone());

            // Check if we need to split
            if node.objects.len() > self.max_objects_per_node && depth < self.max_depth {
                self.split_node(node, depth);
            }
        } else {
            // Insert into appropriate child
            if let Some(ref mut children) = node.children {
                let obj_center = object.get_bounds().center();
                let node_center = node.bounds.center();

                let child_index = self.get_child_index(obj_center, node_center);
                self.insert_into_node(&mut children[child_index], object, depth + 1);
            }
        }
    }

    fn split_node(&mut self, node: &mut QuadtreeNode<T>, depth: usize) {
        let center = node.bounds.center();
        let half_size = (node.bounds.max - node.bounds.min) * 0.5;

        let children = [
            // Bottom-left
            QuadtreeNode::new(AABB2D::new(
                Vec2::new(node.bounds.min.x, node.bounds.min.y),
                Vec2::new(center.x, center.y),
            )),
            // Bottom-right
            QuadtreeNode::new(AABB2D::new(
                Vec2::new(center.x, node.bounds.min.y),
                Vec2::new(node.bounds.max.x, center.y),
            )),
            // Top-left
            QuadtreeNode::new(AABB2D::new(
                Vec2::new(node.bounds.min.x, center.y),
                Vec2::new(center.x, node.bounds.max.y),
            )),
            // Top-right
            QuadtreeNode::new(AABB2D::new(
                Vec2::new(center.x, center.y),
                Vec2::new(node.bounds.max.x, node.bounds.max.y),
            )),
        ];

        node.children = Some(Box::new(children));

        // Reinsert objects into children
        let objects = std::mem::take(&mut node.objects);
        if let Some(ref mut children) = node.children {
            for obj in objects {
                let obj_center = obj.get_bounds().center();
                let child_index = self.get_child_index(obj_center, center);
                self.insert_into_node(&mut children[child_index], obj, depth + 1);
            }
        }
    }

    fn get_child_index(&self, point: Vec2, center: Vec2) -> usize {
        let x = if point.x > center.x { 1 } else { 0 };
        let y = if point.y > center.y { 1 } else { 0 };

        (y << 1) | x
    }

    pub fn query(&self, bounds: &AABB2D) -> Vec<&T> {
        let mut result = Vec::new();
        if let Some(ref root) = self.root {
            self.query_node(root, bounds, &mut result);
        }
        result
    }

    fn query_node<'a>(&'a self, node: &'a QuadtreeNode<T>, bounds: &AABB2D, result: &mut Vec<&'a T>) {
        if !node.bounds.intersects(bounds) {
            return;
        }

        if node.is_leaf() {
            for obj in &node.objects {
                if obj.get_bounds().intersects(bounds) {
                    result.push(obj);
                }
            }
        } else {
            if let Some(ref children) = node.children {
                for child in children.iter() {
                    self.query_node(child, bounds, result);
                }
            }
        }
    }

    pub fn find_potential_collisions(&self) -> Vec<(usize, usize)> {
        let mut pairs = HashSet::new();
        if let Some(ref root) = self.root {
            self.find_pairs_in_node(root, &mut pairs);
        }

        pairs.into_iter().collect()
    }

    fn find_pairs_in_node(&self, node: &QuadtreeNode<T>, pairs: &mut HashSet<(usize, usize)>) {
        if node.is_leaf() {
            // Check all pairs within this leaf
            for i in 0..node.objects.len() {
                for j in (i + 1)..node.objects.len() {
                    let id_a = node.objects[i].get_id();
                    let id_b = node.objects[j].get_id();
                    if node.objects[i].get_bounds().intersects(&node.objects[j].get_bounds()) {
                        let pair = if id_a < id_b { (id_a, id_b) } else { (id_b, id_a) };
                        pairs.insert(pair);
                    }
                }
            }
        } else {
            if let Some(ref children) = node.children {
                // Check pairs between all child combinations
                for i in 0..4 {
                    for j in (i + 1)..4 {
                        self.find_pairs_between_nodes(&children[i], &children[j], pairs);
                    }
                    // Also check within each child
                    self.find_pairs_in_node(&children[i], pairs);
                }
            }
        }
    }

    fn find_pairs_between_nodes(&self, node_a: &QuadtreeNode<T>, node_b: &QuadtreeNode<T>, pairs: &mut HashSet<(usize, usize)>) {
        if !node_a.bounds.intersects(&node_b.bounds) {
            return;
        }

        if node_a.is_leaf() && node_b.is_leaf() {
            // Check all pairs between the two leaves
            for obj_a in &node_a.objects {
                for obj_b in &node_b.objects {
                    let id_a = obj_a.get_id();
                    let id_b = obj_b.get_id();
                    if obj_a.get_bounds().intersects(&obj_b.get_bounds()) {
                        let pair = if id_a < id_b { (id_a, id_b) } else { (id_b, id_a) };
                        pairs.insert(pair);
                    }
                }
            }
        } else if node_a.is_leaf() {
            if let Some(ref children_b) = node_b.children {
                for child_b in children_b.iter() {
                    self.find_pairs_between_nodes(node_a, child_b, pairs);
                }
            }
        } else if node_b.is_leaf() {
            if let Some(ref children_a) = node_a.children {
                for child_a in children_a.iter() {
                    self.find_pairs_between_nodes(child_a, node_b, pairs);
                }
            }
        } else {
            if let (Some(ref children_a), Some(ref children_b)) = (&node_a.children, &node_b.children) {
                for child_a in children_a.iter() {
                    for child_b in children_b.iter() {
                        self.find_pairs_between_nodes(child_a, child_b, pairs);
                    }
                }
            }
        }
    }

    pub fn clear(&mut self) {
        let bounds = self.root.as_ref().map(|r| r.bounds.clone()).unwrap_or(AABB2D::new(Vec2::zeros(), Vec2::zeros()));
        self.root = Some(QuadtreeNode::new(bounds));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct TestObject {
        id: usize,
        bounds: AABB,
    }

    impl SpatialObject for TestObject {
        fn get_bounds(&self) -> AABB {
            self.bounds
        }

        fn get_id(&self) -> usize {
            self.id
        }
    }

    #[test]
    fn test_bvh_insertion_and_query() {
        let mut bvh = BVH::new(2);

        let obj1 = TestObject {
            id: 0,
            bounds: AABB::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
        };

        let obj2 = TestObject {
            id: 1,
            bounds: AABB::new(Vec3::new(2.0, 2.0, 2.0), Vec3::new(3.0, 3.0, 3.0)),
        };

        bvh.insert(obj1.clone());
        bvh.insert(obj2.clone());

        let query_bounds = AABB::new(Vec3::new(-0.5, -0.5, -0.5), Vec3::new(1.5, 1.5, 1.5));
        let results = bvh.query(&query_bounds);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].get_id(), 0);
    }

    #[test]
    fn test_octree_insertion_and_query() {
        let bounds = AABB::new(Vec3::new(-10.0, -10.0, -10.0), Vec3::new(10.0, 10.0, 10.0));
        let mut octree = Octree::new(bounds, 2, 5);

        let obj1 = TestObject {
            id: 0,
            bounds: AABB::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
        };

        octree.insert(obj1.clone());

        let query_bounds = AABB::new(Vec3::new(-0.5, -0.5, -0.5), Vec3::new(1.5, 1.5, 1.5));
        let results = octree.query(&query_bounds);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].get_id(), 0);
    }
}
