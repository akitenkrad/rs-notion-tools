use super::*;
use crate::structs::common::{Parent, ParentType, RichText};
use crate::structs::page::PageProperty;
use crate::structs::query_filter::{FilterItem, StatusFilterItem};
use fxhash::FxHashMap;
use serde_json::{json, Value};
use std::sync::LazyLock;
use tokio::sync::{Mutex, MutexGuard};
use wiremock::matchers::{body_json, body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

static MOCK_SERVER_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

async fn lock_mock_server() -> MutexGuard<'static, ()> {
    MOCK_SERVER_LOCK.lock().await
}

macro_rules! api_mock {
    ($method:literal, $path:expr) => {
        Mock::given(method($method))
            .and(path($path))
            .and(header("authorization", "Bearer test-key"))
            .and(header("notion-version", NOTION_VERSION))
            .and(header("content-type", "application/json"))
    };
}

fn test_client(server: &MockServer) -> Notion {
    let mut notion = Notion {
        api_key: "test-key".to_string(),
        database_id: "database-id".to_string(),
        data_source_id: "data-source-id".to_string(),
        base_url: String::new(),
    };
    notion.base_url(server.uri());
    notion
}

fn page_json(id: &str, in_trash: bool) -> Value {
    json!({
        "object": "page", "id": id,
        "parent": {"type": "data_source_id", "data_source_id": "data-source-id", "database_id": "database-id"},
        "properties": {}, "in_trash": in_trash
    })
}

fn page_with_title() -> Page {
    let mut properties = FxHashMap::default();
    properties.insert(
        "Name".to_string(),
        PageProperty::title(RichText::from_str("Test page".to_string())),
    );
    let mut page = Page::from_properties(properties);
    page.parent = Parent::from(ParentType::DataSource, "data-source-id".to_string());
    page
}

fn error_response(message: &str) -> ResponseTemplate {
    ResponseTemplate::new(400).set_body_json(json!({
        "object": "error", "status": 400, "code": "validation_error", "message": message
    }))
}

#[tokio::test]
async fn retrieve_database_uses_database_endpoint_and_reads_data_sources() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("GET", "/v1/databases/database-id")
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "database", "id": "database-id",
            "data_sources": [{"id": "data-source-id", "name": "Primary"}],
            "in_trash": false, "status": 400
        })))
        .expect(1)
        .mount(&server)
        .await;
    let database = test_client(&server).retrieve_a_database().await.unwrap();
    assert_eq!(database.id, "database-id");
    assert_eq!(database.data_sources[0].id, "data-source-id");
    assert_eq!(database.data_sources[0].name, "Primary");
    assert_eq!(database.status, 200);
}

#[tokio::test]
async fn retrieve_data_source_uses_data_source_endpoint_and_reads_schema() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("GET", "/v1/data_sources/data-source-id")
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "data_source", "id": "data-source-id",
            "parent": {"type": "database_id", "database_id": "database-id"},
            "title": [{"type": "text", "plain_text": "Tasks"}],
            "properties": {"Name": {"id": "title", "name": "Name", "type": "title", "title": {}}},
            "in_trash": false
        })))
        .expect(1)
        .mount(&server)
        .await;
    let data_source = test_client(&server).retrieve_a_data_source().await.unwrap();
    assert_eq!(data_source.object, "data_source");
    assert_eq!(
        data_source.parent.database_id.as_deref(),
        Some("database-id")
    );
    assert_eq!(data_source.properties["Name"].type_name, "title");
}

#[tokio::test]
async fn query_data_source_sends_filter_paginates_and_concatenates_results() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("POST", "/v1/data_sources/data-source-id/query")
        .and(body_json(json!({
            "filter": {"property": "Status", "status": {"equals": "Ready"}}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list", "results": [page_json("page-1", false)],
            "has_more": true, "next_cursor": "cursor-2"
        })))
        .expect(1)
        .mount(&server)
        .await;
    api_mock!("POST", "/v1/data_sources/data-source-id/query")
        .and(body_partial_json(json!({"start_cursor": "cursor-2"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list", "results": [page_json("page-2", false)],
            "has_more": false, "next_cursor": null
        })))
        .expect(1)
        .mount(&server)
        .await;
    let mut filter = QueryFilter::new();
    filter.args(FilterItem::status(
        "Status".to_string(),
        StatusFilterItem::equals("Ready".to_string()),
    ));
    let response = test_client(&server)
        .query_data_source(filter)
        .await
        .unwrap();
    assert_eq!(response.results.len(), 2);
    assert_eq!(response.results[0].id, "page-1");
    assert_eq!(response.results[1].id, "page-2");
    assert_eq!(response.has_more, Some(false));
    assert_eq!(response.next_cursor, None);
}

