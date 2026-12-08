
use std::cmp::Ordering;
use std::io::{BufRead, BufReader};
use std::fs::File;
use std::str::Chars;
use std::collections::HashMap;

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

fn read_file_as_string_vec(path: &str) -> Vec<String> {
    let values: Vec<String> = Vec::new();

    let reader = BufReader::new(File::open(path).expect("Cannot open file"));

    let values: Vec<String> = reader
        .lines()
        .map(|line| {
            line
                .expect("Could not read line")
                .parse::<String>()
                .expect("Could not parse line")
        })
        .collect();

    return values
}

fn read_file_as_line_char_vec(path: &str) -> Vec<Vec<char>> {
    let values: Vec<String> = Vec::new();

    let reader = BufReader::new(File::open(path).expect("Cannot open file"));

    let values: Vec<Vec<char>> = reader
        .lines()
        .map(|line| {
            line
                .expect("Could not read line")
                .parse::<String>()
                .expect("Could not parse line")
                .chars()
                .collect()
        })
        .collect();

    return values;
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

        //let cur_path_string = path_order[path_index];

        distance += 1;

        if path_order[path_index] == program[program_index] {
            program_index += 1;
        }

        path_index += 1;
        path_index %= path_order.len();

    }

    distance

}

#[derive(Default, Debug, PartialEq, Clone, Copy)]
struct Position {
    x: usize,
    y: usize,
}

#[derive(Default, Debug)]
struct Square {
    top_left: Position,
    distance: usize,
    rotation: usize,
}

impl Square {

    fn get_top_right(&self) -> Position {
        Position {
            x: self.top_left.x + self.distance,
            y: self.top_left.y,
        }
    }

    fn get_bottom_left(&self) -> Position {
        Position {
            x: self.top_left.x,
            y: self.top_left.y + self.distance,
        }
    }

    fn get_bottom_right(&self) -> Position {
        Position {
            x: self.top_left.x + self.distance,
            y: self.top_left.y + self.distance,
        }
    }

    fn is_valid(&self, grid: &[Vec<char>]) -> bool {

        if self.top_left.y + self.distance > grid.len() - 1 {
            return false
        }

        if self.top_left.x + self.distance > grid.len() - 1 {
            return false
        }

        let top_right = self.get_top_right();
        let bottom_left = self.get_bottom_left();
        let bottom_right = self.get_bottom_right();

        if grid[top_right.y][top_right.x] != '#' {
            return false;
        }

        if grid[bottom_left.y][bottom_left.x] != '#' {
            return false;
        }

        if grid[bottom_right.y][bottom_right.x] != '#' {
            return false;
        }

        true
    }
}

fn is_tree(value: char) -> bool {
    value == '#'
}

fn count_squares(grid: &[Vec<char>]) -> u32 {
    
    //println!("tg: {test_grid:?}");

    let total_rows = grid.len();
    let total_columns = grid[0].len();

    // lets assume a square for now.
    debug_assert!(total_rows == total_columns);

    let mut trees: Vec<Position> = Vec::new();

    // Parse the first column
    for (row_index, row) in grid.into_iter().enumerate() {
        for (col_index, r_value) in row.into_iter().enumerate() {

            if !is_tree(*r_value) {
                continue;
            }
            trees.push(Position {
                x: col_index,
                y: row_index,
            });
        }
    }

    //let mut squares: Vec<Square> = Vec::new();
    let mut squares = 0;

    for tree in &trees {

        let max_pos = tree.x;

        let max_dist = (total_rows - 1) - max_pos;

        for dist in 1..=max_dist {

            let square = Square {
                top_left: tree.clone(),
                distance: dist,
                rotation: 0,
            };

            let is_valid = square.is_valid(grid);

            if is_valid {
                squares += 1;
            }

        };

    }

    return squares;

}

fn can_construct(pattern: &Vec<char>, prompt: &Vec<char>) -> (bool, u32) {

    let mut pattern = pattern.clone();
    let mut can_construct = true;
    let mut invalid_position: u32 = 0;

    for (i, v) in prompt.into_iter().enumerate() {
        let position = i % pattern.len();

        if v == &'?' {
            continue;
        }

        if pattern[position] == *v {
            continue;
        }

        if pattern[position] == '?' {
            pattern[position] = *v;
            continue;
        }

        can_construct = false;
        invalid_position = i as u32;
        break;
    }

    (can_construct, invalid_position)
}

