use pharmatix::app::App;
use pharmatix::data;
use pharmatix::scene3d;

fn idx_of(app: &App, id: &str) -> usize {
    app.drugs
        .iter()
        .position(|d| d.id == id)
        .expect("drug present")
}

#[test]
fn dataset_sanity() {
    let drugs = data::load();
    assert!(drugs.len() >= 100, "expected a broad starter set");
    let mut ids: Vec<&str> = drugs.iter().map(|d| d.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), drugs.len(), "drug ids must be unique");
    for d in &drugs {
        assert!(!d.name.is_empty() && !d.class.is_empty() && !d.dosage.is_empty());
        assert!(!d.indications.is_empty());
    }
}

#[test]
fn search_filters() {
    let mut app = App::new();
    app.query = "statin".into();
    app.refilter();
    let hits: Vec<&str> = app
        .filtered
        .iter()
        .map(|&i| app.drugs[i].id.as_str())
        .collect();
    assert!(hits.contains(&"atorvastatin"));
    assert!(hits.contains(&"simvastatin"));
    assert!(hits.contains(&"rosuvastatin"));
    assert!(hits.iter().all(|id| id.contains("statin")));

    app.query = "zzzzzz".into();
    app.refilter();
    assert!(app.filtered.is_empty());
    assert!(app.current().is_none());
}

#[test]
fn detects_known_interaction() {
    let mut app = App::new();
    let warfarin = idx_of(&app, "warfarin");
    let aspirin = idx_of(&app, "aspirin");
    app.stack.push(warfarin);
    app.stack.push(aspirin);
    app.recompute_pairs();
    assert_eq!(app.pairs.len(), 1);
    let p = &app.pairs[0];
    assert!(p.a.min(p.b) == warfarin.min(aspirin));
}

#[test]
fn reports_no_interaction_for_unrelated_pair() {
    let mut app = App::new();
    let paracetamol = idx_of(&app, "acetaminophen");
    let salbutamol = idx_of(&app, "salbutamol");
    app.stack.push(paracetamol);
    app.stack.push(salbutamol);
    app.recompute_pairs();
    assert!(app.pairs.is_empty());
}

#[test]
fn scene_builds_all_models() {
    for model in 0..scene3d::MODEL_NAMES.len() {
        let s = scene3d::build(model);
        assert!(s.len() > 500, "model {model} produced too few samples");
    }
}
