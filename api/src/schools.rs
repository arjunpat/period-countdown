//! School data, rendered once at startup into the JSON bodies the API serves.

use std::collections::HashMap;

use timing_data::{Dataset, json};

/// The JSON bodies for one school.
#[derive(Debug)]
pub struct SchoolDocuments {
    pub school: String,
    pub schedule: String,
    pub periods: String,
}

#[derive(Debug)]
pub struct SchoolCatalog {
    /// `GET /schools`.
    pub list: String,
    by_id: HashMap<String, SchoolDocuments>,
}

impl SchoolCatalog {
    pub fn new(dataset: &Dataset) -> Self {
        Self {
            list: json::schools_json(&dataset.schools),
            by_id: dataset
                .schools
                .iter()
                .map(|school| {
                    let documents = SchoolDocuments {
                        school: json::school_json(&school.data),
                        schedule: json::schedule_json(&school.data),
                        periods: json::periods_json(&school.data),
                    };
                    (school.id.clone(), documents)
                })
                .collect(),
        }
    }

    pub fn get(&self, id: &str) -> Option<&SchoolDocuments> {
        self.by_id.get(id)
    }

    /// Whether `id` is a school users can choose.
    pub fn contains(&self, id: &str) -> bool {
        self.by_id.contains_key(id)
    }
}
