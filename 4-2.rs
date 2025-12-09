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

    loop {
        let count = check_matrix(&mut matrix);

        if count == 0 {
            break;
        }

        refresh_matrix(&mut matrix);

        counter = counter + count;
    }

    println!("result is: {}", counter);
}

fn refresh_matrix(matrix: &mut [[char; 139]; 139]) {
    for i in 0..139 {
        for j in 0..139 {
            if matrix[i][j] == 'x' {
                matrix[i][j] = '.';
            }
        }
    }
}

fn check_matrix(matrix: &mut [[char; 139]; 139]) -> u16 {
    let mut count: u16 = 0;
    for i in 0..139 {
        for j in 0..139 {
            let mut adjacent_roll_counter: u8 = 0;
            if matrix[i][j] != '@' {
                continue;
            }

            if i > 0 && j > 0 && (matrix[i - 1][j - 1] == '@' || matrix[i - 1][j - 1] == 'x') {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i > 0 && (matrix[i - 1][j] == '@' || matrix[i - 1][j] == 'x') {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i > 0 && j < 138 && (matrix[i - 1][j + 1] == '@' || matrix[i - 1][j + 1] == 'x') {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if j > 0 && (matrix[i][j - 1] == '@' || matrix[i][j - 1] == 'x') {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if j < 138 && (matrix[i][j + 1] == '@' || matrix[i][j + 1] == 'x') {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i < 138 && j > 0 && (matrix[i + 1][j - 1] == '@' || matrix[i + 1][j - 1] == 'x') {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i < 138 && (matrix[i + 1][j] == '@' || matrix[i + 1][j] == 'x') {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if i < 138 && j < 138 && (matrix[i + 1][j + 1] == '@' || matrix[i + 1][j + 1] == 'x') {
                adjacent_roll_counter = adjacent_roll_counter + 1;
            }

            if adjacent_roll_counter < 4 {
                count = count + 1;
                matrix[i][j] = 'x';
            }
        }
    }

    return count;
}
