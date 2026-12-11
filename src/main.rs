use std::collections::HashMap;

use rand::{Rng, RngExt};
use rand_distr::{Normal, Weibull, num_traits::Signed};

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
    let mut people: HashMap<usize, Person> = start_population(&mut rng);

    let mut current_monarch = 0;

    loop {
        let monarch_person = people.get(&current_monarch).unwrap();

        if monarch_person.time_born > 2000.0 {
            break;
        }

        current_monarch = match find_next_monarch(&mut rng, &mut people, current_monarch) {
            Some(new_monarch) => {
                let new_monarch_person = people.get(&new_monarch).unwrap();
                println!(
                    "Found monarch: {} - {}",
                    new_monarch_person.time_born.round(),
                    new_monarch_person.time_death.round(),
                );
                new_monarch
            }
            None => {
                println!("Could not find monarch");
                break;
            }
        }
    }
}

// This is basically a depth first search, but as we're traversing up and down we check
// if any of them are valid as the new monarch, and doesn't traverse down if we've gone
// too far forward in time. Returns None if no new monarch is found.
// TODO: I should probably use better data structures. Maybe each person could have a reference to its sibling/parent/first child?
fn find_next_monarch<R: Rng>(
    rng: &mut R,
    people: &mut HashMap<usize, Person>,
    monarch: usize,
) -> Option<usize> {
    let death_date = people.get(&monarch).unwrap().time_death;
    let mut considering = monarch;
    'outer: loop {
        let considering_person = &people.get(&considering).unwrap().clone();

        // If the person we're considering was born before the death of the previous monarch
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

        // If the person we're considering wasn't born before the death of the previous monarch, or
        // they and their children aren't valid monarchs, then we have to consider people later in line

        // Go to sibling / parent
        let mut parents = considering_person.lineage.clone();
        let mut child = considering;

        while let Some(parent) = parents.pop() {
            let parent_people = people.get(&parent).unwrap();
            let children = match &parent_people.children {
                Some(x) => x,
                None => &generate_children(rng, people, considering),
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
    person.sex == Sex::Male
}

// TODO: What if we have a smart strategy that depends on other people?
// Then we would still only care about the previous generations, so it should be fine.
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

    let total = people.len();

    if let Some(mut current_time) = parent.time_child {
        for j in total..(total + 3) {
            let age = current_time - parent_birth;
            assert!(age.is_positive());
            if age >= 40.0 {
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
    for i in 0..5 {
        people.insert(1 + i, random_person(rng, 30.0, vec![0]));
    }

    people
}

fn random_person<R: Rng>(rng: &mut R, current_time: f64, lineage: Vec<usize>) -> Person {
    let sex = if rng.random_bool(0.5) {
        Sex::Male
    } else {
        Sex::Female
    };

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
