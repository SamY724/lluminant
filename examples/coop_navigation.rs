use lluminant::{Action, World};

fn main() {
    let mut world = World::new(42, 4);
    let _obs = world.reset(42);

    for step in 0..10 {
        let actions = vec![
            Action::Continuous(vec![0.1, 0.0]),
            Action::Continuous(vec![-0.1, 0.0]),
            Action::Continuous(vec![0.0, 0.1]),
            Action::Continuous(vec![0.0, -0.1]),
        ];

        let result = world.step(&actions);
        println!(
            "Step {}: {} agents, {} rewards",
            step,
            result.observations.len(),
            result.rewards.len()
        );
    }

    println!("Total steps: {}", world.step_count());
}
