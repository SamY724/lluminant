use super::types::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Entity {
    pub id: AgentId,
    components: HashMap<String, Component>,
}

#[derive(Debug, Clone)]
pub enum Component {
    Position { x: f32, y: f32 },
    Velocity { vx: f32, vy: f32 },
    Health(f32),
    Energy(f32),
    Custom(serde_json::Value),
}

pub struct EntityManager {
    entities: HashMap<AgentId, Entity>,
    next_id: AgentId,
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            next_id: 0,
        }
    }

    pub fn create_entity(&mut self) -> AgentId {
        let id = self.next_id;
        self.next_id += 1;

        let entity = Entity {
            id,
            components: HashMap::new(),
        };

        self.entities.insert(id, entity);
        id
    }

    pub fn add_component(&mut self, entity_id: AgentId, name: &str, component: Component) {
        if let Some(entity) = self.entities.get_mut(&entity_id) {
            entity.components.insert(name.to_string(), component);
        }
    }

    pub fn get_component(&self, entity_id: AgentId, name: &str) -> Option<&Component> {
        self.entities.get(&entity_id)?.components.get(name)
    }

    pub fn remove_entity(&mut self, entity_id: AgentId) {
        self.entities.remove(&entity_id);
    }
}

impl Default for EntityManager {
    fn default() -> Self {
        Self::new()
    }
}