#[tokio::test]
async fn query_data_source_rejects_missing_next_cursor() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("POST", "/v1/data_sources/data-source-id/query")
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list", "results": [], "has_more": true, "next_cursor": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    let error = test_client(&server)
        .query_data_source(QueryFilter::new())
        .await
        .unwrap_err();

    assert!(error.to_string().contains("next_cursor"));
}

#[tokio::test]
async fn retrieve_page_uses_page_endpoint_and_reads_both_parent_ids() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("GET", "/v1/pages/page-id")
        .respond_with(ResponseTemplate::new(200).set_body_json(page_json("page-id", false)))
        .expect(1)
        .mount(&server)
        .await;
    let page = test_client(&server)
        .retrieve_a_page("page-id".to_string())
        .await
        .unwrap();
    assert_eq!(page.id, "page-id");
    assert_eq!(
        page.parent.data_source_id.as_deref(),
        Some("data-source-id")
    );
    assert_eq!(page.parent.database_id.as_deref(), Some("database-id"));
}

#[tokio::test]
async fn create_page_sends_only_writable_page_fields() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("POST", "/v1/pages")
        .and(body_partial_json(json!({
            "parent": {"type": "data_source_id", "data_source_id": "data-source-id"},
            "properties": {"Name": {"title": [{"text": {"content": "Test page"}}]}}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(page_json("created-page", false)))
        .expect(1)
        .mount(&server)
        .await;
    let mut page = page_with_title();
    page.id = "read-only-id".to_string();
    page.created_time = "read-only-created-time".to_string();
    let response = test_client(&server).create_a_page(&page).await.unwrap();
    assert_eq!(response.id, "created-page");
    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(body.as_object().unwrap().len(), 2);
    assert!(body.get("parent").is_some());
    assert!(body.get("properties").is_some());
    for field in [
        "id",
        "object",
        "created_time",
        "url",
        "archived",
        "in_trash",
    ] {
        assert!(body.get(field).is_none(), "unexpected field: {field}");
    }
}

#[tokio::test]
async fn update_page_sends_only_properties() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    let page = page_with_title();
    api_mock!("PATCH", "/v1/pages/page-id")
        .and(body_partial_json(json!({
            "properties": {"Name": {"title": [{"text": {"content": "Test page"}}]}}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(page_json("page-id", false)))
        .expect(1)
        .mount(&server)
        .await;
    let response = test_client(&server)
        .update_a_page("page-id".to_string(), &page)
        .await
        .unwrap();
    assert_eq!(response.id, "page-id");
    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();
    assert_eq!(body.as_object().unwrap().len(), 1);
    assert!(body.get("properties").is_some());
}

#[tokio::test]
async fn trash_and_restore_page_send_only_in_trash() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("PATCH", "/v1/pages/page-id")
        .and(body_json(json!({"in_trash": true})))
        .respond_with(ResponseTemplate::new(200).set_body_json(page_json("page-id", true)))
        .expect(1)
        .mount(&server)
        .await;
    api_mock!("PATCH", "/v1/pages/page-id")
        .and(body_json(json!({"in_trash": false})))
        .respond_with(ResponseTemplate::new(200).set_body_json(page_json("page-id", false)))
        .expect(1)
        .mount(&server)
        .await;
    let notion = test_client(&server);
    assert!(
        notion
            .trash_a_page("page-id".to_string())
            .await
            .unwrap()
            .in_trash
    );
    assert!(
        !notion
            .restore_a_page("page-id".to_string())
            .await
            .unwrap()
            .in_trash
    );
}

#[tokio::test]
async fn append_block_children_sends_blocks_and_reads_response() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("PATCH", "/v1/blocks/page-id/children")
        .and(body_partial_json(json!({
            "children": [{"type": "paragraph", "paragraph": {"rich_text": [{"text": {"content": "Hello"}}]}}]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "results": [{"object": "block", "id": "block-id", "type": "paragraph", "paragraph": {"rich_text": []}}]
        })))
        .expect(1)
        .mount(&server)
        .await;
    let block = Block::paragraph(
        ParentType::Page,
        "page-id".to_string(),
        vec!["Hello".to_string()],
    );
    let response = test_client(&server)
        .append_block_children("page-id".to_string(), vec![block])
        .await
        .unwrap();
    assert_eq!(response.results.len(), 1);
    assert_eq!(response.results[0].id, "block-id");
}

#[tokio::test]
async fn append_block_children_splits_at_one_hundred() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    api_mock!("PATCH", "/v1/blocks/page-id/children")
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"object": "list", "results": []})),
        )
        .expect(2)
        .mount(&server)
        .await;
    let blocks = (0..101)
        .map(|index| {
            Block::paragraph(
                ParentType::Page,
                "page-id".to_string(),
                vec![format!("Block {index}")],
            )
        })
        .collect();
    test_client(&server)
        .append_block_children("page-id".to_string(), blocks)
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    let chunk_sizes: Vec<usize> = requests
        .iter()
        .map(|request| {
            request.body_json::<Value>().unwrap()["children"]
                .as_array()
                .unwrap()
                .len()
        })
        .collect();
    assert_eq!(chunk_sizes, vec![100, 1]);
}

