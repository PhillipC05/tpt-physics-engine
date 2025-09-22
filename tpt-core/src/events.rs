//! Event system for physics interactions and notifications

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::any::{Any, TypeId};
use crate::math::Vec3;

/// Unique identifier for event types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventType(TypeId);

impl EventType {
    pub fn of<T: 'static>() -> Self {
        Self(TypeId::of::<T>())
    }
}

/// Base trait for all physics events
pub trait PhysicsEvent: Any + Send + Sync {
    fn event_type(&self) -> EventType;
    fn as_any(&self) -> &dyn Any;
}

impl<T: 'static + Send + Sync> PhysicsEvent for T {
    fn event_type(&self) -> EventType {
        EventType::of::<T>()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Collision event data
#[derive(Debug, Clone)]
pub struct CollisionEvent {
    pub entity_a: usize,
    pub entity_b: usize,
    pub contact_points: Vec<ContactPoint>,
    pub relative_velocity: f64,
    pub impulse: f64,
}

#[derive(Debug, Clone)]
pub struct ContactPoint {
    pub point: Vec3,
    pub normal: Vec3,
    pub penetration: f64,
    pub friction: f64,
    pub restitution: f64,
}

/// Trigger event data (for trigger colliders)
#[derive(Debug, Clone)]
pub struct TriggerEvent {
    pub trigger_entity: usize,
    pub other_entity: usize,
    pub event_type: TriggerEventType,
}

#[derive(Debug, Clone)]
pub enum TriggerEventType {
    Enter,
    Stay,
    Exit,
}

/// Particle event data
#[derive(Debug, Clone)]
pub struct ParticleEvent {
    pub particle_system_id: usize,
    pub particle_id: usize,
    pub event_type: ParticleEventType,
    pub position: Vec3,
    pub velocity: Vec3,
}

#[derive(Debug, Clone)]
pub enum ParticleEventType {
    Spawned,
    Destroyed,
    Collision { other_entity: usize },
}

/// Soft body event data
#[derive(Debug, Clone)]
pub struct SoftBodyEvent {
    pub soft_body_id: usize,
    pub event_type: SoftBodyEventType,
}

#[derive(Debug, Clone)]
pub enum SoftBodyEventType {
    Torn { tear_point: Vec3 },
    Compressed { compression_ratio: f64 },
    Stretched { stretch_ratio: f64 },
}

/// Fluid event data
#[derive(Debug, Clone)]
pub struct FluidEvent {
    pub fluid_system_id: usize,
    pub event_type: FluidEventType,
}

#[derive(Debug, Clone)]
pub enum FluidEventType {
    ParticleCountChanged { new_count: usize },
    BoundaryCollision { particle_id: usize },
    PhaseChange { from_phase: String, to_phase: String },
}

/// Constraint event data
#[derive(Debug, Clone)]
pub struct ConstraintEvent {
    pub constraint_id: usize,
    pub event_type: ConstraintEventType,
}

#[derive(Debug, Clone)]
pub enum ConstraintEventType {
    Broken { break_force: f64 },
    Stressed { stress_ratio: f64 },
    Relaxed,
}

/// Physics simulation event data
#[derive(Debug, Clone)]
pub struct SimulationEvent {
    pub event_type: SimulationEventType,
    pub timestamp: f64,
    pub data: SimulationEventData,
}

#[derive(Debug, Clone)]
pub enum SimulationEventType {
    Started,
    Paused,
    Resumed,
    Stopped,
    TimeStepCompleted,
    Error,
}

#[derive(Debug, Clone)]
pub enum SimulationEventData {
    None,
    TimeStep { dt: f64, substeps: usize },
    Error { message: String },
}

/// Event listener trait
pub trait EventListener: Send + Sync {
    fn on_event(&self, event: &dyn PhysicsEvent);
    fn get_event_name(&self, event_type: EventType) -> &'static str {
        // This is a simplified implementation. In practice, you'd maintain
        // a registry of event type names.
        if event_type == EventType::of::<CollisionEvent>() {
            "CollisionEvent"
        } else if event_type == EventType::of::<TriggerEvent>() {
            "TriggerEvent"
        } else if event_type == EventType::of::<ParticleEvent>() {
            "ParticleEvent"
        } else if event_type == EventType::of::<SoftBodyEvent>() {
            "SoftBodyEvent"
        } else if event_type == EventType::of::<FluidEvent>() {
            "FluidEvent"
        } else if event_type == EventType::of::<ConstraintEvent>() {
            "ConstraintEvent"
        } else if event_type == EventType::of::<SimulationEvent>() {
            "SimulationEvent"
        } else {
            "UnknownEvent"
        }
    }
}

