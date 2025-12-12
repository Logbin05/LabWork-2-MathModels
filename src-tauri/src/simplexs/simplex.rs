use crate::simplexs::structuries::SimplexTable;
use crate::simplexs::structuries::Simplex;

impl Simplex {
    pub fn new(a: Vec<Vec<f64>>, b: Vec<f64>, c: Vec<f64>) -> Self {
        let m = b.len();
        let basis = (0..m).map(|i| c.len() + i).collect();
        let mut s = Simplex {
            a,
            b,
            c,
            basis,
            tables: vec![],
        };
        s.save_table();
        s
    }

    fn save_table(&mut self) {
        self.tables.push(SimplexTable {
            a: self.a.clone(),
            b: self.b.clone(),
            c: self.c.clone(),
            basis: self.basis.clone(),
        });
    }

    fn pivot(&mut self, row: usize, col: usize) {
        let pivot = self.a[row][col];

        for j in 0..self.a[row].len() {
            self.a[row][j] /= pivot;
        }
        self.b[row] /= pivot;

        for i in 0..self.a.len() {
            if i != row {
                let factor = self.a[i][col];
                for j in 0..self.a[row].len() {
                    self.a[i][j] -= factor * self.a[row][j];
                }
                self.b[i] -= factor * self.b[row];
            }
        }

        let factor = self.c[col];
        for j in 0..self.a[row].len() {
            self.c[j] -= factor * self.a[row][j];
        }

        self.basis[row] = col;
        self.save_table();
    }

    pub fn solve(&mut self) -> (Vec<f64>, f64) {
        loop {
            let mut col = None;
            for j in 0..self.c.len() {
                if self.c[j] < -1e-9 {
                    col = Some(j);
                    break;
                }
            }

            if col.is_none() {
                break;
            }

            let col = col.unwrap();

            let mut row = None;
            let mut min_ratio = f64::INFINITY;

            for i in 0..self.a.len() {
                if self.a[i][col] > 1e-9 {
                    let ratio = self.b[i] / self.a[i][col];
                    if ratio < min_ratio {
                        min_ratio = ratio;
                        row = Some(i);
                    }
                }
            }

            let row = row.expect("Unbounded");
            self.pivot(row, col);
        }

        // восстановление x
        let n = self.c.len();
        let mut x = vec![0.0; n];

        for (i, col) in self.basis.iter().enumerate() {
            if *col < n {
                x[*col] = self.b[i];
            }
        }

        let z = x[0] - x[1];
        (x, z)
    }
}
