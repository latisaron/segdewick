pub fn sol() {
    let n = 5;
    let mut value = 1;
    loop {
        if value * 2 > n {
            println!("{}", value);
            return;
        } else {
            value *= 2;
        }
    }
    
}