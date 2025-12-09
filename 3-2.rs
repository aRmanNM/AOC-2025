
use std::fs;

fn main() {
    let content = fs::read_to_string("./3.txt").expect("failed to read file.");

    let lines: Vec<&str> = content.lines().collect();

    let mut sum = 0;

    for line in lines {

        let mut index_to_continue = 0 ;
        
        let mut joltage_string = "".to_string();

        let line_chars: Vec<char> = line.chars().collect();

        for i in 1..13 {
            let mut max_number = 0;
            for index in index_to_continue..line_chars.len()-(12-i) {
                let number = line_chars[index].to_digit(10).unwrap();
                if number > max_number {
                    max_number = number;
                    index_to_continue = index+1;
                }

                if max_number == 9 {
                    break;
                }
            }

            joltage_string = joltage_string + &max_number.to_string();
        }
        
        //println!("line: {}", line);
        //println!("joltage: {}", joltage_string);
        
        sum = sum + joltage_string.parse::<u64>().expect("failed to parse.");
    }

    println!("result is: {}", sum);
}
