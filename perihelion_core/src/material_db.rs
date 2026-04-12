// Material Database
//
// This file defines the properties of matter within the 
// program. It serves as the lookup table for determining
// how objects interact in the simulation.
//
// Units:
//  - Temperature: Kelvin (K)
//  - Density: kg/m^3
//  - Specific Heat: J/(kg*K)
//  - Albedo/Emissivity: 0.0 to 1.0 (unitless)

use std::collections::HashMap;

// Represents the current physical state of matter
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialState {
    Solid,
    Liquid,
    Gas,
    Plasma, // For extreme solar proximity
}

// Static definition of a material's physical properties.
// These values are used by the 'ThermoSolver' to calculate
// equilibrium temperature & phase changes.
#[derive(Debug, Clone)]
pub struct Material {
    // Human-readable name (ex. "Tungsten")
    pub name: String,

    // The temp at which the material transitions from Solid -> Liquid
    // Unit: Kelvin (K)
    pub melting_point: f64,

    // The temp at which the material transitions from Liquid -> Gas
    // Unit: Kelvin (K)
    pub boiling_point: f64,

    // Mass per unit volume
    // Unit: kg/m^3
    pub density: f64,

    // The ammount of heat energy required to raise the temperature of 
    // the material by one degree Kelvin. High value means it heats up slowly.
    // Unit: J/(kg*K)
    pub specific_heat: f64,

    // The fraction of solar energy reflected by the surface.
    // 0.0 = black body (absorbs all), 1.0 = perfect mirror (reflects all).
    // Critical for determining max temp near stars.
    pub albedo: f64,

    // The efficiency with which the surface emits thermal radiation.
    // 0.0 = perfect reflector (emit less, hold longer), 1.0 = perfect blackbody (emit more, don't hold well)
    pub emissivity: f64,
}

impl Material {
    // Creates a new custom material
    pub fn new(
        name: &str,
        melting_point: f64,
        boiling_point: f64,
        density: f64,
        specific_heat: f64,
        albedo: f64,
        emissivity: f64,
    ) -> Self {
        Self {
            name: name.to_string(),
            melting_point,
            boiling_point,
            density,
            specific_heat,
            albedo,
            emissivity,
        }
    }

    // Determines the state of matter based on current temp
    pub fn state_at_temp(&self, current_temp_kelvin: f64) -> MaterialState {
        if current_temp_kelvin < self.melting_point {
            MaterialState::Solid
        } else if current_temp_kelvin < self.boiling_point {
            MaterialState::Liquid
        } else if current_temp_kelvin < 10_000.0 { // Arbitrary boiling point for now
            MaterialState::Gas
        } else {
            MaterialState::Plasma
        }
    }
}

// A registry of standard materials for quick access
pub struct MaterialRegistry {
    materials: HashMap<String, Material>,
}

impl MaterialRegistry {
    // Initialize the registry with standard astrophysical material
    pub fn new() -> Self {
        let mut registry = HashMap::new();

        // Aluminum: low melting point, high reflectivity
        registry.insert("Aluminum".to_string(), Material::new(
            "Aluminum",
            933.47, // Melting point (K)
            2743.0, // Boiling point (K)
            2700.0, // Density (kg/m^3)
            897.0,  // Specific heat to raise 1 K (J/(kg*K))
            0.65,   // Albedo (polished)
            0.04,   // Emissivity (Polished - retains heat well)
        ));

        // 2. Tungsten (Heat shield material)
        // Extremely high melting point.
        registry.insert("Tungsten".to_string(), Material::new(
            "Tungsten",
            3695.0,
            5828.0,
            19250.0,
            134.0,   // Heats up very fast (low specific heat)
            0.48,
            0.03,
        ));

        // Water Ice (Cometary material)
        // Sublimates (solid -> gas) in a vacuum, but modeled as melt/boil for simplicity here.
        registry.insert("Water Ice".to_string(), Material::new(
            "Water Ice",
            273.15,
            373.15,
            917.0,
            2108.0,  // High specific heat (thermal buffer)
            0.60,    
            0.97,    // High emissivity
        ));
        
        // 4. Iron (Asteroid core)
        registry.insert("Iron".to_string(), Material::new(
            "Iron",
            1811.0,
            3134.0,
            7874.0,
            449.0,
            0.34,    // Darker, absorbs more sun
            0.45,
        ));

        Self { materials: registry }
    }

    // Retrieve a clone of material by name
    pub fn get(&self, name: &str) -> Option<Material> {
        self.materials.get(name).cloned()
    }
}