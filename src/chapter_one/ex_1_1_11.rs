pub fn sol() {
    let ary = [
        [false, true, true, true, false],
        [false, true, false, false, true,],
        [true, true, false, false, true],
        [true, false, false, true, false,]
    ];
    
    let rows = ary.len();
    let columns = ary[0].len();

    print!(" ");
    for i in 0..rows {
        print!("{} ", {i});
    }
    print!("\n");
    for i in 0..rows {
        print!("{} ", i);
        for j in 0..columns {
            if ary[i][j] {
                print!("* ");
            } else {
                print!("  ");
            }
        }
        print!("\n");
    }
}
