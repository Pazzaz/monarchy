use std::cmp::Ordering;

use plotters::prelude::*;
use rand::{Rng, RngExt};
use rand_distr::{Distribution, Gamma, Normal, StandardUniform, Weibull, num_traits::Signed};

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

struct SimulationConfig {
    bucket_size: f64,
    runs: usize,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Age {
    Younger,
    Older,
}

impl Age {
    fn to_str(&self) -> &'static str {
        match self {
            Age::Younger => "young",
            Age::Older => "old",
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum SexPref {
    Male,
    Any,
}

impl SexPref {
    fn to_str(&self) -> &'static str {
        match self {
            SexPref::Male => "only male",
            SexPref::Any => "any sex",
        }
    }
}

struct MonarchConfig {
    age_pref: Age,
    sex_pref: SexPref,
}

impl MonarchConfig {
    fn new(age_pref: Age, sex_pref: SexPref) -> Self {
        Self { age_pref, sex_pref }
    }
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

fn to_label(configs: &[MonarchConfig]) -> String {
    let equal_age_pref = all_equal_to(configs.iter().map(|x| x.age_pref));
    let equal_sex_pref = all_equal_to(configs.iter().map(|x| x.sex_pref));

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

        let part_s = part.join(", ");
        if !part_s.is_empty() {
            parts.push(format!("({})", part_s));
        }
    }
    let heir_preference = parts.join("→");

    out.push_str(&heir_preference);

    let mut constants = Vec::new();

    if let Some(age_pref) = equal_age_pref {
        constants.push(age_pref.to_str());
    }

    if let Some(sex_pref) = equal_sex_pref {
        constants.push(sex_pref.to_str());
    }

    if !constants.is_empty() {
        if !out.is_empty() {
            out.push_str("; ");
        }
        let constants_s = constants.join(", ");
        out.push_str(&constants_s);
    }

    out
}

fn main() {
    let config = SimulationConfig { bucket_size: 1.0, runs: 5000 };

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

    let mut results: Vec<(String, AgeDistribution)> = Vec::new();

    for monarch_config in monarch_configs {
        let mut rng = rand::rng();

        let res = monarchy_dist(&mut rng, &config, &monarch_config);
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
    dist: AgeDistribution,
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

fn average_dist(dists: &[AgeDistribution]) -> AgeDistribution {
    // Crashes here, for unwrapping a None value
    let bucket_size = dists.first().unwrap().bucket_size;

    let mut out = AgeDistribution::new(bucket_size);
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

fn save_graph(
    dists: &[(String, AgeDistribution)],
    file_name: &str,
    line: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = SVGBackend::new(file_name, (1000, 800)).into_drawing_area();

    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .x_label_area_size(50)
        .y_label_area_size(80)
        .margin(20)
        .margin_right(40)
        .caption("Monarch", ("sans-serif", 50.0))
        .build_cartesian_2d(20.0..110.0f64, 0.0f64..0.03f64)?;

    chart
        .configure_mesh()
        .disable_x_mesh()
        .bold_line_style(WHITE.mix(0.3))
        .y_desc("Probability")
        .x_desc("Age")
        .axis_desc_style(("sans-serif", 30))
        .label_style(("sans-serif", 20.0)) // tick labels
        .draw()?;

    let dists_len = dists.len();

    for (dist_i, (label, dist)) in dists.iter().enumerate() {
        let bucket_size = dist.bucket_size;
        let color = ViridisRGB.get_color(dist_i as f64 / dists_len as f64);

        let buckets = dist.buckets.iter().enumerate();

        let style = color.stroke_width(4);

        let series = if line {
            let points = buckets.map(|(i, &b)| ((i as f64 + 0.5) * bucket_size, b));
            LineSeries::new(points, style)
        } else {
            let points = buckets.flat_map(|(i, &b)| {
                let x0 = i as f64 * bucket_size;
                [(x0, b), (x0 + bucket_size, b)]
            });
            LineSeries::new(points, style)
        };

        chart.draw_series(series)?.label(label.as_str()).legend(move |(x, y)| {
            PathElement::new(vec![(x, y), (x + 20, y)], color.stroke_width(2))
        });
    }

    let marker_radius = 10;
    let (top, bottom) = (0.0025, 0.0008);

    let mut circles = Vec::new();

    for (dist_i, (_, dist)) in dists.iter().enumerate() {
        let color = ViridisRGB.get_color(dist_i as f64 / dists_len as f64);
        let avg = dist.average();
        let y = if dists_len > 1 {
            top - (top - bottom) * dist_i as f64 / (dists_len - 1) as f64
        } else {
            top
        };

        circles.extend([
            Circle::new((avg, y), marker_radius, color.filled()),
            Circle::new((avg, y), marker_radius, WHITE.stroke_width(1)),
            Circle::new((avg, y), marker_radius + 1, BLACK.stroke_width(1)),
        ]);
    }

    chart.draw_series(circles)?;

    chart
        .configure_series_labels()
        .background_style(WHITE.mix(0.8))
        .border_style(BLACK)
        .position(SeriesLabelPosition::UpperLeft)
        .label_font(("sans-serif", 20))
        .draw()?;

    // To avoid the IO failure being ignored silently, we manually call the
    // present function
    root.present().expect(
        "Unable to write result to file, please make sure 'plotters-doc-data' dir exists under current dir",
    );
    println!("Result has been saved to {}", file_name);

    Ok(())
}

struct AgeDistribution {
    bucket_size: f64,
    buckets: Vec<f64>,
}

impl AgeDistribution {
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
) -> Option<AgeDistribution> {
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
) -> AgeDistribution {
    assert!(!monarch_lifes.is_empty());

    let mut out = AgeDistribution::new(bucket_size);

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
                for i in (min_bucket + 1)..max_bucket {
                    out.buckets[i] += bucket_size;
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
                    Age::Younger => i.position,
                    Age::Older => i.position + i.len - 1,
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
                Age::Younger => {
                    if birth_order + 1 != people[child].siblings.unwrap().len {
                        considering = child + 1;
                        continue 'outer;
                    }
                }

                Age::Older => {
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

    let status = if let Some(j) = add_children(people, new_children) {
        ChildStatus::Yes(j)
    } else {
        ChildStatus::No
    };

    people[parent_i].first_child = status;

    match status {
        ChildStatus::Yes(x) => Some(x),
        ChildStatus::No => None,
        ChildStatus::Maybe => unreachable!(),
    }
}

fn add_children(people: &mut Vec<Person>, mut children: Vec<Person>) -> Option<FloatingSlice> {
    if children.len() == 0 {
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
