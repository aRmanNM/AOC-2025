use std::fs;
// use std::any::type_name_of_val;

fn main() {
    let content = fs::read_to_string("./2.txt").expect("failed to read file.");

    // println!("{}", type_name_of_val(&content));

    let mut sum = 0;

    for range in content.split(',') {
        let range_values: Vec<&str> = range.split('-').collect();
        let start: i64 = range_values[0].parse::<i64>().expect("failed to parse string.");
        let end: i64 = range_values[1].parse::<i64>().expect("failed to parse string.");

        for num in start..end {
            let num_string: String = num.to_string();
            let (left, right) = num_string.split_at(num_string.len() / 2);
            if left == right {
                sum = sum + num;
            }
        }
    }

    println!("result is: {}", sum);
}