fn compute_minimum_instructions(prompt: Vec<Vec<char>>) -> u32 {

    let mut instruction_count = 0;

    for current_line in &prompt {

        let mut instructions: Vec<char> = vec!['?'];

        let mut construct_valid = can_construct(&instructions, &current_line);

        while !construct_valid.0 {
            //let character = current_line[construct_valid.1 as usize];
            let insert_position = ((construct_valid.1 as usize) + 1) % instructions.len();
            instructions.insert(insert_position, '?');
            construct_valid = can_construct(&instructions, &current_line);
        }

        instruction_count += instructions.len();

    }

    instruction_count as u32

}

// This is god awful.
fn parse_instruction(current_value: usize, instruction: &str) -> usize {

    if instruction == "[oct]" {
        let oct = format!("{:o}", current_value);
        return oct.parse::<usize>().expect("Could not parse number");
    }

    if instruction == "[bksp]" {
        return current_value / 10;
    }

    // Get rid of the brackets
    let mut instruction = instruction.trim_matches(|c| c == '[' || c == ']');

    if instruction.len() == 1 {
        return format!("{}{}", current_value, instruction).parse::<usize>().expect("Could not parse number");
    }

    let instruction_as_chars: Vec<char> = instruction.chars().collect();

    if instruction.len() == 4 {
        let mut value = format!("{}", current_value);
        value = value.replace(&String::from(instruction_as_chars[0]), &String::from(instruction_as_chars[3]));
        return value.parse::<usize>().expect("Could not parse number");
    }

    if instruction_as_chars[0] == '*' {
        let multiply = String::from(instruction_as_chars[1]).parse::<usize>().expect("Could not parse number");
        return current_value * multiply;
    }

    if instruction_as_chars[0] == '/' {
        let divisor = String::from(instruction_as_chars[1]).parse::<usize>().expect("Could not parse number");
        return current_value / divisor;
    }

    0
}

fn day05(prompt: String) -> u32 {

    let instructions: Vec<&str> = prompt.split(" ").collect();
    let mut count = 1;

    for inst in &instructions {
        parse_instruction(0, inst);
    }

    let total_instructions = instructions.len();

    let mut combinations: Vec<Vec<&str>> = vec![];

    // + 1 accounts for a no instruction
    let total_combinations = (total_instructions + 1).pow(3);

    // There's a better way of doing this but whatevs.
    for i in 0..total_combinations {

        let total = total_instructions + 1;

        let first_instruction = i % total;
        let second_instruction = (i / total) % total;
        let third_instruction = (i / (total * total)) % total;

        let mut instruction_vec = vec![];

        if first_instruction < total_instructions {
            instruction_vec.push(instructions[first_instruction])
        }

        if second_instruction < total_instructions {
            instruction_vec.push(instructions[second_instruction]);
        }

        if third_instruction < total_instructions {
            instruction_vec.push(instructions[third_instruction]);
        }

        //println!("{:?}", &instruction_vec);
        combinations.push(instruction_vec);
    }

    let values: Vec<usize> = combinations.into_iter().map(|value: Vec<&str>| {
        value.into_iter().fold(0, |acc, element| {
            parse_instruction(acc, element)
        })
    }).collect();

    let mut unique_values = Vec::new();

    for value in &values {
        if unique_values.contains(value) {
            continue;
        }

        unique_values.push(*value);
    }

    let total = (&unique_values).into_iter().fold(0, |acc, element| {
        acc + element
    });

    total as u32
}

fn day05_02(prompt: String) -> u32 {

    let instructions: Vec<&str> = prompt.split(" ").collect();
    let mut count = 1;

    let mut unique: Vec<usize> = Vec::new();
    let mut parse: Vec<(usize, Vec<&str>)> = Vec::new();
    let mut total = 0;

    unique.push(0);
    parse.push((0, instructions.clone()));

    let mut index = 0;

    while index < unique.len() {
        let value = unique[index];

        for inst in &instructions {
            let result = parse_instruction(value, inst);

            if result <= 9999 && !unique.contains(&result) {
                unique.push(result);
                total += result;
            }
        }

        index += 1;
    }

    total as u32
}

