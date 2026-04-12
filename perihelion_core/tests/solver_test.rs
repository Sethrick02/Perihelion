use perihelion_core::body::CelestialBody;
use perihelion_core::constants::AU;
use perihelion_core::material_db::{MaterialRegistry, MaterialState};
use perihelion_core::solvers::thermo::ThermoSolver;
use perihelion_core::Vec3;

#[test]
fn test_sun_diver_vaporization() {
    let registry = MaterialRegistry::new();
    
    // Let's use Aluminum, simulating a standard spacecraft hull
    let aluminum = registry.get("Aluminum").expect("Material missing");

    // Start the probe at exactly 1 AU (Earth's orbit)
    let mut distance_meters = AU;
    let mut probe = CelestialBody::new(
        2,
        "Sun Diver 1",
        500.0,
        Vec3::new(distance_meters, 0.0, 0.0),
        Vec3::zero(),
        aluminum,
    );

    // Calculate initial temperature at Earth distance
    ThermoSolver::update_body(&mut probe);
    println!("Starting Distance: 1.0 AU | Initial Temp: {:.2} K", probe.temperature);

    // We will step forward by 0.01 AU per frame
    let step_size = AU * 0.01; 
    let mut vaporized_at_distance = 0.0;
    let mut vaporized_temp = 0.0;

    // Simulation Loop: Fly towards the sun until destruction
    while distance_meters > 0.0 {
        // Move the probe closer
        probe.position = Vec3::new(distance_meters, 0.0, 0.0);
        
        // Run the physics step
        ThermoSolver::update_body(&mut probe);

        // Check if the hull integrity has failed (melted or vaporized)
        if probe.current_state == MaterialState::Liquid || probe.current_state == MaterialState::Gas {
            vaporized_at_distance = distance_meters;
            vaporized_temp = probe.temperature;
            break; // Stop simulation, the probe is dead
        }

        distance_meters -= step_size;
    }

    // Convert back to AU for readable output
    let vaporized_au = vaporized_at_distance / AU;

    println!("CRITICAL FAILURE: Hull integrity lost.");
    println!("Distance from Sun: {:.4} AU ({:.2} million km)", vaporized_au, vaporized_at_distance / 1_000_000.0);
    println!("Final Temperature: {:.2} K", vaporized_temp);

    // Assert that it actually melted before hitting the center of the sun (0.0)
    assert!(vaporized_at_distance > 0.0, "Probe survived plunging into the singularity!");
}