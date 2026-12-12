use std::{cmp::Ordering, collections::HashMap};

use plotters::prelude::*;
use rand::{Rng, RngExt};
use rand_distr::{
    Normal, Weibull,
    num_traits::{Float, Signed},
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Sex {
    Male,
    Female,
}

#[derive(Debug, Clone)]
struct Person {
    lineage: Vec<usize>,
    sex: Sex,
    time_born: f64,
    time_death: f64,
    time_child: Option<f64>,
    children: Option<Vec<usize>>,
}

fn main() {
    let mut rng = rand::rng();
    let runs = 1000;
    let mut dists = Vec::new();
    for _ in 0..runs {
        let dist = simulate_monarchy(&mut rng, 2000.0, 1);
        dists.push(dist);
    }

    let avg = average_dist(&dists);
    save_graph(avg, "graph.png").unwrap();
}

fn average_dist(dists: &[AgeDistribution]) -> AgeDistribution {
    let bucket_size = dists.first().unwrap().bucket_size;

    let mut out = AgeDistribution::new(bucket_size);
    for dist in dists {
        assert!(dist.bucket_size == bucket_size);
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

fn save_graph(dist: AgeDistribution, file_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new(file_name, (1000, 800)).into_drawing_area();

    root.fill(&WHITE)?;

    let max = ((dist.buckets.len() + 1) * dist.bucket_size) as u32;

    let mut chart = ChartBuilder::on(&root)
        .x_label_area_size(35)
        .y_label_area_size(50)
        .margin(5)
        .caption("Monarch", ("sans-serif", 50.0))
        .build_cartesian_2d(20..110u32, 0.0f64..0.03f64)?;

    chart
        .configure_mesh()
        .disable_x_mesh()
        .bold_line_style(WHITE.mix(0.3))
        .y_desc("Probability")
        .x_desc("Age")
        .axis_desc_style(("sans-serif", 15))
        .draw()?;

    let bucket_size = dist.bucket_size as u32;

    chart.draw_series(dist.buckets.into_iter().enumerate().map(|(i, b)| {
        let x0 = i as u32 * bucket_size;
        let x1 = x0 + bucket_size;
        let color = ViridisRGB.get_color(0.5);
        Rectangle::new([(x0, 0.0), (x1, b)], color.filled())
    }))?;

    // To avoid the IO failure being ignored silently, we manually call the
    // present function
    root.present().expect("Unable to write result to file, please make sure 'plotters-doc-data' dir exists under current dir");
    println!("Result has been saved to {}", file_name);

    Ok(())
}

struct AgeDistribution {
    bucket_size: usize,
    buckets: Vec<f64>,
}

impl AgeDistribution {
    fn new(bucket_size: usize) -> Self {
        Self { buckets: Vec::new(), bucket_size }
    }

    fn expand_to_buckets(&mut self, n: usize) {
        if self.buckets.len() < n {
            self.buckets.resize_with(n, || 0.0);
        }
    }
}

fn simulate_monarchy<R: Rng>(rng: &mut R, years: f64, bucket_size: usize) -> AgeDistribution {
    let mut people: HashMap<usize, Person> = start_population(rng);
    let mut current_monarch = 0;

    // We skip the first monarch
    let mut monarch_lifes: Vec<(f64, f64)> = Vec::new();
    let monarch_start: f64 = people.get(&current_monarch).unwrap().time_death;

    loop {
        let monarch_person = people.get(&current_monarch).unwrap();

        if monarch_person.time_born > years {
            break;
        }

        current_monarch = match find_next_monarch(rng, &mut people, current_monarch) {
            Some(new_monarch) => {
                let new_monarch_person = people.get(&new_monarch).unwrap();
                monarch_lifes.push((new_monarch_person.time_born, new_monarch_person.time_death));
                new_monarch
            }
            None => break,
        }
    }
    to_distribution(bucket_size, &monarch_lifes, monarch_start)
}

struct ReignInfo {
    start_age: f64,
    end_age: f64,
}

fn to_distribution(
    bucket_size: usize,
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
        let min_bucket = (reign.start_age / (bucket_size as f64)).floor() as usize;
        let max_bucket = (reign.end_age / (bucket_size as f64)).floor() as usize;

        out.expand_to_buckets(max_bucket + 1);

        match min_bucket.cmp(&max_bucket) {
            Ordering::Less => {
                // First bucket

                let end_of_bucket = ((min_bucket + 1) * bucket_size) as f64;
                assert!(reign.start_age <= end_of_bucket);
                out.buckets[min_bucket] += end_of_bucket - reign.start_age;

                // Middle buckets
                for i in (min_bucket + 1)..max_bucket {
                    out.buckets[i] += bucket_size as f64;
                }

                // Last bucket
                let start_of_bucket = (max_bucket * bucket_size) as f64;
                assert!(start_of_bucket <= reign.end_age);
                out.buckets[max_bucket] += reign.end_age - start_of_bucket;
            }
            Ordering::Equal => {
                let diff = reign.end_age - reign.start_age;
                assert!(diff <= bucket_size as f64);
                out.buckets[min_bucket] += diff;
            }
            Ordering::Greater => unreachable!(),
        }
    }

    for bucket in &mut out.buckets {
        *bucket /= total_years;
    }

    out
}

// This is basically a depth first search, but as we're traversing up and down
// we check if any of them are valid as the new monarch, and doesn't traverse
// down if we've gone too far forward in time. Returns None if no new monarch is
// found. TODO: I should probably use better data structures. Maybe each person
// could have a reference to its sibling/parent/first child?
fn find_next_monarch<R: Rng>(
    rng: &mut R,
    people: &mut HashMap<usize, Person>,
    monarch: usize,
) -> Option<usize> {
    let death_date = people.get(&monarch).unwrap().time_death;
    let mut considering = monarch;
    'outer: loop {
        let considering_person = &people.get(&considering).unwrap().clone();

        // If the person we're considering was born before the death of the
        // previous monarch
        if considering_person.time_born <= death_date {
            // ... and died after them...
            if death_date < considering_person.time_death {
                // ... then they might be the new monarch
                if valid_child(considering_person) {
                    return Some(considering);
                }
            }

            // ... if not, maybe one of their children was.
            let children = match &considering_person.children {
                Some(x) => x,
                None => &generate_children(rng, people, considering),
            };

            if let Some(i) = children.get(0) {
                considering = *i;
                continue;
            }
        }

        // If the person we're considering wasn't born before the death of the
        // previous monarch, or they and their children aren't valid
        // monarchs, then we have to consider people later in line

        // Go to sibling / parent
        let mut parents = considering_person.lineage.clone();
        let mut child = considering;

        while let Some(parent) = parents.pop() {
            let parent_people = people.get(&parent).unwrap();
            let children = match &parent_people.children {
                Some(x) => x,
                None => &generate_children(rng, people, parent),
            };

            let mut after = false;
            for &i in children {
                if after {
                    considering = i;
                    continue 'outer;
                }
                if i == child {
                    after = true;
                }
            }

            // We didn't find a
            child = parent;
        }
        return None;
    }
}

fn valid_child(person: &Person) -> bool {
    true
}

// TODO: What if we have a smart strategy that depends on other people?
// Then we would still only care about the previous generations, so it should be
// fine.
#[must_use]
fn generate_children<'a, R: Rng>(
    rng: &mut R,
    people: &'a mut HashMap<usize, Person>,
    parent_i: usize,
) -> &'a Vec<usize> {
    let mut out = Vec::new();
    let parent = people.get(&parent_i).unwrap();
    let mut lineage = parent.lineage.clone();
    lineage.push(parent_i);

    let parent_birth = parent.time_born;
    let parent_death = parent.time_death;

    let total = people.len();

    if let Some(mut current_time) = parent.time_child {
        for j in total..(total + 3) {
            let age = current_time - parent_birth;
            assert!(age.is_positive());
            if age >= parent_death || age >= 40.0 {
                break;
            }
            let new_person = random_person(rng, current_time, lineage.clone());
            people.insert(j, new_person);
            out.push(j);
            current_time += 1.0 + (9.0 / 12.0);
        }
    }

    let parent2 = people.get_mut(&parent_i).unwrap();

    parent2.children = Some(out);

    parent2.children.as_ref().unwrap()
}

fn start_population<R: Rng>(rng: &mut R) -> HashMap<usize, Person> {
    let mut people = HashMap::new();
    people.insert(0, random_person(rng, 0.0, Vec::new()));

    people
}

fn random_person<R: Rng>(rng: &mut R, current_time: f64, lineage: Vec<usize>) -> Person {
    let sex = if rng.random_bool(0.5) { Sex::Male } else { Sex::Female };

    Person {
        lineage,
        sex,
        time_born: current_time,
        time_death: current_time + time_to_death(rng),
        time_child: Some(current_time + time_to_first_child(rng)),
        children: None,
    }
}

fn time_to_death<R: Rng>(rng: &mut R) -> f64 {
    rng.sample(Weibull::new(87.1, 8.0).unwrap())
}

fn time_to_first_child<R: Rng>(rng: &mut R) -> f64 {
    rng.sample(Normal::new(29.0, 2.2).unwrap())
}
