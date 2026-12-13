//! Every school in the repository's data directory must load.

use std::path::Path;

use timing_data::{Dataset, LoadError, json};

#[test]
fn all_schools_in_repository_are_valid() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
    let dataset = match Dataset::load(&dir) {
        Ok(dataset) => dataset,
        Err(LoadError::Invalid(diagnostics)) => {
            let rendered: Vec<String> = diagnostics.iter().map(ToString::to_string).collect();
            panic!("invalid school data:\n{}", rendered.join("\n"));
        }
        Err(error) => panic!("{error}"),
    };

    assert!(dataset.schools.len() > 1);
    let mvhs = dataset.get("mvhs").expect("mvhs is listed");
    assert!(json::school_json(&mvhs.data).starts_with(r#"{"periods":["Period 1","#));
}

#[test]
fn example_template_is_valid() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/example");
    let read = |name: &str| timing_data::Source::from_file(&dir.join(name)).unwrap();
    if let Err(diagnostic) = timing_data::parse_school(&read("school.txt"), &read("schedule.txt")) {
        panic!("{diagnostic}");
    }
}
