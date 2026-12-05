//! Healthy cable's structural return loss (`docs/tasks/37-cable-structural-return-loss.md`, `docs/physics.md` §14.1): what it
//! does to what a modem reports, and that the structure is the reel's, whatever the fault set's seed.
//! All synthetic.

use std::fs;

use plant_graph::PlantGraph;
use schema::common::Timestamp;
use schema::component::{ComponentLibrary, ComponentSpec};
use schema::environment::{Environment, EnvironmentSample};
use schema::fault::FaultSet;
use schema::plant::Plant;
use schema::profile::Profile;
use sim::telemetry::{Detail, Scenario, SimOptions, StepObservation, simulate};

fn read<T: serde::de::DeserializeOwned>(path: &str) -> T {
    let full = format!("{}/../../fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&fs::read_to_string(full).unwrap()).unwrap()
}

fn without_structure(mut library: ComponentLibrary) -> ComponentLibrary {
    for component in &mut library.components {
        if let ComponentSpec::Cable(spec) | ComponentSpec::Drop(spec) = &mut component.spec {
            spec.structural_return_loss = None;
        }
    }
    library
}

fn run(library: &ComponentLibrary, fault_seed: u64) -> Vec<StepObservation> {
    let plant: Plant = read("one_street_as_built/plant_highsplit_rpd.json");
    let profile: Profile = read("profiles/d31_highsplit_1218_rpd.json");
    let graph = PlantGraph::new(&plant, library, &profile).unwrap();
    let environment = Environment {
        schema_version: "1".into(),
        samples: vec![EnvironmentSample {
            t: Timestamp(0),
            temp_c: 20.0,
            ground_temp_c: 20.0,
            rain_mm_per_hr: 0.0,
            solar_w_per_m2: None,
            wind_m_per_s: None,
        }],
        ambient_sources: Vec::new(),
    };
    let faults = FaultSet {
        schema_version: schema::fault::SCHEMA_VERSION.into(),
        seed: fault_seed,
        faults: Vec::new(),
    };
    simulate(&Scenario {
        graph: &graph,
        environment: &environment,
        faults: &faults,
        seed: 3,
        options: SimOptions {
            detail: Detail::Full,
            randomize: Some(3),
            ..SimOptions::default()
        },
        link: None,
    })
    .unwrap()
}

/// (largest channel-estimate ripple, RxMER mean) per modem, downstream.
fn readings(steps: &[StepObservation]) -> Vec<(f64, f64)> {
    steps[0]
        .modems
        .iter()
        .filter_map(|m| {
            let ripple = m
                .ds_chan_est
                .as_ref()?
                .iter()
                .filter_map(|r| r.summary.map(|s| s.mag_ripple_pp_db))
                .fold(f64::NEG_INFINITY, f64::max);
            let mer = m.rxmer.as_ref()?.iter().find_map(|r| r.rxmer_mean_db)?;
            Some((ripple, mer))
        })
        .collect()
}

/// At the standards' limits, every run's reflection along its cable puts ripple in the channel estimate a modem reports, and
/// moves its RxMER mean by little, as measured when the task was built: the largest ripple change about 1 dB peak to peak, RxMER
/// under 0.05 dB.
#[test]
fn healthy_cable_ripples_the_channel_estimate_and_barely_moves_rxmer() {
    let library: ComponentLibrary = read("library/generic.json");
    let with = readings(&run(&library, 1));
    let without = readings(&run(&without_structure(library), 1));
    assert_eq!(with.len(), without.len());
    assert!(with.len() >= 7);
    let ripple_moved = with
        .iter()
        .zip(&without)
        .map(|(a, b)| (a.0 - b.0).abs())
        .fold(0.0, f64::max);
    assert!(ripple_moved > 0.3 && ripple_moved < 2.0, "{ripple_moved}");
    for (a, b) in with.iter().zip(&without) {
        assert!((a.1 - b.1).abs() < 0.05, "RxMER {} against {}", a.1, b.1);
    }
}

/// The structure is drawn from the edge and domain randomization's seed, not the fault set's: two fault sets with no faults and
/// different seeds read the same.
#[test]
fn the_structure_is_the_reels_whatever_the_fault_seed() {
    let library: ComponentLibrary = read("library/generic.json");
    let a = serde_json::to_string(&run(&library, 1)).unwrap();
    let b = serde_json::to_string(&run(&library, 2)).unwrap();
    assert_eq!(a, b);
}
