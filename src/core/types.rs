use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    Discrete(i32),
    Continuous(Vec<f32>),
    MultiDiscrete(Vec<i32>),
    Composite {
        discrete: Option<i32>,
        continuous: Option<Vec<f32>>,
    },
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub observations: Vec<Observation>,
    pub rewards: Vec<f32>,
    pub dones: Vec<bool>,
    pub info: Vec<AgentInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Observation {
    Vector(Vec<f32>),
    Image {
        data: Vec<u8>,
        width: u32,
        height: u32,
        channels: u32,
    },
    Graph {
        nodes: Vec<Vec<f32>>,
        edges: Vec<(usize, usize, Vec<f32>)>,
    },
    Text(String),
    Composite(Vec<Observation>),
}

impl Default for Observation {
    fn default() -> Self {
        Observation::Vector(vec![])
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AgentInfo {
    pub id: usize,
    pub position: Option<(f32, f32)>,
    pub energy: Option<f32>,
    pub metadata: std::collections::HashMap<String, serde_json::Value>,
}

pub type AgentId = usize;
pub type Timestep = u64;
pub type Seed = u64;
