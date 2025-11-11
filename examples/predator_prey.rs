use marl_sim::{World, Action};

fn main() {
    let mut world = World::new(123, 2);
    let _obs = world.reset(123);

    for step in 0..5 {
        let actions = vec![
            Action::Discrete(0),
            Action::Discrete(1),
        ];

        let result = world.step(&actions);
        println!("Step {}: {} agents, {} rewards",
                 step,
                 result.observations.len(),
                 result.rewards.len());
    }

    println!("Total steps: {}", world.step_count());
}