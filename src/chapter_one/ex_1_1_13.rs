pub fn sol() {
    let ary = [
        [1,2,3,4,5],
        [1,2,3,4,5],
        [1,2,3,4,5],
        [1,2,3,4,5],
    ];

    for i in 0..ary[0].len() {
        for j in 0..ary.len() {
            print!("{} ", ary[j][i]);
        }
        print!("\n");
    }
}

pub fn tranpose_sol() {
    let ary = [
        [1,2,3,4,5],
        [1,2,3,4,5],
        [1,2,3,4,5],
        [1,2,3,4,5],
    ];

    let rows = ary.len();
    let cols = ary[0].len();

    let mut transp_ary = vec![vec![0; rows]; cols]; // 5 rows, 4 cols
    for i in 0..rows {
        for j in 0..cols {
            transp_ary[j][i] = ary[i][j];
        }
    }
    
    for i in 0..transp_ary.len() {
        for j in 0..transp_ary[0].len() {
            print!("{} ", transp_ary[i][j]);
        }
        print!("\n");
    }
}
