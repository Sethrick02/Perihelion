use perihelion_core::body::CelestialBody;
use perihelion_core::material_db::{MaterialRegistry, MaterialState};
use perihelion_core::Vec3;

#[test]
fn test_parker_solar_probe_melting() {
    // 1. Setup: Initialize the registry
    let registry = MaterialRegistry::new();

    // Aluminum probe to test
    let aluminum = registry.get("Aluminum").expect("Aluminum should be in registry");

    // 2. Create: put the probe at Earth distance (1 AU)
    let mut probe = CelestialBody::new(
        1,
        "Icarus Probe",
        500.0,      // 500 kg
        Vec3::new(149_597_870_700.0, 0.0, 0.0),     // 1 AU
        Vec3::zero(),
        aluminum
    );

    // 3. Assert the initial state
    assert_eq!(probe.current_state, MaterialState::Solid, "Probe should start solid in space");

    // 4. Simulate heating probe to 500k
    probe.set_temperature(500.0);
    assert_eq!(probe.current_state, MaterialState::Solid, "Aluminum remains solid at 500K");

    // 5. Simulate heating up to 1000K (past melting point of aluminum ~933K)
    probe.set_temperature(1000.0);

    // 6. Verify 
    assert_eq!(
        probe.current_state,
        MaterialState::Liquid,
        "Probe should have melted into Liquid at 1000K (Melting point is 933K)"
    );

    println!("Test Passed: Icarus Probe melted correct;y at {:.1} K", probe.temperature);
}