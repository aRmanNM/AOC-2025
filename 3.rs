
use std::fs;

fn main() {
    let content = fs::read_to_string("./3.txt").expect("failed to read file.");

    let lines: Vec<&str> = content.lines().collect();

    let mut sum = 0;

    for line in lines {
        let mut index_to_continue = 0;

        let mut max_left = 0;
        let mut max_right = 0;

        let line_chars: Vec<char> = line.chars().collect();
        
        // get max_left
        for index in 0..line_chars.len()-1 {
            let number = line_chars[index].to_digit(10).unwrap();
            if number > max_left {
                max_left = number;
                index_to_continue = index;
            }

            if max_left == 9 {
                break;
            }
        }
        
        // get max_right
        for index in index_to_continue+1..line_chars.len() {
            let number = line_chars[index].to_digit(10).unwrap();
            if number > max_right {
                max_right = number;
            }

            if max_right == 9 {
                break;
            }
        }

        //println!("line: {}", line);
        //println!("max_left: {} - max_right: {}", max_left, max_right);
        
        sum = sum + max_left * 10 + max_right;
    }

    println!("result is: {}", sum);
}
