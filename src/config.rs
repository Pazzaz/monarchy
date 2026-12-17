use std::fmt;

use crate::all_equal_to;

pub struct SimulationConfig {
    pub bucket_size: f64,
    pub runs: usize,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self { bucket_size: 1.0, runs: 5000 }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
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

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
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

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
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

pub struct MonarchConfig {
    pub age_pref: Age,
    pub sex_pref: SexPref,

    // When looking for heirs, where should we "look down" in the royal line? E.g. should we
    // include children of people who could not become monarchs themselves.
    pub royal_line: Line,
}

impl MonarchConfig {
    pub fn new(age_pref: Age, sex_pref: SexPref, royal_line: Line) -> Self {
        Self { age_pref, sex_pref, royal_line }
    }
}

pub fn to_label(configs: &[MonarchConfig]) -> String {
    let equal_age_pref = all_equal_to(configs.iter().map(|x| x.age_pref));
    let equal_sex_pref = all_equal_to(configs.iter().map(|x| x.sex_pref));
    let equal_royal_line = all_equal_to(configs.iter().map(|x| x.royal_line));

    let mut out = String::new();

    let mut parts = Vec::new();

    for config in configs {
        let mut part = Vec::new();
        push_string_if_none(&mut part, equal_age_pref, config.age_pref);
        push_string_if_none(&mut part, equal_sex_pref, config.sex_pref);
        push_string_if_none(&mut part, equal_royal_line, config.royal_line);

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
