//! The tools the research agent may call: each maps to an existing Celah function.
//! Tools that change the collection or replace earlier results wait for approval.

use serde_json::{json, Value};

/// (name, description, parameters, needs approval). Descriptions are for the model.
const TOOLS: [(&str, &str, &str, bool); 11] = [
    ("collection_overview", "Size of the collection, documents used by the analyses (filter), sources and how complete the metadata is.", "{}", false),
    ("list_gaps", "Research gap candidates from all detectors, best first: key, title, kind, score, review status and terms.", r#"{"limit":{"type":"integer","description":"1 to 20"}}"#, false),
    ("deep_check_gap", "Deep check of one gap (by key): verdict open/partly/answered, verified quotes from abstracts and recent papers, feasibility, methods and datasets. Takes 20-40 seconds and uses the AI provider.", r#"{"gap_key":{"type":"string"}}"#, false),
    ("trend_forecast", "Keywords whose share of papers is forecast to rise or fall in the next two years, with ranges and an early citation signal.", "{}", false),
    ("semantic_topics", "Topics grouped by abstract meaning: id, size, distinctive terms, typical titles, recent share. Needs meaning vectors.", "{}", false),
    ("build_vectors", "Creates meaning vectors for documents that lack them (sends titles and abstracts to the AI provider). Needed before semantic_topics.", "{}", false),
    ("find_conflicts", "Pairs of papers in one semantic topic whose findings conflict. Uses the AI provider.", r#"{"topic_id":{"type":"integer"},"title":{"type":"string","description":"short topic name"}}"#, false),
    ("write_review_draft", "Writes and saves a literature review draft for one semantic topic, with citations to collection documents only. Uses the AI provider.", r#"{"topic_id":{"type":"integer"},"title":{"type":"string","description":"short topic name"}}"#, false),
    ("search_collection", "Documents in the collection whose title, abstract or keywords contain the text, most cited first.", r#"{"query":{"type":"string"},"limit":{"type":"integer","description":"1 to 30"}}"#, false),
    ("search_literature", "Searches OpenAlex, PubMed or Crossref and ADDS new documents to the collection. Requires the user's approval.", r#"{"query":{"type":"string"},"year_from":{"type":"integer"},"year_to":{"type":"integer"},"sources":{"type":"array","items":{"type":"string","enum":["openalex","pubmed","crossref"]}}}"#, true),
    ("screening_suggestions", "Saves inclusion criteria and asks the AI provider for include/exclude suggestions on 50 unscreened documents; changing criteria removes earlier suggestions. Requires the user's approval.", r#"{"criteria":{"type":"string"}}"#, true),
];

/// The tool list in the Responses API format, with strict schemas.
pub fn schemas() -> Value {
    Value::Array(TOOLS.iter().map(|(name, description, props, _)| {
        let props: Value = serde_json::from_str(props).unwrap_or_else(|_| json!({}));
        let required: Vec<String> = props.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
        json!({ "type": "function", "name": name, "description": description, "strict": true,
            "parameters": { "type": "object", "properties": props, "required": required, "additionalProperties": false } })
    }).collect())
}

pub fn needs_approval(name: &str) -> bool {
    TOOLS.iter().any(|t| t.0 == name && t.3)
}

/// What the step does, shown to the user.
pub fn label(name: &str) -> &'static str {
    match name {
        "collection_overview" => crate::tr!("Membaca ringkasan koleksi", "Reading the collection overview"),
        "list_gaps" => crate::tr!("Mengambil kandidat celah", "Listing gap candidates"),
        "deep_check_gap" => crate::tr!("Menjalankan uji mendalam celah", "Running a deep gap check"),
        "trend_forecast" => crate::tr!("Menghitung prediksi tren", "Computing the trend forecast"),
        "semantic_topics" => crate::tr!("Mengelompokkan topik semantik", "Grouping semantic topics"),
        "build_vectors" => crate::tr!("Membuat vektor makna", "Building meaning vectors"),
        "find_conflicts" => crate::tr!("Mencari kontradiksi antar-paper", "Finding conflicts between papers"),
        "write_review_draft" => crate::tr!("Menyusun draf tinjauan pustaka", "Writing a literature review draft"),
        "search_collection" => crate::tr!("Mencari di koleksi", "Searching the collection"),
        "search_literature" => crate::tr!("Mencari dan menambahkan literatur baru", "Searching and adding new literature"),
        "screening_suggestions" => crate::tr!("Meminta saran skrining AI", "Requesting AI screening suggestions"),
        _ => crate::tr!("Langkah tidak dikenal", "Unknown step"),
    }
}