/// Event dispatcher for managing and distributing physics events
pub struct EventDispatcher {
    listeners: HashMap<EventType, Vec<Arc<dyn EventListener>>>,
    event_queue: Vec<Box<dyn PhysicsEvent>>,
    immediate_dispatch: bool,
}

impl EventDispatcher {
    pub fn new() -> Self {
        Self {
            listeners: HashMap::new(),
            event_queue: Vec::new(),
            immediate_dispatch: false,
        }
    }

    /// Set whether events should be dispatched immediately or queued
    pub fn set_immediate_dispatch(&mut self, immediate: bool) {
        self.immediate_dispatch = immediate;
    }

    /// Register an event listener for a specific event type
    pub fn add_listener<T: 'static>(&mut self, listener: Arc<dyn EventListener>) {
        let event_type = EventType::of::<T>();
        self.listeners.entry(event_type).or_insert_with(Vec::new).push(listener);
    }

    /// Remove all listeners for a specific event type
    pub fn remove_listeners<T: 'static>(&mut self) {
        let event_type = EventType::of::<T>();
        self.listeners.remove(&event_type);
    }

    /// Queue an event for later dispatch
    pub fn queue_event<T: PhysicsEvent>(&mut self, event: T) {
        if self.immediate_dispatch {
            self.dispatch_event(&event);
        } else {
            self.event_queue.push(Box::new(event));
        }
    }

    /// Dispatch a single event immediately
    pub fn dispatch_event(&self, event: &dyn PhysicsEvent) {
        if let Some(listeners) = self.listeners.get(&event.event_type()) {
            for listener in listeners {
                listener.on_event(event);
            }
        }
    }

    /// Process all queued events
    pub fn process_queue(&mut self) {
        let events: Vec<_> = self.event_queue.drain(..).collect();
        for event in events {
            self.dispatch_event(&*event);
        }
    }

    /// Clear all queued events without processing them
    pub fn clear_queue(&mut self) {
        self.event_queue.clear();
    }

    /// Get the number of queued events
    pub fn queued_event_count(&self) -> usize {
        self.event_queue.len()
    }
}

/// Thread-safe event dispatcher wrapper
#[derive(Clone)]
pub struct ThreadSafeEventDispatcher {
    inner: Arc<Mutex<EventDispatcher>>,
}

impl ThreadSafeEventDispatcher {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(EventDispatcher::new())),
        }
    }

    pub fn set_immediate_dispatch(&self, immediate: bool) {
        self.inner.lock().unwrap().set_immediate_dispatch(immediate);
    }

    pub fn add_listener<T: 'static>(&self, listener: Arc<dyn EventListener>) {
        self.inner.lock().unwrap().add_listener::<T>(listener);
    }

    pub fn remove_listeners<T: 'static>(&self) {
        self.inner.lock().unwrap().remove_listeners::<T>();
    }

    pub fn queue_event<T: PhysicsEvent>(&self, event: T) {
        self.inner.lock().unwrap().queue_event(event);
    }

    pub fn dispatch_event(&self, event: &dyn PhysicsEvent) {
        self.inner.lock().unwrap().dispatch_event(event);
    }

    pub fn process_queue(&self) {
        self.inner.lock().unwrap().process_queue();
    }

    pub fn clear_queue(&self) {
        self.inner.lock().unwrap().clear_queue();
    }

    pub fn queued_event_count(&self) -> usize {
        self.inner.lock().unwrap().queued_event_count()
    }
}

