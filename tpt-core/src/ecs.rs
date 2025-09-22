//! Entity Component System (ECS) framework

use std::any::{Any, TypeId};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use anyhow::{Result, anyhow};

/// Unique identifier for entities
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Entity(u64);

impl Entity {
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    pub fn id(&self) -> u64 {
        self.0
    }
}

impl Default for Entity {
    fn default() -> Self {
        Self(0)
    }
}

/// Trait for components that can be attached to entities
pub trait Component: Any + Send + Sync {}

impl<T: Any + Send + Sync> Component for T {}

/// Storage for components of a specific type
pub struct ComponentStorage {
    components: HashMap<Entity, Box<dyn Any + Send + Sync>>,
}

impl ComponentStorage {
    pub fn new() -> Self {
        Self {
            components: HashMap::new(),
        }
    }

    pub fn insert<T: Component>(&mut self, entity: Entity, component: T) {
        self.components.insert(entity, Box::new(component));
    }

    pub fn get<T: Component>(&self, entity: Entity) -> Option<&T> {
        self.components.get(&entity)?
            .downcast_ref::<T>()
    }

    pub fn get_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut T> {
        self.components.get_mut(&entity)?
            .downcast_mut::<T>()
    }

    pub fn remove<T: Component>(&mut self, entity: Entity) -> Option<T> {
        self.components.remove(&entity)?
            .downcast::<T>()
            .ok()
            .map(|boxed| *boxed)
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.components.contains_key(&entity)
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.components.keys()
    }
}

impl Default for ComponentStorage {
    fn default() -> Self {
        Self::new()
    }
}

/// Query for accessing multiple components
pub struct Query<'a, T> {
    storage: Option<&'a ComponentStorage>,
    _phantom: std::marker::PhantomData<T>,
}

impl<'a, T: Component> Query<'a, T> {
    pub fn new(storage: Option<&'a ComponentStorage>) -> Self {
        Self {
            storage,
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn get(&self, entity: Entity) -> Option<&T> {
        self.storage?.get(entity)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.storage.map(|storage| {
            storage.entities()
                .filter_map(|&entity| {
                    storage.get::<T>(entity)
                        .map(|comp| (entity, comp))
                })
                .collect::<Vec<_>>()
        }).unwrap_or_default().into_iter()
    }
}

/// Mutable query for modifying components
pub struct QueryMut<'a, T> {
    storage: &'a mut ComponentStorage,
    _phantom: std::marker::PhantomData<T>,
}

impl<'a, T: Component> QueryMut<'a, T> {
    pub fn new(storage: &'a mut ComponentStorage) -> Self {
        Self {
            storage,
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn get(&self, entity: Entity) -> Option<&T> {
        self.storage.get(entity)
    }

    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut T> {
        self.storage.get_mut(entity)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Entity, &mut T)> {
        self.storage.components.iter_mut()
            .filter_map(|(&entity, comp)| {
                comp.downcast_mut::<T>()
                    .map(|comp| (entity, comp))
            })
    }
}

/// System trait for updating the world
pub trait System {
    fn update(&mut self, world: &mut World, dt: f64) -> Result<()>;
}

/// Resource that can be shared across systems
pub trait Resource: Any + Send + Sync {}

impl<T: Any + Send + Sync> Resource for T {}

/// The main ECS world
pub struct World {
    next_entity_id: u64,
    component_storages: HashMap<TypeId, ComponentStorage>,
    resources: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
    systems: Vec<Box<dyn System>>,
}

impl World {
    pub fn new() -> Self {
        Self {
            next_entity_id: 0,
            component_storages: HashMap::new(),
            resources: HashMap::new(),
            systems: Vec::new(),
        }
    }

    /// Create a new entity
    pub fn create_entity(&mut self) -> Entity {
        let entity = Entity(self.next_entity_id);
        self.next_entity_id += 1;
        entity
    }

    /// Add a component to an entity
    pub fn add_component<T: Component>(&mut self, entity: Entity, component: T) {
        let type_id = TypeId::of::<T>();
        self.component_storages
            .entry(type_id)
            .or_insert_with(ComponentStorage::new)
            .insert(entity, component);
    }

    /// Get a component from an entity
    pub fn get_component<T: Component>(&self, entity: Entity) -> Option<&T> {
        let type_id = TypeId::of::<T>();
        self.component_storages.get(&type_id)?
            .get(entity)
    }

    /// Get a mutable component from an entity
    pub fn get_component_mut<T: Component>(&mut self, entity: Entity) -> Option<&mut T> {
        let type_id = TypeId::of::<T>();
        self.component_storages.get_mut(&type_id)?
            .get_mut(entity)
    }

    /// Remove a component from an entity
    pub fn remove_component<T: Component>(&mut self, entity: Entity) -> Option<T> {
        let type_id = TypeId::of::<T>();
        self.component_storages.get_mut(&type_id)?
            .remove(entity)
    }

    /// Query components
    pub fn query<T: Component>(&self) -> Query<T> {
        let type_id = TypeId::of::<T>();
        let storage = self.component_storages.get(&type_id);
        Query::new(storage)
    }

    /// Query components mutably
    pub fn query_mut<T: Component>(&mut self) -> QueryMut<T> {
        let type_id = TypeId::of::<T>();
        let storage = self.component_storages.entry(type_id)
            .or_insert_with(ComponentStorage::new);
        QueryMut::new(storage)
    }

    /// Add a resource
    pub fn add_resource<T: Resource>(&mut self, resource: T) {
        let type_id = TypeId::of::<T>();
        self.resources.insert(type_id, Box::new(resource));
    }

    /// Get a resource
    pub fn get_resource<T: Resource>(&self) -> Option<&T> {
        let type_id = TypeId::of::<T>();
        self.resources.get(&type_id)?
            .downcast_ref::<T>()
    }

    /// Get a mutable resource
    pub fn get_resource_mut<T: Resource>(&mut self) -> Option<&mut T> {
        let type_id = TypeId::of::<T>();
        self.resources.get_mut(&type_id)?
            .downcast_mut::<T>()
    }

    /// Add a system
    pub fn add_system(&mut self, system: Box<dyn System>) {
        self.systems.push(system);
    }

    /// Update all systems
    pub fn update(&mut self, dt: f64) -> Result<()> {
        // Take systems out to avoid borrowing issues
        let mut systems = std::mem::take(&mut self.systems);
        for system in &mut systems {
            system.update(self, dt)?;
        }
        // Put systems back
        self.systems = systems;
        Ok(())
    }

    /// Get the number of entities
    pub fn entity_count(&self) -> usize {
        self.next_entity_id as usize
    }

    /// Get the number of components of a specific type
    pub fn component_count<T: Component>(&self) -> usize {
        let type_id = TypeId::of::<T>();
        self.component_storages.get(&type_id)
            .map(|storage| storage.components.len())
            .unwrap_or(0)
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}
