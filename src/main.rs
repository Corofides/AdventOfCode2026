
use std::cmp::Ordering;
use std::io::{BufRead, BufReader};
use std::fs::File;

#[derive(Eq, Ord, PartialEq, Debug, Default)]
struct Entry {
    pub key: u32,
    total: u32,
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.total.cmp(&other.total))
    }
}

fn read_file_as_u32_vec(path: &str) -> Vec<u32> {

    let values: Vec<u32> = Vec::new();

    let reader = BufReader::new(File::open(path).expect("Cannot open file"));

    let values = reader
        .lines()
        .map(|line| {
            line
                .expect("Could not read line")
                .parse::<u32>()
                .expect("Could not parse number")
        })
        .collect();
    
    values
}

fn day01_1(most_common: bool, items: &[u32]) -> u32 {

    let mut vec: Vec<Entry> = vec![];

    for item in items {

        let index = vec.iter().position(|element| {
            element.key == *item
        });

        let Some(index) = index else {
            vec.push(Entry {
                key: *item,
                total: 1,
            });
            continue;
        };

        vec[index].total += 1;

    }

    vec.sort();

    if most_common {
        vec.reverse();
    }

    let mut result = 1;

    for (index, element) in vec.iter().enumerate() {

        result = result * element.key;

        if index >= 2 {
            break;
        }
    }

    result
    
}


fn main() {
    let values = read_file_as_u32_vec("./inputs/input_01.txt");
    let result = day01_1(false, &values);
    println!("result {:?}", result);
}
