//! Parts of a design with every method and every option, for tests that must hold for all of them.
#![allow(dead_code, clippy::unwrap_used, missing_docs)]

use coypu_designer_exchange::Work;
use coypu_designer_sheet::language::Language;
use serde_json::{json, Value};

pub const LANGUAGES: [Language; 3] = [Language::English, Language::Czech, Language::German];

pub fn work(value: &Value) -> Work {
    serde_json::from_value(value.clone()).unwrap_or_else(|e| panic!("{e}: {value}"))
}

fn measure(value: f64, unit: &str) -> Value {
    json!({"value": value, "unit": unit})
}

/// Every method for the layers, on one to four layers, stiffer or softer than what lies below.
pub fn substructures() -> Vec<Value> {
    let methods = [
        json!({"type": "odemark", "correction_factor": 0.9, "poisson_ratio": 0.35}),
        json!({"type": "ivanov"}),
        json!({"type": "layered_elastic", "poisson_ratio": 0.4}),
    ];
    let stacks: [&[(f64, f64)]; 4] = [
        &[(0.4, 80.0)],
        &[(0.15, 140.0), (0.3, 280.0)],
        &[(0.2, 60.0), (0.2, 65.0), (0.25, 90.0)],
        &[(0.1, 100.0), (0.2, 150.0), (0.15, 90.0), (0.3, 250.0)],
    ];
    let mut all = Vec::new();
    for method in &methods {
        // The last stack has a layer that is softer than what lies below: only the exact method takes it.
        let stacks = if method["type"] == "layered_elastic" {
            &stacks[..]
        } else {
            &stacks[..3]
        };
        for stack in stacks {
            let layers = stack.iter().enumerate().map(|(i, &(thickness, modulus))| {
                let mut layer = json!({
                    "key": format!("layer_{}", i + 1),
                    "thickness": measure(thickness, "m"),
                    "modulus": measure(modulus, "MPa"),
                });
                if i % 2 == 0 {
                    layer["name"] = json!(format!("Vrstva č. {} & 100 % [a_b]", i + 1));
                }
                layer
            });
            all.push(json!({"substructure": {
                "method": method,
                "plate_diameter": measure(300.0, "mm"),
                "subgrade_modulus": measure(60.0, "MPa"),
                "layers_from_bottom": layers.collect::<Vec<_>>(),
            }}));
        }
    }
    all
}

/// Every foundation, both ways through the ballast, both dynamic factors, one to eight wheels, with and without the
/// head of the rail.
pub fn tracks() -> Vec<Value> {
    let foundations = [
        json!({"type": "track_modulus", "modulus": measure(25.0, "N/mm2")}),
        json!({"type": "support_stiffness", "stiffness": measure(12.0, "kN/mm")}),
        json!({"type": "bedding_modulus", "modulus": measure(0.15, "N/mm3")}),
    ];
    let spreads = [
        json!({"type": "load_spread", "angle": measure(40.0, "deg")}),
        json!({"type": "boussinesq"}),
    ];
    let factors = [
        json!({"type": "eisenmann", "speed": measure(50.0, "km/h"), "track_condition": 0.2, "certainty_rail": 3,
               "certainty_ballast": 2, "certainty_formation": 1}),
        json!({"type": "eisenmann", "speed": measure(120.0, "km/h"), "track_condition": 0.1, "certainty_rail": 3,
               "certainty_ballast": 2, "certainty_formation": 1}),
        json!({"type": "given", "rail": 1.5, "ballast": 1.3, "formation": 1.1}),
    ];
    let wheels: [&[(f64, f64)]; 4] = [
        &[(0.0, 100.0)],
        &[(0.0, 125.0), (2.5, 125.0)],
        &[(-1.8, 90.0), (0.0, 110.0), (1.8, 100.0)],
        &[
            (0.0, 100.0),
            (1.8, 100.0),
            (3.6, 100.0),
            (9.0, 80.0),
            (10.8, 80.0),
            (12.6, 80.0),
            (20.0, 60.0),
            (22.5, 60.0),
        ],
    ];
    let mut all = Vec::new();
    for (i, foundation) in foundations.iter().enumerate() {
        for (j, spread) in spreads.iter().enumerate() {
            for (k, factor) in factors.iter().enumerate() {
                for (l, wheels) in wheels.iter().enumerate() {
                    let mut rail = json!({
                        "elasticity": measure(210.0, "GPa"),
                        "second_moment": measure(3038.0, "cm4"),
                        "section_modulus_foot": measure(375.0, "cm3"),
                    });
                    if (i + j + k + l) % 2 == 0 {
                        rail["section_modulus_head"] = measure(334.0, "cm3");
                    }
                    let wheels = wheels.iter().map(
                        |&(position, load)| json!({"position": measure(position, "m"), "load": measure(load, "kN")}),
                    );
                    all.push(json!({"track": {
                        "rail": rail,
                        "foundation": foundation,
                        "sleeper_spacing": measure(600.0, "mm"),
                        "contact_width": measure(0.3, "m"),
                        "contact_length": measure(0.95, "m"),
                        "rail_distance": measure(1.5, "m"),
                        "ballast_thickness": measure(0.35, "m"),
                        "under_ballast": spread,
                        "wheels": wheels.collect::<Vec<_>>(),
                        "dynamic": factor,
                    }}));
                }
            }
        }
    }
    all
}

/// Both ways to the neutral temperature, both laws of the resistance, warm and cold sides of every kind.
pub fn welded_rails() -> Vec<Value> {
    let neutrals = [
        json!({"type": "given", "temperature": measure(23.0, "degC")}),
        json!({"type": "tensioning", "rail_temperature": measure(14.0, "degC"),
               "freed_length": measure(100.0, "m"), "extension": measure(8.05, "mm")}),
    ];
    let resistances = [
        json!({"type": "constant", "resistance": measure(6.0, "kN/m")}),
        json!({"type": "elastic_plastic", "resistance": measure(8.0, "kN/m"),
               "elastic_displacement": measure(2.0, "mm")}),
    ];
    let mut all = Vec::new();
    for neutral in &neutrals {
        for resistance in &resistances {
            for (cold, hot, length) in [(-30.0, 60.0, 800.0), (20.0, 60.0, 500.0), (-30.0, 24.0, 600.0)] {
                all.push(json!({"welded_rail": {
                    "rail": {
                        "elasticity": measure(210.0, "GPa"),
                        "area": measure(7686.0, "mm2"),
                        "expansion": measure(1.15e-5, "1/K"),
                    },
                    "neutral": neutral,
                    "lowest_temperature": measure(cold, "degC"),
                    "highest_temperature": measure(hot, "degC"),
                    "resistance": resistance,
                    "rail_length": measure(length, "m"),
                }}));
            }
        }
    }
    all
}

pub fn every_kind() -> Vec<Value> {
    [substructures(), tracks(), welded_rails()].concat()
}
