mod config;
mod graph;

use std::cmp::Ordering;

use graph::save_graph;
use rand::{Rng, RngExt};
use rand_distr::{Distribution, Gamma, Normal, StandardUniform, Weibull, num_traits::Signed};

use crate::config::{Age, MonarchConfig, SexPref, SimulationConfig, to_label};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Sex {
    Male,
    Female,
}

impl rand_distr::Distribution<Sex> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Sex {
        if rng.random_bool(0.5) { Sex::Male } else { Sex::Female }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChildStatus {
    Yes(FloatingSlice),
    Maybe,
    No,
}

impl From<Option<FloatingSlice>> for ChildStatus {
    fn from(value: Option<FloatingSlice>) -> Self {
        match value {
            Some(x) => ChildStatus::Yes(x),
            None => ChildStatus::No,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FloatingSlice {
    position: usize,
    len: usize,
}

#[derive(Debug, Clone)]
struct Person {
    parent: Option<usize>,
    sex: Sex,
    time_born: f64,
    time_death: f64,
    time_child: Option<f64>,

    // Includes itself
    siblings: Option<FloatingSlice>,
    birth_order: usize,
    first_child: ChildStatus,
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

fn main() {
    let config = SimulationConfig::default();

    let monarch_configs = [
        &[MonarchConfig::new(Age::Older, SexPref::Any)][..],
        &[MonarchConfig::new(Age::Younger, SexPref::Any)][..],
        &[MonarchConfig::new(Age::Younger, SexPref::Male)][..],
        &[MonarchConfig::new(Age::Older, SexPref::Male)][..],
        &[
            MonarchConfig::new(Age::Younger, SexPref::Male),
            MonarchConfig::new(Age::Younger, SexPref::Any),
        ][..],
        &[
            MonarchConfig::new(Age::Older, SexPref::Male),
            MonarchConfig::new(Age::Older, SexPref::Any),
        ][..],
    ];

    let mut results: Vec<(String, BucketDistribution)> = Vec::new();

    for monarch_config in monarch_configs {
        let mut rng = rand::rng();

        let res = monarchy_dist(&mut rng, &config, monarch_config);
        println!("{}", res.fail_rate);

        let label = to_label(monarch_config);

        results.push((label, res.dist));
    }

    results.sort_by(|a, b| {
        let x = a.1.average();
        let y = b.1.average();
        x.partial_cmp(&y).unwrap().reverse()
    });

    save_graph(&results, "all.svg", true).unwrap();
}

struct SimulationResult {
    dist: BucketDistribution,
    fail_rate: f64,
}

#[must_use]
fn monarchy_dist<R: Rng>(
    rng: &mut R,
    sim_config: &SimulationConfig,
    config: &[MonarchConfig],
) -> SimulationResult {
    let mut fails = 0;
    let mut dists = Vec::new();
    for _ in 0..sim_config.runs {
        if let Some(dist) = simulate_monarchy(rng, 2000.0, sim_config, config) {
            dists.push(dist);
        } else {
            fails += 1;
        }
    }

    let fail_rate = fails as f64 / sim_config.runs as f64;

    SimulationResult { dist: average_dist(&dists), fail_rate }
}

fn average_dist(dists: &[BucketDistribution]) -> BucketDistribution {
    // Crashes here, for unwrapping a None value
    let bucket_size = dists.first().unwrap().bucket_size;

    let mut out = BucketDistribution::new(bucket_size);
    for dist in dists {
        assert_eq!(dist.bucket_size, bucket_size);
        out.expand_to_buckets(dist.buckets.len());
        for (i, v) in dist.buckets.iter().enumerate() {
            out.buckets[i] += v;
        }
    }

    for v in &mut out.buckets {
        *v /= dists.len() as f64;
    }
    out
}

struct BucketDistribution {
    bucket_size: f64,
    buckets: Vec<f64>,
}

impl BucketDistribution {
    fn new(bucket_size: f64) -> Self {
        Self { buckets: Vec::new(), bucket_size }
    }

    fn expand_to_buckets(&mut self, n: usize) {
        if self.buckets.len() < n {
            self.buckets.resize_with(n, || 0.0);
        }
    }

    fn average(&self) -> f64 {
        let mut total = 0.0;
        let mut avg_bot = 0.0;
        let mut avg_top = 0.0;
        for (i, bucket) in self.buckets.iter().enumerate() {
            avg_bot += i as f64 * self.bucket_size * bucket;
            avg_top += (i + 1) as f64 * self.bucket_size * bucket;
            total += bucket;
        }
        (avg_bot + avg_top) / (2.0 * total)
    }
}

fn simulate_monarchy<R: Rng>(
    rng: &mut R,
    years: f64,
    sim_config: &SimulationConfig,
    configs: &[MonarchConfig],
) -> Option<BucketDistribution> {
    let mut people: Vec<Person> = start_population(rng, &configs[0]);
    let mut current_monarch = 0;

    // We skip the first monarch
    let mut monarch_lifes: Vec<(f64, f64)> = Vec::new();
    let monarch_start: f64 = people[current_monarch].time_death;

    'outer: loop {
        assert!(configs.iter().any(|x| valid_child(x, &people[current_monarch])));
        if people[current_monarch].time_born > years {
            break;
        }

        let time_death = people[current_monarch].time_death;

        for config in configs {
            if let Some(new_monarch) = find_next_monarch(rng, config, &mut people, time_death) {
                current_monarch = new_monarch;
                monarch_lifes
                    .push((people[current_monarch].time_born, people[current_monarch].time_death));
                continue 'outer;
            }
        }

        // We couldn't find a new monarch
        return None;
    }
    if monarch_lifes.is_empty() {
        return None;
    }
    Some(to_distribution(sim_config.bucket_size, &monarch_lifes, monarch_start))
}

struct ReignInfo {
    start_age: f64,
    end_age: f64,
}

fn to_distribution(
    bucket_size: f64,
    monarch_lifes: &[(f64, f64)],
    mut monarch_start: f64,
) -> BucketDistribution {
    assert!(!monarch_lifes.is_empty());

    let mut out = BucketDistribution::new(bucket_size);

    let mut reign_info: Vec<ReignInfo> = Vec::with_capacity(monarch_lifes.len());

    let mut total_years = 0.0;

    for (birth, death) in monarch_lifes {
        let start_age = monarch_start - birth;
        let end_age = death - birth;
        monarch_start = *death;

        total_years += end_age - start_age;

        reign_info.push(ReignInfo { start_age, end_age });
    }

    for reign in reign_info {
        let min_bucket = (reign.start_age / (bucket_size)).floor() as usize;
        let max_bucket = (reign.end_age / (bucket_size)).floor() as usize;

        out.expand_to_buckets(max_bucket + 1);

        match min_bucket.cmp(&max_bucket) {
            Ordering::Less => {
                // First bucket

                let end_of_bucket = (min_bucket as f64 + 1.0) * bucket_size;
                assert!(reign.start_age <= end_of_bucket);
                out.buckets[min_bucket] += end_of_bucket - reign.start_age;

                // Middle buckets
                for i in &mut out.buckets[(min_bucket + 1)..max_bucket] {
                    *i += bucket_size;
                }

                // Last bucket
                let start_of_bucket = max_bucket as f64 * bucket_size;
                assert!(start_of_bucket <= reign.end_age);
                out.buckets[max_bucket] += reign.end_age - start_of_bucket;
            }
            Ordering::Equal => {
                let diff = reign.end_age - reign.start_age;
                assert!(diff <= bucket_size);
                out.buckets[min_bucket] += diff;
            }
            Ordering::Greater => unreachable!(),
        }
    }

    for bucket in &mut out.buckets {
        *bucket /= total_years * bucket_size;
    }

    out
}

// This is basically a depth first search, but as we're traversing up and down
// we check if any of them are valid as the new monarch, and doesn't traverse
// down if we've gone too far forward in time. Returns None if no new monarch is
// found.
fn find_next_monarch<R: Rng>(
    rng: &mut R,
    config: &MonarchConfig,
    people: &mut Vec<Person>,
    death_date: f64,
) -> Option<usize> {
    assert!(!people.is_empty());
    let mut considering = 0;
    'outer: loop {
        let considering_person = &people[considering].clone();

        // If the person we're considering was born before the death of the
        // previous monarch and might be the new monarch
        if considering_person.time_born <= death_date && valid_child(config, considering_person) {
            // ... and died after them...
            if death_date < considering_person.time_death {
                return Some(considering);
            }

            // ... if not, maybe one of their children was.
            if let Some(i) = generate_children(rng, people, considering) {
                considering = match config.age_pref {
                    Age::Older => i.position,
                    Age::Younger => i.position + i.len - 1,
                };
                continue;
            }
        }

        // If the person we're considering wasn't born before the death of the
        // previous monarch, or they and/or their children aren't valid
        // monarchs, then we have to consider people later in line

        // Go to sibling / parent
        let mut child = considering;

        loop {
            let birth_order = people[child].birth_order;
            match config.age_pref {
                Age::Older => {
                    if birth_order + 1 != people[child].siblings.unwrap().len {
                        considering = child + 1;
                        continue 'outer;
                    }
                }

                Age::Younger => {
                    if birth_order != 0 {
                        considering = child - 1;
                        continue 'outer;
                    }
                }
            }

            if let Some(parent) = people[child].parent {
                child = parent;
            } else {
                break;
            }
        }
        return None;
    }
}

fn valid_child(config: &MonarchConfig, person: &Person) -> bool {
    match config.sex_pref {
        SexPref::Male => person.sex == Sex::Male,
        SexPref::Any => true,
    }
}

// TODO: What if we have a smart strategy that depends on other people?
// Then we would still only care about the previous generations, so it should be
// fine.
#[must_use]
fn generate_children<R: Rng>(
    rng: &mut R,
    people: &mut Vec<Person>,
    parent_i: usize,
) -> Option<FloatingSlice> {
    let parent = &people[parent_i];

    match parent.first_child {
        ChildStatus::Yes(i) => return Some(i),
        ChildStatus::No => return None,
        ChildStatus::Maybe => {}
    }

    let mut new_children: Vec<Person> = Vec::new();

    let parent_birth = parent.time_born;
    let parent_death = parent.time_death;

    if let Some(mut current_time) = parent.time_child {
        for i in 0..3 {
            let age = current_time - parent_birth;
            assert!(age.is_positive());
            if current_time >= parent_death || age >= 40.0 {
                break;
            }

            // We don't filter generated children
            let new_person = random_person(rng, current_time, Some(parent_i), SexPref::Any, i);
            new_children.push(new_person);
            let next_child_time = Gamma::new(2.5, 1.0).unwrap().sample(rng);
            current_time += next_child_time + (9.0 / 12.0);
        }
    }

    let children = add_children(people, new_children);
    people[parent_i].first_child = children.into();
    children
}

fn add_children(people: &mut Vec<Person>, mut children: Vec<Person>) -> Option<FloatingSlice> {
    if children.is_empty() {
        None
    } else {
        let first_i = people.len();
        let len = children.len();
        for child in &mut children {
            child.siblings = Some(FloatingSlice { position: first_i, len });
        }

        people.extend_from_slice(&children);
        Some(FloatingSlice { position: first_i, len: children.len() })
    }
}

fn start_population<R: Rng>(rng: &mut R, config: &MonarchConfig) -> Vec<Person> {
    let mut main_guy = random_person(rng, 0.0, None, config.sex_pref, 0);
    main_guy.siblings = Some(FloatingSlice { position: 0, len: 1 });

    vec![main_guy]
}

fn random_person<R: Rng>(
    rng: &mut R,
    current_time: f64,
    parent: Option<usize>,
    sex_pref: SexPref,
    birth_order: usize,
) -> Person {
    let sex = match sex_pref {
        SexPref::Male => Sex::Male,
        SexPref::Any => rng.random(),
    };

    Person {
        parent,
        sex,
        time_born: current_time,
        time_death: current_time + time_to_death(rng),
        time_child: Some(current_time + time_to_first_child(rng)),
        first_child: ChildStatus::Maybe,
        siblings: None,
        birth_order,
    }
}

fn time_to_death<R: Rng>(rng: &mut R) -> f64 {
    rng.sample(Weibull::new(87.1, 8.0).unwrap())
}

fn time_to_first_child<R: Rng>(rng: &mut R) -> f64 {
    rng.sample(Normal::new(29.0, 2.2).unwrap())
}
