use std::fs;

fn main() {
    let content = fs::read_to_string("./4.txt").expect("failed to read file.");

    let lines: Vec<&str> = content.lines().collect();

    //println!("columns: {}", lines[0].len()); // 139
    //println!("rows: {}", lines.len()); // 139

    let mut matrix: [[char; 139]; 139] = [['.'; 139]; 139];

    let mut counter: u16 = 0;

    // init matrix
    for i in 0..139 {
        let line_chars: Vec<char> = lines[i].chars().collect();
        for j in 0..139 {
            matrix[i][j] = line_chars[j];
        }
    }

    // check matrix :|
    for i in 0..139 {
        for j in 0..139 {
            let mut adjacent_roll_counter: u8 = 0;
            if matrix[i][j] != '@' {
                continue;
            }

            if i > 0 && j > 0 && matrix[i - 1][j - 1] == '@' {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i > 0 && matrix[i - 1][j] == '@' {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i > 0 && j < 138 && matrix[i - 1][j + 1] == '@' {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if j > 0 && matrix[i][j - 1] == '@' {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if j < 138 && matrix[i][j + 1] == '@' {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i < 138 && j > 0 && matrix[i + 1][j - 1] == '@' {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i < 138 && matrix[i + 1][j] == '@' {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i < 138 && j < 138 && matrix[i + 1][j + 1] == '@' {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if adjacent_roll_counter < 4 {
                counter = counter + 1;
            }
        }
    }

    println!("result is: {}", counter);
}