#[tokio::test]
async fn every_public_http_method_uses_http_status_and_preserves_error_message() {
    let _guard = lock_mock_server().await;
    let server = MockServer::start().await;
    let notion = test_client(&server);
    macro_rules! assert_api_error {
        ($mock:expr, $call:expr, $message:literal) => {{
            $mock
                .respond_with(error_response($message))
                .expect(1)
                .mount(&server)
                .await;
            let error = $call.await.unwrap_err();
            assert!(error.to_string().contains($message));
            server.reset().await;
        }};
    }
    assert_api_error!(
        api_mock!("GET", "/v1/databases/database-id"),
        notion.retrieve_a_database(),
        "database failed"
    );
    assert_api_error!(
        api_mock!("GET", "/v1/data_sources/data-source-id"),
        notion.retrieve_a_data_source(),
        "data source failed"
    );
    assert_api_error!(
        api_mock!("POST", "/v1/data_sources/data-source-id/query"),
        notion.query_data_source(QueryFilter::new()),
        "query failed"
    );
    assert_api_error!(
        api_mock!("GET", "/v1/pages/page-id"),
        notion.retrieve_a_page("page-id".to_string()),
        "retrieve page failed"
    );
    assert_api_error!(
        api_mock!("POST", "/v1/pages"),
        notion.create_a_page(&page_with_title()),
        "create page failed"
    );
    assert_api_error!(
        api_mock!("PATCH", "/v1/pages/page-id"),
        notion.update_a_page("page-id".to_string(), &page_with_title()),
        "update page failed"
    );
    assert_api_error!(
        api_mock!("PATCH", "/v1/pages/page-id").and(body_json(json!({"in_trash": true}))),
        notion.trash_a_page("page-id".to_string()),
        "trash page failed"
    );
    assert_api_error!(
        api_mock!("PATCH", "/v1/pages/page-id").and(body_json(json!({"in_trash": false}))),
        notion.restore_a_page("page-id".to_string()),
        "restore page failed"
    );
    assert_api_error!(
        api_mock!("PATCH", "/v1/blocks/page-id/children"),
        notion.append_block_children(
            "page-id".to_string(),
            vec![Block::paragraph(
                ParentType::Page,
                "page-id".to_string(),
                vec!["Hello".to_string()]
            )]
        ),
        "append failed"
    );
}

#[test]
fn current_and_legacy_responses_ignore_archived() {
    let current: Page = serde_json::from_value(page_json("current", false)).unwrap();
    let legacy: Page = serde_json::from_value(json!({
        "object": "page", "id": "legacy",
        "parent": {"type": "data_source_id", "data_source_id": "data-source-id"},
        "properties": {}, "archived": true
    }))
    .unwrap();
    let block: Block = serde_json::from_value(json!({
        "object": "block", "id": "block-id", "type": "paragraph",
        "paragraph": {"rich_text": []}, "archived": false
    }))
    .unwrap();
    let database: Database = serde_json::from_value(json!({
        "object": "database", "id": "database-id", "data_sources": [], "archived": false
    }))
    .unwrap();
    let data_source: DataSource = serde_json::from_value(json!({
        "object": "data_source", "id": "data-source-id", "properties": {},
        "parent": {"type": "database_id", "database_id": "database-id"}, "archived": true
    }))
    .unwrap();
    assert_eq!(current.id, "current");
    assert_eq!(legacy.id, "legacy");
    assert_eq!(block.id, "block-id");
    assert_eq!(database.id, "database-id");
    assert_eq!(data_source.id, "data-source-id");
}

