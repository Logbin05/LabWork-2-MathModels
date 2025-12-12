#[derive(serde::Serialize, Clone)]
pub struct SimplexTable {
    pub(crate) a: Vec<Vec<f64>>,
    pub(crate) b: Vec<f64>,
    pub(crate) c: Vec<f64>,
    pub(crate) basis: Vec<usize>,
}

#[derive(Clone)]
pub struct Simplex {
  pub a: Vec<Vec<f64>>,
  pub b: Vec<f64>,
  pub c: Vec<f64>,
  pub basis: Vec<usize>,
  pub tables: Vec<SimplexTable>,
}
