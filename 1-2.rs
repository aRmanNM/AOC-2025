
use std::fs;

fn main() {
    let content = fs::read_to_string("./1.txt").expect("failed to read file.");

    let lines: Vec<&str> = content.lines().collect();

    let mut current_index = 50;
    let mut counter = 0;

    for line in lines {
        let direction = line.chars().next().unwrap();
        let amount: String = line.chars().skip(1).collect();
        let amount: i16 = amount.parse::<i16>().expect("failed to parse string.");

        if direction == 'L' {
            for _n in 1..amount+1 {
                current_index = current_index + 1;

                if current_index % 100 == 0 {
                    counter = counter + 1;
                    current_index = 0;
                }
            }
        }
        else if direction == 'R' {
            for _n in 1..amount+1 {
                current_index = current_index - 1;

                if current_index % 100 == 0 {
                    counter = counter + 1;
                    current_index = 0;
                }
            }
        }

    }

    println!("result is: {}", counter);
}
