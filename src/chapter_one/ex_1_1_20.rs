use std::f32::consts::LOG2_E;

pub fn sol() {
    println!("recurisve is {}", recursive(5));
}

pub fn recursive(n: i32) -> f32 {
    if n <= 0 {
        panic!("can't run ln for anything less than 1");
    }
    if n == 1 {
        return 0.;
    } else {
        return (n as f32).ln() + recursive(n-1);
    }
}
