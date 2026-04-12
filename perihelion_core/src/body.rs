use crate::material_db::{Material, MaterialState};
use crate::Vec3;

#[derive(Debug, Clone)]
pub struct CelestialBody {
    pub id: u64,
    pub name: String,

    // Physical properties
    pub mass: f64,          // kg
    pub position: Vec3,     // meters from origin
    pub velocity: Vec3,     // m/s

    // Thermodynamic Properties
    pub material: Material,
    pub temperature: f64,       // Kelvin
    pub current_state: MaterialState,
}

impl CelestialBody {
    pub fn new(
        id: u64,
        name: &str,
        mass: f64,
        position: Vec3,
        velocity: Vec3,
        material: Material
    ) -> Self {
        let initial_temp = 2.7;     // Cosmic background temperature
        let initial_state = material.state_at_temp(initial_temp);

        Self {
            id,
            name: name.to_string(),
            mass,
            position,
            velocity,
            material,
            temperature: initial_temp,
            current_state: initial_state,
        }
    }

    // Updates the temperature and re-evaluates the state of matter
    pub fn set_temperature(&mut self, new_temp: f64) {
        self.temperature = new_temp;
        self.current_state = self.material.state_at_temp(new_temp);
    }

    // Returns the distance to another body
    pub fn distance_to(&self, other: &CelestialBody) -> f64 {
        let dist_sq = self.position.distance_sq(&other.position);
        dist_sq.sqrt()
    }
}