/// Event filter for selective event processing
pub struct EventFilter {
    allowed_types: HashSet<EventType>,
    blocked_types: HashSet<EventType>,
}

impl EventFilter {
    pub fn new() -> Self {
        Self {
            allowed_types: HashSet::new(),
            blocked_types: HashSet::new(),
        }
    }

    pub fn allow<T: 'static>(&mut self) {
        self.allowed_types.insert(EventType::of::<T>());
    }

    pub fn block<T: 'static>(&mut self) {
        self.blocked_types.insert(EventType::of::<T>());
    }

    pub fn should_process(&self, event_type: EventType) -> bool {
        if !self.allowed_types.is_empty() && !self.allowed_types.contains(&event_type) {
            return false;
        }
        if self.blocked_types.contains(&event_type) {
            return false;
        }
        true
    }
}

/// Filtered event listener that only processes certain event types
pub struct FilteredEventListener {
    inner: Arc<dyn EventListener>,
    filter: EventFilter,
}

impl FilteredEventListener {
    pub fn new(inner: Arc<dyn EventListener>, filter: EventFilter) -> Self {
        Self { inner, filter }
    }
}

impl EventListener for FilteredEventListener {
    fn on_event(&self, event: &dyn PhysicsEvent) {
        if self.filter.should_process(event.event_type()) {
            self.inner.on_event(event);
        }
    }
}

/// Event logger for debugging and monitoring
pub struct EventLogger {
    log_level: LogLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    None,
    Errors,
    Warnings,
    Info,
    Debug,
    Trace,
}

impl EventLogger {
    pub fn new(log_level: LogLevel) -> Self {
        Self { log_level }
    }
}

impl EventListener for EventLogger {
    fn on_event(&self, event: &dyn PhysicsEvent) {
        if self.log_level == LogLevel::None {
            return;
        }

        let event_name = self.get_event_name(event.event_type());

        match self.log_level {
            LogLevel::Trace => {
                println!("[TRACE] Event: {} - {:?}", event_name, event.as_any());
            }
            LogLevel::Debug => {
                println!("[DEBUG] Event: {}", event_name);
            }
            LogLevel::Info => {
                if let Some(simulation_event) = event.as_any().downcast_ref::<SimulationEvent>() {
                    println!("[INFO] Simulation event: {:?}", simulation_event.event_type);
                } else {
                    println!("[INFO] Physics event: {}", event_name);
                }
            }
            LogLevel::Warnings => {
                // Only log warnings/errors
                if event_name.contains("Error") || event_name.contains("Broken") {
                    println!("[WARN] {}", event_name);
                }
            }
            LogLevel::Errors => {
                if event_name.contains("Error") {
                    println!("[ERROR] {}", event_name);
                }
            }
            LogLevel::None => {}
        }
    }

    fn get_event_name(&self, event_type: EventType) -> &'static str {
        // This is a simplified implementation. In practice, you'd maintain
        // a registry of event type names.
        if event_type == EventType::of::<CollisionEvent>() {
            "CollisionEvent"
        } else if event_type == EventType::of::<TriggerEvent>() {
            "TriggerEvent"
        } else if event_type == EventType::of::<ParticleEvent>() {
            "ParticleEvent"
        } else if event_type == EventType::of::<SoftBodyEvent>() {
            "SoftBodyEvent"
        } else if event_type == EventType::of::<FluidEvent>() {
            "FluidEvent"
        } else if event_type == EventType::of::<ConstraintEvent>() {
            "ConstraintEvent"
        } else if event_type == EventType::of::<SimulationEvent>() {
            "SimulationEvent"
        } else {
            "UnknownEvent"
        }
    }
}

