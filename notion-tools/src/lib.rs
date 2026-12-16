//! # Notion Tools
//!
//! `notion-tools` is a small async client for the Notion API version 2026-03-11.
//! It supports databases and data sources, data-source queries, page creation and updates,
//! trashing and restoring pages, and appending block children.
//!
//! Set `NOTION_API_KEY`, `NOTION_DATABASE_ID`, and `NOTION_DATA_SOURCE_ID` in the process
//! environment. The database and data-source IDs can also be set with [`Notion::database`] and
//! [`Notion::data_source`]. To discover a data-source ID, retrieve its database and inspect
//! [`Database::data_sources`](crate::structs::database::Database::data_sources).
//!
//! ## Implemented endpoints
//!
//! | Endpoint | Method |
//! |---|---|
//! | Retrieve a database | [`Notion::retrieve_a_database`] |
//! | Retrieve a data source | [`Notion::retrieve_a_data_source`] |
//! | Query a data source | [`Notion::query_data_source`] |
//! | Create a page | [`Notion::create_a_page`] |
//! | Retrieve a page | [`Notion::retrieve_a_page`] |
//! | Update a page | [`Notion::update_a_page`] |
//! | Trash a page | [`Notion::trash_a_page`] |
//! | Restore a page | [`Notion::restore_a_page`] |
//! | Append block children | [`Notion::append_block_children`] |
//!
//! ## Examples
//!
//! Query a data source:
//!
//! ```no_run
//! use anyhow::Result;
//! use notion_tools::{Notion, structs::query_filter::*};
//!
//! # #[tokio::main]
//! # async fn main() -> Result<()> {
//! let mut filter = QueryFilter::new();
//! filter.args(FilterItem::status(
//!     "Status".to_string(),
//!     StatusFilterItem::equals("Ready".to_string()),
//! ));
//! let pages = Notion::new().query_data_source(filter).await?;
//! println!("{} pages", pages.results.len());
//! # Ok(())
//! # }
//! ```
//!
//! Create a page under a data source:
//!
//! ```no_run
//! use anyhow::Result;
//! use fxhash::FxHashMap;
//! use notion_tools::{Notion, structs::{common::*, page::*}};
//!
//! # #[tokio::main]
//! # async fn main() -> Result<()> {
//! let notion = Notion::new();
//! let mut properties = FxHashMap::default();
//! properties.insert(
//!     "Name".to_string(),
//!     PageProperty::title(RichText::from_str("New page".to_string())),
//! );
//! let mut page = Page::from_properties(properties);
//! page.parent = Parent::from(ParentType::DataSource, notion.data_source_id.clone());
//! let created = notion.create_a_page(&page).await?;
//! println!("{}", created.id);
//! # Ok(())
//! # }
//! ```
//!
//! Append blocks to a page:
//!
//! ```no_run
//! use anyhow::Result;
//! use notion_tools::{Notion, structs::{block::Block, common::ParentType}};
//!
//! # #[tokio::main]
//! # async fn main() -> Result<()> {
//! let notion = Notion::new();
//! let page_id = "page-id".to_string();
//! let paragraph = Block::paragraph(
//!     ParentType::Page,
//!     page_id.clone(),
//!     vec!["Hello from Rust".to_string()],
//! );
//! notion.append_block_children(page_id, vec![paragraph]).await?;
//! # Ok(())
//! # }
//! ```

pub mod structs;

