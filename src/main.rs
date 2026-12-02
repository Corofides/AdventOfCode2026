
use std::cmp::Ordering;
use std::io::{BufRead, BufReader};
use std::fs::File;
use std::str::Chars;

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

fn read_file_as_string(path: &str) -> String {

    let result: String = String::new();
    let reader = BufReader::new(File::open(path).expect("Cannot open file"));

    let result = reader
        .lines()
        .map(|line| {
            line
                .expect("Could not read line")
                .parse::<String>()
                .expect("Could not parse string")
        })
        .fold(String::new(), |acc, element| {
            format!("{}{}", acc, element)
        });

    result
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

fn sort_char_by_distance(a: &char, b: &char) -> Ordering {
        let a: u32 = match a {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => panic!("Invalid character"),
        };

        let b: u32 = match b {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => panic!("Invalid character"),
        };

        a.cmp(&b)

}

fn day02_2(program: &str) -> String {

    let mut program: Vec<char> = program.chars().collect();

    program.sort_by(sort_char_by_distance);

    let program: String = program.into_iter().fold(String::new(), |acc, character| {
        format!("{}{}", acc, character)
    });

    String::from(program)
}

fn day02_1(program: &str) -> u32 {

    let path_order: Vec<char> = "roygbv".chars().collect();
    let program: Vec<char> = program.chars().collect();

    let mut path_index = 1;
    let mut program_index = 0;
    let mut distance = 0;

    while program_index < program.len() {

        let cur_path_string = path_order[path_index];

        distance += 1;

        if path_order[path_index] == program[program_index] {
            program_index += 1;
        }

        path_index += 1;
        path_index %= path_order.len();

    }

    distance

}


fn main() {
    let values = read_file_as_u32_vec("./inputs/input_01.txt");
    let result = day01_1(false, &values);
    println!("Result: {:?}", result);

    let program = read_file_as_string("./inputs/input_02.txt");
    let result = day02_1(&program);
    println!("Result: {:?}", result);
    let program = day02_2(&program);
    let result = day02_1(&program);
    println!("Result {:?}", result);
}
