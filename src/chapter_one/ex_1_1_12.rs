pub fn sol() {
    let mut a: [usize; 10] = [0; 10];
    for i in 0..10 {
        a[i] = 9 - i;
    }
    for i in 0..10 {
        a[i] = a[a[i]];
    }
    for i in 0..10 {
        println!("{}",  a[i]);
    }
}