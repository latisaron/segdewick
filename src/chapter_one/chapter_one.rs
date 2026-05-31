// 1.1.7

pub fn one() {
    println!("one\n");
    let mut t: f32 = 9.0;
    while ((t - 9.0).abs() / t > 0.001) {
        t = (9.0/ t + t) / 2.;
    }
    println!("{}\n", t);
}

pub fn two() {
    println!("two\n");
    let mut sum: i32 = 0;
    for i in 1..1000 {
        for j in 0..i {
            sum += 1;
        }
    }
    println!("sum is {}\n", sum);
}

pub fn three() {
    println!("three\n");
    let mut sum: i32 = 0;
    let mut i: i32 = 1;
    while i < 1000 {
        for j in 1..i {
            sum += 1;
        }
        i *= 2;
    }
    println!("sum is {}\n", sum);
}

// 1.1.8

pub fn four() {
    println!("{}\n", 'b');
    println!("{}\n", 'b'.to_ascii_lowercase() as u8 + 'c'.to_ascii_lowercase() as u8);
    println!("{}\n", ('a'.to_ascii_lowercase() as u8 + 4) as char);
}