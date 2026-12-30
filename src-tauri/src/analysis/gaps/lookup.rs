//! How a gap is looked up in recent literature: by its terms, or, for a cell of the
//! evidence map, by every term of its two categories.

use super::model::{Gap, Kind};
use crate::analysis::evidence_map::search::CellSearch;
use crate::db::facets;
use crate::error::AppResult;
use crate::db::papers::NewPaper;
use crate::search::SearchQuery;
use crate::{openalex, verify};
use rusqlite::Connection;

pub enum Lookup {
    Terms(Vec<String>),
    Cell(Box<CellSearch>),
}

impl Lookup {
    pub fn of(conn: &Connection, gap: &Gap) -> AppResult<Self> {
        if gap.kind == Kind::Evidence {
            if let Some(c) = facets::cells(conn)?.into_iter().find(|c| c.key == gap.key) {
                return Ok(Self::Cell(Box::new(CellSearch::new(conn, c.a, c.b, &c.topic)?)));
            }
        }
        Ok(Self::Terms(gap.terms.clone()))
    }

    pub fn query(&self) -> String {
        match self {
            Self::Terms(t) => verify::query_text(t),
            Self::Cell(c) => c.query(),
        }
    }

    /// Recent OpenAlex records; `search.text` is this lookup's `query`.
    pub async fn find(&self, client: &reqwest::Client, search: &SearchQuery, api_key: Option<&str>) -> AppResult<Vec<NewPaper>> {
        match self {
            Self::Terms(_) => openalex::search(client, search, api_key).await,
            Self::Cell(_) => openalex::search_abstracts(client, search, api_key).await,
        }
    }

    /// For searches that take no operators.
    pub fn plain(&self) -> String {
        match self {
            Self::Terms(t) => verify::query_text(t),
            Self::Cell(c) => c.plain(),
        }
    }

    pub fn matches(&self, title: &str, abstract_text: Option<&str>, countries: &[String]) -> bool {
        match self {
            Self::Terms(t) => verify::matches_all(title, abstract_text, t),
            Self::Cell(c) => c.matches(title, abstract_text, countries),
        }
    }
}
