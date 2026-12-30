pub mod add_works;
pub mod agent;
pub mod audit;
pub mod ai_screen;
pub mod analysis;
pub mod authors;
pub mod chapter;
pub mod deep_check;
pub mod collection;
pub mod conflicts;
pub mod duplicates;
pub mod enrich;
pub mod evidence_ai;
pub mod evidence_cells;
pub mod evidence_map;
pub mod export;
pub mod export_by;
pub mod filter;
pub mod forecast;
pub mod full_names;
pub mod idea;
pub mod matrix;
pub mod matrix_ai;
pub mod meta;
pub mod notes;
pub mod oa;
pub mod own_theme;
pub mod pdf;
pub mod pdf_ai;
pub mod import;
pub mod project_files;
pub mod projects;
pub mod report;
pub mod retractions;
pub mod replication;
pub mod restore;
pub mod review_draft;
pub mod dual;
pub mod screening;
pub mod scopus_refs;
pub mod scopus_serials;
pub mod search;
pub mod semantic;
pub mod settings;
pub mod sjr;
pub mod synonyms;
pub mod text_refs;
pub mod update;
pub mod verify;
pub mod watch;
pub mod workflow;

use crate::error::{AppError, AppResult};
use crate::AppState;
use rusqlite::Connection;

/// Runs an analysis on the filtered collection.
pub fn with_analysis<T>(state: &AppState, f: impl FnOnce(&Connection) -> AppResult<T>) -> AppResult<T> {
    let mut db = state.analysis.lock().map_err(|_| AppError::Internal)?;
    f(db.prepare()?)
}

/// Every command the frontend may invoke. Anything not listed here is unreachable.
pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        search::search_sources,
        audit::ai_audit, audit::agreement_state, audit::agreement_start, audit::agreement_decide, replication::export_replication,
        agent::agent_start, agent::agent_decide, agent::agent_current, agent::agent_reset,
        ai_screen::screening_criteria, ai_screen::save_screening_criteria, ai_screen::ai_screen_suggest, matrix_ai::matrix_ai_pending, matrix_ai::ai_fill_matrix,
        semantic::embeddings_pending, semantic::embed_documents, semantic::semantic_topics, semantic::name_semantic_topics,
        review_draft::topic_review_draft, review_draft::list_review_drafts, review_draft::delete_review_draft, chapter::export_chapter,
        deep_check::deep_check_gap, deep_check::get_deep_check, conflicts::topic_conflicts, conflicts::find_conflicts,
        forecast::topic_forecast,
        workflow::workflow_status, workflow::set_workflow_mark,
        projects::list_projects, projects::create_project, projects::rename_project, projects::delete_project,
        projects::switch_project, project_files::export_project, project_files::import_project,
        collection::list_papers, collection::collection_stats, collection::metadata_quality, collection::quick_search,
        collection::delete_papers, collection::delete_origin,
        duplicates::duplicates, duplicates::merge_duplicate, duplicates::dismiss_duplicate,
        filter::filter_options, filter::preview_filter, filter::set_collection_filter,
        analysis::overview, analysis::sources_authors, analysis::conceptual, analysis::evolution, analysis::factorial,
        analysis::words, analysis::rpys, analysis::top_refs, analysis::cited_entities, analysis::coupling_map,
        add_works::add_works_by_doi,
        analysis::historiograph, analysis::cited, analysis::three_field, analysis::sources_detail,
        analysis::author_table,
        authors::author_names, authors::merge_authors, authors::split_author,
        synonyms::keyword_synonyms, synonyms::merge_keywords, synonyms::remove_synonym,
        analysis::affiliations, analysis::country_table, analysis::structure, analysis::countries, analysis::gaps,
        evidence_map::evidence_setup, evidence_map::apply_evidence_template, evidence_map::save_evidence_axis, evidence_map::delete_evidence_axis,
        evidence_map::evidence_map, evidence_map::evidence_documents, evidence_map::set_evidence_entry,
        evidence_ai::evidence_ai_preview, evidence_ai::evidence_ai_fill, evidence_ai::clear_evidence_ai,
        evidence_cells::check_evidence_cell, evidence_cells::save_evidence_gap, evidence_cells::mark_evidence_cell, evidence_cells::export_evidence_map,
        analysis::set_gap_review, analysis::gap_history,
        verify::verify_gaps,
        idea::test_idea, idea::check_idea, idea::save_idea, idea::saved_ideas, idea::remove_idea,
        enrich::references_pending, enrich::complete_references,
        meta::metadata_pending, meta::complete_metadata,
        matrix::literature_matrix, matrix::save_matrix_cell, matrix::export_matrix,
        text_refs::text_references_pending, text_refs::complete_text_references,
        scopus_refs::scopus_references_pending, scopus_refs::complete_scopus_references,
        scopus_serials::complete_scopus_journals,
        sjr::import_sjr, sjr::clear_sjr, sjr::quartiles, sjr::journal_targets,
        report::report, report::export_report, report::report_summary, report::export_summary,
        export::export_collection,
        export_by::export_documents_of, export_by::export_network,
        notes::document_detail, notes::save_document_note, notes::document_tags,
        sjr::gap_collaborators,
        full_names::author_names_pending, full_names::complete_author_names,
        own_theme::import_own_theme, own_theme::own_themes, own_theme::delete_own_theme,
        export::backup_database, export::save_image,
        restore::choose_backup, restore::cancel_restore, restore::restore_backup,
        import::import_file,
        dual::dual_state, dual::dual_send, dual::dual_return, dual::dual_open, dual::dual_resolve,
        screening::screening_page, screening::set_screening, screening::prisma_flow,
        oa::open_access_status, oa::find_open_access, oa::document_links, oa::open_document,
        watch::save_watch, watch::list_watches, watch::delete_watch, watch::watch_hits, watch::run_watch, watch::set_watch_auto,
        settings::api_key_status, settings::set_api_key, settings::clear_api_key, settings::app_info, settings::ai_provider, settings::set_ai_provider,
        pdf::document_pdf, pdf::attach_pdf_text, pdf::match_pdf_text, pdf::remove_pdf, pdf_ai::pdf_ai_preview, pdf_ai::read_pdf_ai,
        retractions::retraction_status, retractions::check_retractions, retractions::open_retraction_notice,
        update::check_update, update::install_update,
        crate::lang::set_language
    ]
}
