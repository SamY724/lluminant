# Lluminant - Multi-Agent Reinforcement Learning Environment Simulator

A high-performance, deterministic, extensible multi-agent environment simulator built in Rust.

## Features

- **Deterministic stepping** with seeded RNG for reproducibility
- **Vectorized environments** for efficient parallel execution
- **Heterogeneous agents** with support for partial observability and communication
- **Python bindings** with Gym-like API
- **Native rendering** and optional WASM visualization
- **Extensible architecture** with trait-based components

## Quick Start

```rust
use lluminant::{World, VecEnv};

// Create a single environment
let mut world = World::new(42, 4); // seed=42, 4 agents
let observations = world.reset(42);
let actions = vec![/* your actions */];
let step_result = world.step(&actions);

// Or use vectorized environments
let mut vec_env = VecEnv::new(8, 42, 4); // 8 envs, seed=42, 4 agents each
let obs_batch = vec_env.reset();
let actions_batch = vec![vec![/* actions for each env */]];
let results = vec_env.step(actions_batch);
```

## Python Usage

```python
from lluminant import PyVecEnv

env = PyVecEnv(n_envs=8, seed=42, scenario="cooperative_nav")
obs = env.reset()
actions = [policy(o) for o in obs]
next_obs, rewards, dones, info = env.step(actions)
```

## Building

```bash
cargo build --release
```

For Python bindings:
```bash
cd python
maturin develop
```

## License

MIT License - see LICENSE file for details.
