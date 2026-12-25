//! V38: which AI model wrote each stored result. NULL means it was made before Celah kept
//! this, or not by AI; the audit then says "not recorded" instead of guessing.

pub const V38: &str = r#"
ALTER TABLE paper_matrix ADD COLUMN model TEXT;
ALTER TABLE review_drafts ADD COLUMN model TEXT;
ALTER TABLE gap_deep_checks ADD COLUMN model TEXT;
ALTER TABLE topic_conflicts ADD COLUMN model TEXT;
ALTER TABLE agent_steps ADD COLUMN model TEXT;
"#;
