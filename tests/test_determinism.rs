use lluminant::{Action, Observation, World};

#[test]
fn test_deterministic_stepping() {
    let mut world1 = World::new(42, 2);
    let mut world2 = World::new(42, 2);

    let actions = vec![Action::Discrete(0), Action::Continuous(vec![0.5, -0.2])];

    let result1 = world1.step(&actions);
    let result2 = world2.step(&actions);

    assert_eq!(result1.observations.len(), result2.observations.len());
    assert_eq!(result1.rewards.len(), result2.rewards.len());
    assert_eq!(result1.dones, result2.dones);

    for (obs1, obs2) in result1.observations.iter().zip(result2.observations.iter()) {
        match (obs1, obs2) {
            (Observation::Vector(v1), Observation::Vector(v2)) => {
                assert_eq!(v1.len(), v2.len());
                for (o1, o2) in v1.iter().zip(v2.iter()) {
                    assert!((o1 - o2).abs() < f32::EPSILON);
                }
            }
            _ => panic!("Expected vector observations"),
        }
    }

    for (r1, r2) in result1.rewards.iter().zip(result2.rewards.iter()) {
        assert!((r1 - r2).abs() < f32::EPSILON);
    }
}
