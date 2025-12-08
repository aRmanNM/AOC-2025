
use std::fs;

fn main() {
    let content = fs::read_to_string("./2.txt").expect("failed to read file.");

    let mut sum = 0;

    for range in content.split(',') {
        let range_values: Vec<&str> = range.split('-').collect();
        let start: i64 = range_values[0].parse::<i64>().expect("failed to parse string.");
        let end: i64 = range_values[1].parse::<i64>().expect("failed to parse string.");

        // println!("start: {} - end: {}", start, end);

        for num in start..end {
            let num_string: String = num.to_string();

            for i in 1..num_string.len() {
                let mut is_invalid = true;
                let chunks: Vec<&str> = num_string
                    .as_bytes().chunks(i)
                    .map(|c| std::str::from_utf8(c).unwrap())
                    .collect();

                let mut previous_chunk = chunks[0];
                for chunk in chunks {
                    if chunk != previous_chunk {
                        is_invalid = false;
                        break;
                    } else {
                        previous_chunk = chunk;
                    }
                }

                if is_invalid == true {
                    println!("num: {}", num);
                    sum = sum + num;
                    break;
                }
            }
        }
    }

    println!("result is: {}", sum);
}
