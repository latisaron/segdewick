use std::io::{stdin, stdout, Write};

pub fn sol() {
    let mut str = String::new();
    let mut vec: Vec<(String, i32, i32, f32)> = Vec::new();
    loop {
        stdin().read_line(&mut str).expect("did not add correct strang");
        if str.starts_with("exit") {
            break;
        }
        if let Some('\n') = str.chars().next_back() {
            str.pop();
        }
        if let Some('\r') = str.chars().next_back() {
            str.pop();
        }

        let mut line: (Option<String>, Option<i32>, Option<i32>) = (None, None, None);
        for (_index, substring) in str.split(' ').enumerate() {
            if substring.is_empty() {
                continue;
            } else {
                if line.0.is_none() {
                    line.0 = Some(substring.to_string());
                } else if line.1.is_none() {
                    line.1 = Some(substring.parse::<i32>().unwrap());
                } else if line.2.is_none() {
                    line.2 = Some(substring.parse::<i32>().unwrap());
                }
            }
        }

        if let (Some(name), Some(val_one), Some(val_two)) = line {
            vec.push((name, val_one, val_two, val_one as f32 / val_two as f32));
        }

        str = String::new();
    }
    for item in vec {
        println!("{} | {} | {} | {}", item.0, item.1, item.2, item.3);
    }
}