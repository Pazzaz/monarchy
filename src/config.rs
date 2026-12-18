use std::fmt;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SimulationConfig {
    pub bucket_size: f64,
    pub runs: usize,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self { bucket_size: 1.0, runs: 5000 }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Age {
    Younger,
    Older,
}

impl Age {
    fn to_str(self) -> &'static str {
        match self {
            Age::Younger => "young",
            Age::Older => "old",
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SexPref {
    Male,
    Any,
}

impl SexPref {
    fn to_str(self) -> &'static str {
        match self {
            SexPref::Male => "only male",
            SexPref::Any => "any sex",
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Line {
    Heirs,
    Any,
}

impl fmt::Display for Age {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

impl fmt::Display for SexPref {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

impl Line {
    fn to_str(self) -> &'static str {
        match self {
            Line::Heirs => "only royal-line",
            Line::Any => "whole family",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct MonarchRequirement {
    pub age: Age,
    pub sex: SexPref,

    // When looking for heirs, where should we "look down" in the royal line? E.g. should we
    // include children of people who could not become monarchs themselves.
    pub line: Line,
}

pub fn to_label(config: &MonarchConfig) -> String {
    let equal_age_pref = all_equal_to(config.requirements.iter().map(|x| x.age));
    let equal_sex_pref = all_equal_to(config.requirements.iter().map(|x| x.sex));
    let equal_royal_line = all_equal_to(config.requirements.iter().map(|x| x.line));

    let mut out = String::new();

    out.push_str(&config.name);
    out.push_str(": ");

    let mut parts = Vec::new();

    for requirement in &config.requirements {
        let mut part = Vec::new();
        push_string_if_none(&mut part, equal_age_pref, requirement.age);
        push_string_if_none(&mut part, equal_sex_pref, requirement.sex);
        push_string_if_none(&mut part, equal_royal_line, requirement.line);

        let part_s = part.join(", ");
        if !part_s.is_empty() {
            parts.push(format!("({})", part_s));
        }
    }
    let heir_preference = parts.join("→");

    out.push_str(&heir_preference);

    let mut constants = Vec::new();
    push_string_if_some(&mut constants, equal_age_pref);
    push_string_if_some(&mut constants, equal_sex_pref);
    push_string_if_some(&mut constants, equal_royal_line);

    if !constants.is_empty() {
        if !out.is_empty() {
            out.push_str("; ");
        }
        let constants_s = constants.join(", ");
        out.push_str(&constants_s);
    }

    out
}

fn all_equal_to<A: PartialEq, I: Iterator<Item = A>>(mut iter: I) -> Option<A> {
    let first = iter.next()?;

    for i in iter {
        if i != first {
            return None;
        }
    }
    Some(first)
}

fn push_string_if_none<T: fmt::Display>(vs: &mut Vec<String>, s: Option<T>, v: T) {
    if s.is_none() {
        vs.push(v.to_string());
    }
}

fn push_string_if_some<T: fmt::Display>(vs: &mut Vec<String>, s: Option<T>) {
    if let Some(x) = s {
        vs.push(x.to_string());
    }
}

pub struct MonarchConfig {
    pub name: String,
    pub requirements: Vec<MonarchRequirement>,
}

use toml::Table;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct GraphConfig {
    #[serde(default = "default_min_age")]
    pub min_age: f64,
    #[serde(default = "default_max_age")]
    pub max_age: f64,
}

fn default_min_age() -> f64 {
    20.0
}
fn default_max_age() -> f64 {
    110.0
}

#[derive(Debug, Deserialize)]
struct ConfigToml {
    monarchs: Table,
    simulation: SimulationConfig,
    graph: GraphConfig,
}

pub fn configs_from_str(s: &str) -> Option<(Vec<MonarchConfig>, SimulationConfig, GraphConfig)> {
    let toml: ConfigToml = toml::from_str(s).unwrap();
    let mut out = Vec::new();
    for (key, value) in toml.monarchs {
        let monarch_configs: Vec<MonarchRequirement> = value.try_into().ok()?;
        out.push(MonarchConfig { name: key, requirements: monarch_configs });
    }
    Some((out, toml.simulation, toml.graph))
}
