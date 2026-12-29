use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Drug {
    pub id: String,
    pub name: String,
    pub generic: String,
    pub brands: Vec<String>,
    pub class: String,
    pub routes: Vec<String>,
    pub indications: Vec<String>,
    pub dosage: String,
    pub side_effects: Vec<String>,
    pub contraindications: Vec<String>,
    pub interactions: Vec<String>,
    pub pregnancy: String,
}

#[derive(Deserialize)]
struct RawDb {
    drugs: Vec<Drug>,
}

pub fn load() -> Vec<Drug> {
    let raw = include_str!("../data/drugs.json");
    let db: RawDb = serde_json::from_str(raw).expect("embedded data/drugs.json is invalid");
    db.drugs
}

pub fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

pub fn alias_map(drugs: &[Drug]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for (i, d) in drugs.iter().enumerate() {
        let mut names = vec![d.id.clone(), d.name.clone(), d.generic.clone()];
        names.extend(d.brands.iter().cloned());
        for part in d.generic.split(['/', '+']).chain(d.id.split(['/', '-'])) {
            names.push(part.to_string());
        }
        for n in names {
            let key = normalize(&n);
            if key.len() >= 3 {
                map.entry(key).or_insert(i);
            }
        }
    }
    map
}

pub fn interaction_target(entry: &str, aliases: &HashMap<String, usize>) -> Option<usize> {
    let head = entry.split('(').next().unwrap_or(entry);
    let head = head.split(" or ").next().unwrap_or(head);
    let key = normalize(head);
    if let Some(&i) = aliases.get(&key) {
        return Some(i);
    }
    let stripped = key
        .strip_prefix("full")
        .or_else(|| key.strip_prefix("other"))
        .or_else(|| key.strip_prefix("concurrent"))
        .unwrap_or(&key);
    aliases.get(stripped).copied()
}

impl Drug {
    pub fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let q = query.to_lowercase();
        self.name.to_lowercase().contains(&q)
            || self.generic.to_lowercase().contains(&q)
            || self.id.contains(&q)
            || self.class.to_lowercase().contains(&q)
            || self.brands.iter().any(|b| b.to_lowercase().contains(&q))
            || self
                .indications
                .iter()
                .any(|i| i.to_lowercase().contains(&q))
    }

    pub fn class_family(&self) -> &str {
        self.class
            .split(['(', '/'])
            .next()
            .unwrap_or(&self.class)
            .trim()
    }
}