use crate::structs::block::{Block, BlockBody, BlockResponse};
use crate::structs::database::{DataSource, Database};
use crate::structs::page::{Page, PageResponse};
use crate::structs::query_filter::QueryFilter;
use anyhow::{anyhow, Result};
use reqwest::{Client, Method, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::json;

/// Notion API version sent in every request.
pub const NOTION_VERSION: &str = "2026-03-11";
const DEFAULT_BASE_URL: &str = "https://api.notion.com";

#[derive(Debug, Deserialize)]
struct ApiErrorResponse {
    #[serde(default)]
    message: String,
}

/// Async Notion API client.
#[derive(Debug)]
pub struct Notion {
    /// Notion integration token read from `NOTION_API_KEY` by [`Notion::new`].
    pub api_key: String,
    /// Database ID read from `NOTION_DATABASE_ID` by [`Notion::new`].
    pub database_id: String,
    /// Data-source ID read from `NOTION_DATA_SOURCE_ID` by [`Notion::new`].
    pub data_source_id: String,
    base_url: String,
}

impl Default for Notion {
    fn default() -> Self {
        Self::new()
    }
}

impl Notion {
    /// Creates a client from process environment variables, loading a `.env` file first if present.
    ///
    /// `NOTION_API_KEY` is required. `NOTION_DATABASE_ID` and `NOTION_DATA_SOURCE_ID` default to
    /// empty strings and can be configured later with their setter methods.
    pub fn new() -> Self {
        dotenvy::dotenv().ok();
        Self {
            api_key: std::env::var("NOTION_API_KEY").expect("NOTION_API_KEY must be set"),
            database_id: std::env::var("NOTION_DATABASE_ID").unwrap_or_default(),
            data_source_id: std::env::var("NOTION_DATA_SOURCE_ID").unwrap_or_default(),
            base_url: DEFAULT_BASE_URL.to_string(),
        }
    }

    /// Sets the database ID.
    pub fn database(&mut self, database_id: impl Into<String>) -> &mut Self {
        self.database_id = database_id.into();
        self
    }

    /// Sets the data-source ID.
    pub fn data_source(&mut self, data_source_id: impl Into<String>) -> &mut Self {
        self.data_source_id = data_source_id.into();
        self
    }

    /// Overrides the API origin, primarily for local mock servers.
    pub fn base_url(&mut self, url: impl Into<String>) -> &mut Self {
        self.base_url = url.into().trim_end_matches('/').to_string();
        self
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        Client::new()
            .request(method, self.endpoint(path))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Notion-Version", NOTION_VERSION)
            .header("Content-Type", "application/json")
    }

    async fn send<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
        operation: &str,
    ) -> Result<(T, StatusCode)> {
        let response = request.send().await?;
        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            let message = serde_json::from_str::<ApiErrorResponse>(&body)
                .map(|error| error.message)
                .unwrap_or_else(|_| body.clone());
            return Err(anyhow!("{operation} failed (HTTP {status}): {message}"));
        }
        Ok((serde_json::from_str(&body)?, status))
    }

    /// Retrieves the configured database, including its data-source references.
    pub async fn retrieve_a_database(&self) -> Result<Database> {
        let path = format!("/v1/databases/{}", self.database_id);
        let (mut database, status) = self
            .send::<Database>(self.request(Method::GET, &path), "retrieve database")
            .await?;
        database.status = u32::from(status.as_u16());
        Ok(database)
    }

    /// Retrieves the configured data source and its property schema.
    pub async fn retrieve_a_data_source(&self) -> Result<DataSource> {
        let path = format!("/v1/data_sources/{}", self.data_source_id);
        let (mut data_source, status) = self
            .send::<DataSource>(self.request(Method::GET, &path), "retrieve data source")
            .await?;
        data_source.status = u32::from(status.as_u16());
        Ok(data_source)
    }

    /// Queries the configured data source and follows all pagination cursors.
    pub async fn query_data_source(&self, mut filter: QueryFilter) -> Result<PageResponse> {
        let path = format!("/v1/data_sources/{}/query", self.data_source_id);
        let mut all_results = Vec::new();
        loop {
            let (mut page, status) = self
                .send::<PageResponse>(
                    self.request(Method::POST, &path).body(filter.build()),
                    "query data source",
                )
                .await?;
            page.status = u32::from(status.as_u16());
            all_results.append(&mut page.results);
            if !page.has_more.unwrap_or(false) {
                page.results = all_results;
                page.has_more = Some(false);
                page.next_cursor = None;
                return Ok(page);
            }
            filter.start_cursor = page.next_cursor.clone().ok_or_else(|| {
                anyhow!("query data source returned has_more=true without next_cursor")
            })?;
        }
    }

    /// Retrieves a page by ID.
    pub async fn retrieve_a_page(&self, page_id: String) -> Result<Page> {
        let path = format!("/v1/pages/{page_id}");
        let (mut page, status) = self
            .send::<Page>(self.request(Method::GET, &path), "retrieve page")
            .await?;
        page.status = u32::from(status.as_u16());
        Ok(page)
    }

    /// Creates a page using only its writable parent and properties fields.
    pub async fn create_a_page(&self, page: &Page) -> Result<Page> {
        let body = json!({"parent": &page.parent, "properties": &page.properties});
        let (mut page, status) = self
            .send::<Page>(
                self.request(Method::POST, "/v1/pages")
                    .body(serde_json::to_string(&body)?),
                "create page",
            )
            .await?;
        page.status = u32::from(status.as_u16());
        Ok(page)
    }

    /// Updates only the writable page properties.
    pub async fn update_a_page(&self, page_id: String, page: &Page) -> Result<Page> {
        let path = format!("/v1/pages/{page_id}");
        let body = json!({"properties": &page.properties});
        let (mut page, status) = self
            .send::<Page>(
                self.request(Method::PATCH, &path)
                    .body(serde_json::to_string(&body)?),
                "update page",
            )
            .await?;
        page.status = u32::from(status.as_u16());
        Ok(page)
    }

    /// Moves a page to trash.
    pub async fn trash_a_page(&self, page_id: String) -> Result<Page> {
        self.set_page_trash_state(page_id, true, "trash page").await
    }

    /// Restores a page from trash.
    pub async fn restore_a_page(&self, page_id: String) -> Result<Page> {
        self.set_page_trash_state(page_id, false, "restore page")
            .await
    }

    async fn set_page_trash_state(
        &self,
        page_id: String,
        in_trash: bool,
        operation: &str,
    ) -> Result<Page> {
        let path = format!("/v1/pages/{page_id}");
        let (mut page, status) = self
            .send::<Page>(
                self.request(Method::PATCH, &path)
                    .body(serde_json::to_string(&json!({"in_trash": in_trash}))?),
                operation,
            )
            .await?;
        page.status = u32::from(status.as_u16());
        Ok(page)
    }

    /// Appends block children in chunks of at most 100 blocks.
    pub async fn append_block_children(
        &self,
        parent_id: String,
        blocks: Vec<Block>,
    ) -> Result<BlockResponse> {
        let path = format!("/v1/blocks/{parent_id}/children");
        let mut results = Vec::new();
        for chunk in blocks.chunks(100) {
            let body = BlockBody {
                children: chunk.to_vec(),
            };
            let (mut response, _) = self
                .send::<BlockResponse>(
                    self.request(Method::PATCH, &path)
                        .body(serde_json::to_string(&body)?),
                    "append block children",
                )
                .await?;
            results.append(&mut response.results);
        }
        Ok(BlockResponse {
            object: "list".to_string(),
            results,
            status: 200,
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod tests;
