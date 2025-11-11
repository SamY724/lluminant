use lluminant::{Action, Observation, World};

#[test]
fn test_world_creation() {
    let world = World::new(123, 4);
    assert_eq!(world.step_count(), 0);
}

#[test]
fn test_reset_functionality() {
    let mut world = World::new(456, 3);
    let obs1 = world.reset(456);
    let obs2 = world.reset(456);

    assert_eq!(obs1.len(), 3);
    assert_eq!(obs2.len(), 3);
    assert_eq!(world.step_count(), 0);

    for (o1, o2) in obs1.iter().zip(obs2.iter()) {
        match (o1, o2) {
            (Observation::Vector(v1), Observation::Vector(v2)) => {
                assert_eq!(v1.len(), v2.len());
                for (val1, val2) in v1.iter().zip(v2.iter()) {
                    assert!((val1 - val2).abs() < f32::EPSILON);
                }
            }
            _ => panic!("Expected vector observations"),
        }
    }
}

#[test]
fn test_step_increments() {
    let mut world = World::new(789, 2);
    let actions = vec![Action::Discrete(1), Action::Discrete(0)];

    assert_eq!(world.step_count(), 0);
    world.step(&actions);
    assert_eq!(world.step_count(), 1);
    world.step(&actions);
    assert_eq!(world.step_count(), 2);
}
