//! Replication package: one .zip with everything a reviewer needs to see how the results
//! were reached and to repeat them: searches, imports, the collection, screening with AI
//! suggestions, the blind agreement check, the analysed set, gaps and reviews, deep checks,
//! the literature matrix, AI usage with a methods paragraph, and the PRISMA counts.

use super::replication_tables::{analysed_ids, csv, TABLES};
use crate::analysis::gaps;
use crate::db::{ai_usage, deep_checks, filter, matrix, prisma};
use crate::error::{AppError, AppResult};
use crate::report::ai_methods;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

const README: &str = "Celah replication package\n\n\
manifest.json         app and database version, export date, analysis filter, AI models, agreement result\n\
searches.csv          every search query with parameters and per-source results\n\
imports.csv           every file import and search import with records read, new and duplicates\n\
collection.csv / .ris the whole collection with every stored field\n\
analysed_ids.csv      documents used by the analyses (after filter and screening)\n\
screening.csv         researcher decisions with reasons, next to the AI suggestion when there was one\n\
agreement_check.csv   blind re-screening sample used for Cohen's kappa\n\
dual_screening.csv    independent decisions of two researchers and the final decision\n\
prisma.json           PRISMA 2020 flow counts\n\
gaps.json             gap candidates with scores, evidence, reviews and verification\n\
deep_checks.json      text evidence and feasibility checks of gaps\n\
literature_matrix.csv aim, method, data, result, limitation per document, with who wrote each cell and the AI model\n\
evidence_map_*.csv    axes, hand-made entries (empty = not stated), AI readings with their quotes, and marked cells of the evidence map\n\
pdf_ai_readings.csv   what AI read in attached PDFs, with the quote and page it rests on\n\
ai_usage.json / methods_ai.txt  how AI was used and a methods paragraph about it\n\
agent_steps.csv       every step of the research assistant and whether it was approved\n\
keyword_synonyms.csv  keyword merges applied before analysis\n\
monitors.csv          saved topic monitors\n\n\
Times are UTC. Document ids are the same in every file.\n";

fn matrix_csv(conn: &Connection) -> AppResult<Vec<u8>> {
    let mut out = Vec::from(&b"\xEF\xBB\xBF"[..]);
    {
        let mut w = csv::Writer::from_writer(&mut out);
        let cols = ["aim", "method", "data", "result", "limitation"];
        let mut head = vec!["document_id".to_string(), "title".into()];
        for c in cols { head.push(c.into()); head.push(format!("{c}_written_by")); head.push(format!("{c}_ai_model")); }
        w.write_record(&head).map_err(|_| AppError::Internal)?;
        for r in matrix::page(conn, "", 0, 0)?.rows {
            let mut rec = vec![r.paper_id.to_string(), super::csv_out::safe_cell(&r.title)];
            for ((cell, origin), model) in r.cells.iter().zip(r.origin).zip(r.models) {
                rec.push(super::csv_out::safe_cell(cell));
                rec.push(origin.into());
                rec.push(if matches!(origin, "ai" | "pdf") { model.unwrap_or_else(|| "not recorded".into()) } else { String::new() });
            }
            w.write_record(&rec).map_err(|_| AppError::Internal)?;
        }
        w.flush().map_err(|_| AppError::Internal)?;
    }
    Ok(out)
}

/// Builds the package from the main connection (`conn`) and the analysis connection.
pub fn build(conn: &Connection, analysis: &Connection, project: &str) -> AppResult<Vec<u8>> {
    let usage = ai_usage::usage(conn)?;
    let version = env!("CARGO_PKG_VERSION");
    let list = gaps::compute(analysis)?;
    let checks: Vec<Value> = list.gaps.iter().filter_map(|g| deep_checks::get(conn, &g.key).ok().flatten().map(|d| json!({ "gap_key": g.key, "title": g.title, "ai_model": deep_checks::model(conn, &g.key).ok().flatten(), "check": d }))).collect();
    let exported: String = conn.query_row("SELECT datetime('now')", [], |r| r.get(0))?;
    let manifest = json!({
        "app": "Celah", "version": version, "schema_version": crate::db::SCHEMA_VERSION, "exported_at_utc": exported,
        "project": project, "analysis_filter": filter::load(conn)?, "keyword_field": list.field,
        "ai_models": usage.used_models, "ai_models_incomplete": usage.models_unrecorded, "agreement": usage.agreement, "dual_agreement": crate::dual::state::agreement(conn)?, "documents_analysed": list.documents,
    });
    let (ris, _, _) = super::build(conn, "ris")?;
    let (collection, _) = super::csv_out::write(conn)?;
    let pretty = |v: &Value| serde_json::to_vec_pretty(v).unwrap_or_default();
    let mut files: Vec<(String, Vec<u8>)> = vec![
        ("README.txt".into(), README.as_bytes().to_vec()),
        ("manifest.json".into(), pretty(&manifest)),
        ("collection.csv".into(), collection),
        ("collection.ris".into(), ris),
        ("analysed_ids.csv".into(), analysed_ids(analysis)?),
        ("prisma.json".into(), pretty(&serde_json::to_value(prisma::compute(conn)?).unwrap_or_default())),
        ("gaps.json".into(), pretty(&serde_json::to_value(&list.gaps).unwrap_or_default())),
        ("deep_checks.json".into(), pretty(&Value::Array(checks))),
        ("literature_matrix.csv".into(), matrix_csv(conn)?),
        ("ai_usage.json".into(), pretty(&serde_json::to_value(&usage).unwrap_or_default())),
        ("methods_ai.txt".into(), ai_methods::paragraph(&usage, version).into_bytes()),
    ];
    for (name, header, sql) in TABLES {
        files.push((name.into(), csv(conn, header, sql)?));
    }
    let failed = |_| AppError::Invalid(crate::tr!("paket replikasi tidak bisa dibuat", "the replication package could not be created").into());
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in files {
        zip.start_file(format!("celah-replikasi/{name}"), options).map_err(failed)?;
        zip.write_all(&bytes).map_err(|_| failed(zip::result::ZipError::FileNotFound))?;
    }
    Ok(zip.finish().map_err(failed)?.into_inner())
}