fn is_edge(point: &Vec<usize>) -> bool {
    point.len() == 3
}

fn is_corner(point: &Vec<usize>) -> bool {
    point.len() == 2
}

fn day06_01(connections: Vec<Vec<char>>) -> u32 {

    let mut connection_lines: Vec<Vec<u32>> = Vec::new();
    let mut ids: Vec<u32> = Vec::new();
    let mut index: usize = 0;

    for connection in connections {
        let mut values: Vec<u32> = Vec::new();
        let mut num: String = String::new();

        for character in connection {
            if !character.is_ascii_digit() {
                let number = num.parse::<u32>().expect("Could not parse number");
                num = String::new();
                values.push(number);

                if !ids.contains(&number) {
                    ids.push(number);
                    index = index + 1;
                }
                continue;
            }

            num.push(character);

        }

        let num = num.parse::<u32>().expect("Could not parse number");
        values.push(num);

        if !ids.contains(&num) {
            ids.push(num);
        }

        connection_lines.push(values);

    }

    let mut point_connections: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];

    for line in connection_lines {
        let id = &line[0];
        let Some(id_pos) = (&ids).into_iter().position(|e| e == id) else {
            continue;
        };

        for connect_id in &line[1..line.len()] {
            let Some(connect_pos) = &(ids.clone()).into_iter().position(|e| e == *connect_id) else {
                continue;
            };

            point_connections[id_pos].push(*connect_pos);
            point_connections[*connect_pos].push(id_pos);

        }
    }

    let corners: Vec<Vec<usize>> = point_connections.clone().into_iter().filter(|e| e.len() == 2).collect();
    let edges: Vec<Vec<usize>> = point_connections.clone().into_iter().filter(|e| e.len() == 3).collect();
    let inner: Vec<Vec<usize>> = point_connections.clone().into_iter().filter(|e| e.len() == 4).collect();

    let width_edge_count = edges.len() / 4;
    let width = width_edge_count + 2;

    let mut node = &corners[0];
    let Some(mut position) = point_connections.clone().into_iter().position(|e| &e == node) else {
        return 0;
    };

    let mut visited: Vec<usize> = Vec::new();
    visited.push(position);

    let mut index = 0;
    let mut next_position = node[index];

    let mut has_visited = visited.contains(&next_position);
    let mut is_next_corner = is_corner(&point_connections[next_position]);

    while has_visited || !is_next_corner {
        next_position = node[index];

        has_visited = visited.contains(&next_position);
        is_next_corner = is_corner(&point_connections[next_position]);

        if (!has_visited && (is_corner(&point_connections[next_position]) || is_edge(&point_connections[next_position]))) {
            node = &point_connections[next_position];
            visited.push(next_position);
            index = 0;
            next_position = node[index];
            continue;
        }

        index += 1;

    }

    node = &point_connections[visited[visited.len() - 1]];
    next_position = node[0];

    let mut remaining_nodes: Vec<&usize> = node.into_iter().filter(|e| !visited.contains(e)).collect();

    while remaining_nodes.len() > 0 {

        let mut the_node: usize = *remaining_nodes[0];
        
        let mut next_node: &Vec<usize> = &point_connections[*remaining_nodes[0]];
        let mut total_visited = next_node.into_iter().filter(|e| visited.contains(e)).count();

        for node in &remaining_nodes {
            let node_id = **node;
            let node = &point_connections[node_id];
            let total_connections = node.into_iter().filter(|e| visited.contains(e)).count();

            if total_connections > total_visited {
                the_node = node_id;
                next_node = node;
            }
        }

        node = next_node;
        visited.push(the_node);
        remaining_nodes = node.into_iter().filter(|e| !visited.contains(e)).collect();
    }
        
    let mid_index = (visited.len() / 2);
    let visited_ids: Vec<u32> = (&visited).into_iter().map(|e| ids[*e]).collect();

    visited_ids[mid_index] as u32
}

