use datastat_core::{Column, Dataset, Error, Options};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

pub fn load(content: impl AsRef<[u8]>, opts: Options) -> Result<Dataset, Error> {
    let path = std::env::temp_dir().join(format!(
        "datastat-{}-{}.csv",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, content.as_ref()).unwrap();
    let result = Dataset::from_path(&path, &opts);
    std::fs::remove_file(&path).unwrap();
    result
}

#[allow(dead_code)]
pub fn numbers(ds: &Dataset, name: &str) -> Vec<f64> {
    match ds.column(name).unwrap() {
        Column::Numeric(v) => v.clone(),
        other => panic!("{name} não é numérica: {other:?}"),
    }
}

#[allow(dead_code)]
pub fn dict(ds: &Dataset, name: &str) -> Vec<String> {
    match ds.column(name).unwrap() {
        Column::Text { dict, .. } => dict.clone(),
        other => panic!("{name} não é texto: {other:?}"),
    }
}
