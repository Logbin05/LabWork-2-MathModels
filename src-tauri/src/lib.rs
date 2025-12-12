use crate::simplexs::structuries::Simplex;
use crate::simplexs::structuries::SimplexTable;

mod simplexs;

#[derive(serde::Serialize)]
struct SolveResult {
    tables: Vec<SimplexTable>,
    x: Vec<f64>,
    z: f64,
}

#[tauri::command]
fn solve_simplex() -> SolveResult {
    let a = vec![
        vec![-2.0, 1.0, 1.0, 0.0, 0.0],
        vec![1.0, 2.0, 0.0, 1.0, 0.0],
        vec![1.0, 1.0, 0.0, 0.0, 1.0],
    ];

    let b = vec![2.0, 8.0, 5.0];
    let c = vec![-1.0, 1.0, 0.0, 0.0, 0.0];

    let mut simplex = Simplex::new(a, b, c);
    let (x, z) = simplex.solve();

    SolveResult {
        tables: simplex.tables,
        x,
        z,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![solve_simplex])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