struct I32Position {
    x: i32,
    y: i32,
}

struct Location {
    position: Option<I32Position>,
    inst: String,
}

fn day07_01(lines: &Vec<String>) {

    //let items: HashMap<String, Location> = HashMap::new();

    for line in lines {

        let line_split: Vec<&str> = line.split(' ').collect();
        let id = line_split[0];

        println!("Id: {}", id);
        println!("Line: {}", line);
    }
}

fn day08_01(lines: &Vec<String>, offset: usize) -> String {

    let seed: Vec<&str> = lines[0].split(": ").collect();
    let seed: String = String::from(seed[1]);

    let start: Vec<&str> = lines[1].split(": ").collect();
    let mut start: usize = String::from(start[1]).parse::<usize>().expect("Could not parse number");
    start = start + offset;

    let length: Vec<&str> = lines[2].split(": ").collect();
    let length: usize = String::from(length[1]).parse::<usize>().expect("Could not parse number");

    let mut pass_chars: Vec<char> = seed.chars().collect();
    let mut index = 0;

    while pass_chars.len() < (start + length) {

        let end_pos = index + (index + 1);
        let char_slice = &pass_chars.clone()[index..end_pos];

        println!("Slice: {:?}", char_slice);
        
        for index in 0..char_slice.len() {
            let position = char_slice.len() - 1 - index;
            let character = char_slice[position];

            println!("Index: {}, Pos: {}, Char: {}", index, position, character);

            pass_chars.push(character);

        }


        println!("Pass: {:?}", pass_chars);

        index += 1;
    }

    let pass = &pass_chars[(start-1)..((start - 1) + length)];
    let mut pass_string = String::new();

    for character in pass {
        pass_string.push(*character);
    }

    return pass_string;
    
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

    let input = read_file_as_line_char_vec("./inputs/input_03.txt");
    let result = count_squares(&input);
    println!("Result {:?}", result);

    let input = read_file_as_line_char_vec("./inputs/input_04.txt");
    let result = compute_minimum_instructions(input.clone());
    println!("Day 4, Part 1: {}", result);

    let input = input.into_iter().fold(Vec::new(), |mut acc, element| {
        acc.extend_from_slice(&element);
        acc
    });
    let input = vec![input];
    let result = compute_minimum_instructions(input.clone());
    println!("Day 4, Part 2: {}", result);

    let input = read_file_as_string("./inputs/input_05.txt");
    let result = day05(input.clone());
    println!("Day 5, Part 1: {}", result);

    let result = day05_02(input);
    println!("Day 5, Part 2: {}", result);

    let input = read_file_as_line_char_vec("./inputs/input_06.txt");
    let result = day06_01(input);
    println!("Day 6, Part 1: {}", result);


}

#[cfg(test)]
mod tests {
    use super::*;

    /*#[test]
    fn test_total_squares() {
        let input = read_file_as_string_vec("./inputs/test_03_2.txt");
        let result = count_squares(&input);

        //assert_eq!(30, result);
    }*/

    /*#[test]
    fn test_minimum_instructions() {
        let input = read_file_as_string_vec("./inputs/input_04.txt");
        let result = compute_minimum_instructions(input);

        assert_eq!(500, result);
    }*/

    /*#[test]
    fn day_05_test() {
        let input = read_file_as_string("./inputs/test_05.txt");
        let result = day05(input.clone());

        let result_2 = day05_02(input);

        assert_eq!(4268, result);
        assert_eq!(35332647, result_2);

    }*/

    /*#[test]
    fn day_06_test() {

        let input = read_file_as_line_char_vec("./inputs/input_06.txt");
        let result = day06_01(input);

        assert_eq!(6, result);

    }*/

    /*#[test]
    fn day_07_test() {
        let input = read_file_as_string_vec("./inputs/test_07.txt");
        day07_01(&input);

        

        assert!(false)
    } */

    #[test]
    fn day_08_test() {
        let input = read_file_as_string_vec("./inputs/input_08.txt");
        //let result = day08_01(&input, 100000000000000);
        let result = day08_01(&input, 0);

        assert_eq!("dceacbed", result);
    }
}