/// Event statistics collector
pub struct EventStatistics {
    event_counts: HashMap<EventType, usize>,
    total_events: usize,
    time_window_start: std::time::Instant,
}

impl EventStatistics {
    pub fn new() -> Self {
        Self {
            event_counts: HashMap::new(),
            total_events: 0,
            time_window_start: std::time::Instant::now(),
        }
    }

    pub fn reset(&mut self) {
        self.event_counts.clear();
        self.total_events = 0;
        self.time_window_start = std::time::Instant::now();
    }

    pub fn get_event_count<T: 'static>(&self) -> usize {
        let event_type = EventType::of::<T>();
        *self.event_counts.get(&event_type).unwrap_or(&0)
    }

    pub fn get_total_count(&self) -> usize {
        self.total_events
    }

    pub fn get_events_per_second(&self) -> f64 {
        let elapsed = self.time_window_start.elapsed().as_secs_f64();
        if elapsed > 0.0 {
            self.total_events as f64 / elapsed
        } else {
            0.0
        }
    }
}

impl EventListener for EventStatistics {
    fn on_event(&self, event: &dyn PhysicsEvent) {
        // Note: This would need interior mutability in a real implementation
        // For now, this is just a placeholder
    }
}

/// Event buffer for storing recent events
pub struct EventBuffer {
    buffer: Vec<Box<dyn PhysicsEvent>>,
    max_size: usize,
    current_index: usize,
}

impl EventBuffer {
    pub fn new(max_size: usize) -> Self {
        Self {
            buffer: Vec::with_capacity(max_size),
            max_size,
            current_index: 0,
        }
    }

    pub fn add_event(&mut self, event: Box<dyn PhysicsEvent>) {
        if self.buffer.len() < self.max_size {
            self.buffer.push(event);
        } else {
            self.buffer[self.current_index] = event;
            self.current_index = (self.current_index + 1) % self.max_size;
        }
    }

    pub fn get_recent_events(&self, count: usize) -> Vec<&dyn PhysicsEvent> {
        let available = self.buffer.len();
        let actual_count = count.min(available);

        if self.buffer.len() < self.max_size {
            // Buffer not full yet
            self.buffer.iter().rev().take(actual_count).map(|e| &**e).collect()
        } else {
            // Buffer is full, need to handle circular indexing
            let mut result = Vec::with_capacity(actual_count);
            for i in 0..actual_count {
                let index = (self.current_index + self.max_size - 1 - i) % self.max_size;
                result.push(&*self.buffer[index]);
            }
            result
        }
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.current_index = 0;
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone)]
    struct TestEvent {
        pub value: i32,
    }

    #[test]
    fn test_event_dispatcher() {
        let mut dispatcher = EventDispatcher::new();
        dispatcher.set_immediate_dispatch(true);

        let event = TestEvent { value: 42 };
        dispatcher.queue_event(event);

        // In a real test, we'd check that listeners were called
        assert_eq!(dispatcher.queued_event_count(), 0); // Should be 0 since immediate dispatch
    }

    #[test]
    fn test_event_filter() {
        let mut filter = EventFilter::new();
        filter.allow::<CollisionEvent>();
        filter.block::<TriggerEvent>();

        assert!(filter.should_process(EventType::of::<CollisionEvent>()));
        assert!(!filter.should_process(EventType::of::<TriggerEvent>()));
        assert!(!filter.should_process(EventType::of::<ParticleEvent>())); // Not in allow list
    }

    #[test]
    fn test_event_buffer() {
        let mut buffer = EventBuffer::new(3);

        buffer.add_event(Box::new(TestEvent { value: 1 }));
        buffer.add_event(Box::new(TestEvent { value: 2 }));
        buffer.add_event(Box::new(TestEvent { value: 3 }));

        assert_eq!(buffer.len(), 3);

        let recent = buffer.get_recent_events(2);
        assert_eq!(recent.len(), 2);
    }
}
