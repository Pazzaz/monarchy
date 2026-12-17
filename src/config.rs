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
        if equal_age_pref.is_none() {
            part.push(config.age_pref.to_str());
        }
        if equal_sex_pref.is_none() {
            part.push(config.sex_pref.to_str());
        }
        if equal_royal_line.is_none() {
            part.push(config.royal_line.to_str());
        }

        let part_s = part.join(", ");
        if !part_s.is_empty() {
            parts.push(format!("({})", part_s));
        }
    }
    let heir_preference = parts.join("→");

    out.push_str(&heir_preference);

    let mut constants = Vec::new();
    constants.extend(equal_age_pref.map(Age::to_str));
    constants.extend(equal_sex_pref.map(SexPref::to_str));
    constants.extend(equal_royal_line.map(Line::to_str));

    if !constants.is_empty() {
        if !out.is_empty() {
            out.push_str("; ");
        }
        let constants_s = constants.join(", ");
        out.push_str(&constants_s);
    }

    out
}
