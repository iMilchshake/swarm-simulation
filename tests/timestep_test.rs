use swarm_simulation::timestep::{DEFAULT_STEP_TIME, FixedTimestep};

#[test]
fn frame_below_step_time_yields_no_steps() {
    let mut timestep = FixedTimestep::new(1.0, 3);
    assert_eq!(timestep.steps(0.5), 0);
}

#[test]
fn frame_equal_to_step_time_yields_one_step() {
    let mut timestep = FixedTimestep::new(1.0, 3);
    assert_eq!(timestep.steps(1.0), 1);
}

#[test]
fn frame_above_step_time_yields_multiple_steps() {
    let mut timestep = FixedTimestep::new(1.0, 3);
    assert_eq!(timestep.steps(2.5), 2);
}

#[test]
fn fractional_time_accumulates_across_calls() {
    let mut timestep = FixedTimestep::new(1.0, 3);
    assert_eq!(timestep.steps(0.5), 0);
    assert_eq!(timestep.steps(0.5), 1);
    assert_eq!(timestep.steps(0.5), 0);
}

#[test]
fn remainder_is_kept_after_steps() {
    let mut timestep = FixedTimestep::new(1.0, 3);
    assert_eq!(timestep.steps(2.5), 2);
    assert_eq!(timestep.steps(0.5), 1);
}

#[test]
fn steps_exactly_at_cap_are_not_dropped() {
    let mut timestep = FixedTimestep::new(1.0, 3);
    assert_eq!(timestep.steps(3.5), 3);
    assert_eq!(timestep.steps(0.5), 1);
}

#[test]
fn steps_are_capped_and_lag_is_dropped() {
    let mut timestep = FixedTimestep::new(1.0, 3);
    assert_eq!(timestep.steps(10.5), 3);
    assert_eq!(timestep.steps(0.5), 0);
    assert_eq!(timestep.steps(0.5), 1);
}

#[test]
fn default_runs_one_step_per_sim_frame() {
    let mut timestep = FixedTimestep::default();
    assert_eq!(timestep.steps(DEFAULT_STEP_TIME), 1);
}
