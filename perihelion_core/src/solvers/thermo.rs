use crate::body::CelestialBody;
use crate::constants::{SOL_LUMINOSITY, STEFAN_BOLTZMANN};
use std::f64::consts::PI;

pub struct ThermoSolver;

impl ThermoSolver {
    // Calculates the solar flux (W/m^2) at a given distance from the star.
    // Follows the inverse-square law.
    pub fn calculate_flux(distance_meters: f64) -> f64 {
        if distance_meters <= 0.0 {
            return f64::INFINITY; // Inside the singularity
        }

        // Flux = L / (4 * pi d^2)
        SOL_LUMINOSITY / (4.0 * PI * distance_meters.powi(2))
    }

    /*
    Calculates the equilibrium temperature of a body based on its distance
    from the sun & its material properties (albedo & emissivity).
    */
    pub fn calculate_equilibrium_temp(body: &CelestialBody, distance_to_star: f64) -> f64 {
        let albedo = body.material.albedo;
        let emissivity = body.material.emissivity;

        // Prevent division by zero if an impossible material is created
        if emissivity <= 0.0 || distance_to_star <= 0.0 {
            return 2.7; // Fallback to Cosmic Background
        }

        // T = [ (L * ( 1- albedo)) / (16 * pi sigma * d^2 * emissivity) ] ^ (1/4)
        let numerator = SOL_LUMINOSITY * (1.0 - albedo);
        let denominator = 16.0 * PI * STEFAN_BOLTZMANN * distance_to_star.powi(2) * emissivity;

        let t_fourth = numerator / denominator;

        t_fourth.powf(0.25) // The fourth root
    }

    /*
    Updates the body's temperature & state based on its current position
    relative to the star (assuming star is at origin 0,0,0).
    */
    pub fn update_body(body: &mut CelestialBody) {
        let distance = body.position.magnitude(); // Distance from origin
        let new_temp = Self::calculate_equilibrium_temp(body, distance);
        body.set_temperature(new_temp);
    }
}