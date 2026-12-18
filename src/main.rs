mod config;
mod dist;
mod graph;
mod simulation;

use std::fs;

use graph::save_graph;

use crate::{
    config::{configs_from_str, to_label},
    dist::BucketDistribution,
    simulation::monarchy_dist,
};

fn main() {
    let config_path = "./examples/comparison/data.toml";
    let toml_str = fs::read_to_string(config_path).unwrap();
    let (monarch_configs, sim_config, graph_config) = configs_from_str(&toml_str).unwrap();

    let mut results: Vec<(String, BucketDistribution)> = Vec::new();

    for monarch_config in monarch_configs {
        let mut rng = rand::rng();

        let res = monarchy_dist(&mut rng, &sim_config, &monarch_config.requirements);
        println!("{}", res.fail_rate);

        let label = to_label(&monarch_config);

        results.push((label, res.dist));
    }

    results.sort_by(|a, b| {
        let x = a.1.average();
        let y = b.1.average();
        x.partial_cmp(&y).unwrap().reverse()
    });

    save_graph(&results, "all.svg", true, graph_config).unwrap();
}