// Live-workspace regression tests are retained but excluded from normal test runs.

#[tokio::test]
#[ignore = "requires NOTION_API_KEY and a live workspace"]
async fn test_retrieve_database() {
    let database = Notion::new().retrieve_a_database().await.unwrap();
    assert!(!database.data_sources.is_empty());
}

#[tokio::test]
#[ignore = "requires NOTION_API_KEY and a live workspace"]
async fn test_query_database() {
    let notion = Notion::new();
    let mut filter = QueryFilter::new();
    filter.args(FilterItem::status(
        "Status".to_string(),
        StatusFilterItem::equals("Deep Dive".to_string()),
    ));
    let response = notion.query_data_source(filter).await.unwrap();
    assert!(!response.results.is_empty());
}

#[tokio::test]
#[ignore = "requires NOTION_API_KEY and a live workspace"]
async fn test_query_database_with_pagenation() {
    let response = Notion::new()
        .query_data_source(QueryFilter::new())
        .await
        .unwrap();
    assert!(!response.results.is_empty());
    assert_eq!(response.has_more, Some(false));
}

#[tokio::test]
#[ignore = "requires NOTION_API_KEY and a live workspace"]
async fn test_crud_a_page() {
    let notion = Notion::new();
    let page = page_with_title();
    let created = notion.create_a_page(&page).await.unwrap();
    assert!(!created.id.is_empty());
    let updated = notion
        .update_a_page(created.id.clone(), &page)
        .await
        .unwrap();
    assert_eq!(updated.id, created.id);
    let trashed = notion.trash_a_page(created.id).await.unwrap();
    assert!(trashed.in_trash);
}

#[tokio::test]
#[ignore = "requires NOTION_API_KEY and a live workspace"]
async fn test_crud_blocks() {
    let notion = Notion::new();
    let created = notion.create_a_page(&page_with_title()).await.unwrap();
    assert!(!created.id.is_empty());
    let blocks = vec![
        Block::heading_1(
            ParentType::Page,
            created.id.clone(),
            vec!["Heading".to_string()],
        ),
        Block::paragraph(
            ParentType::Page,
            created.id.clone(),
            vec!["Original Text".to_string()],
        ),
    ];
    let appended = notion
        .append_block_children(created.id.clone(), blocks)
        .await
        .unwrap();
    let original = appended
        .results
        .iter()
        .find(|block| block.type_name == "paragraph")
        .expect("the appended paragraph should be returned");
    assert!(!original.id.is_empty());
    let updated = notion
        .append_block_children(
            original.id.clone(),
            vec![Block::paragraph(
                ParentType::Page,
                original.id.clone(),
                vec!["Updated Text".to_string()],
            )],
        )
        .await
        .unwrap();
    assert!(!updated.results.is_empty());
    let trashed = notion.trash_a_page(created.id).await.unwrap();
    assert!(trashed.in_trash);
}

#[tokio::test]
#[ignore = "requires NOTION_API_KEY and a live workspace"]
async fn test_crud_blocks_many() {
    let notion = Notion::new();
    let created = notion.create_a_page(&page_with_title()).await.unwrap();
    assert!(!created.id.is_empty());
    let blocks = (0..500)
        .map(|index| {
            Block::paragraph(
                ParentType::Page,
                created.id.clone(),
                vec![format!("Test Paragraph {index}")],
            )
        })
        .collect();
    let appended = notion
        .append_block_children(created.id.clone(), blocks)
        .await
        .unwrap();
    assert_eq!(appended.results.len(), 500);
    let first = appended.results.first().expect("500 blocks were returned");
    assert!(!first.id.is_empty());
    let updated = notion
        .append_block_children(
            first.id.clone(),
            vec![Block::paragraph(
                ParentType::Page,
                first.id.clone(),
                vec!["Updated Text".to_string()],
            )],
        )
        .await
        .unwrap();
    assert!(!updated.results.is_empty());
    let trashed = notion.trash_a_page(created.id).await.unwrap();
    assert!(trashed.in_trash);
}
