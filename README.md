[![CI](https://github.com/akitenkrad/rs-notion-tools/actions/workflows/ci.yml/badge.svg)](https://github.com/akitenkrad/rs-notion-tools/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/notion-tools.svg)](https://crates.io/crates/notion-tools)

# notion-tools

`notion-tools` is an async Rust client for the Notion API. It provides typed helpers for databases,
data sources, pages, and blocks, and targets Notion API version `2026-03-11`.

<img src="LOGO.png" alt="notion-tools logo" width="150" height="150">

## Installation

```shell
cargo add notion-tools
```

## Configuration

The client reads these process environment variables:

| Variable | Required | Purpose |
|---|:---:|---|
| `NOTION_API_KEY` | Yes | Notion integration token used for authentication |
| `NOTION_DATABASE_ID` | For database retrieval | Database ID used by `retrieve_a_database` |
| `NOTION_DATA_SOURCE_ID` | For data-source operations | Data-source ID used by retrieval, queries, and page creation examples |

`NOTION_DATABASE_ID` and `NOTION_DATA_SOURCE_ID` may also be set at runtime with
`Notion::database` and `Notion::data_source`.

To find a data-source ID, set the database ID, call `retrieve_a_database`, and inspect the returned
`database.data_sources`. Each entry contains an `id` and `name`. Store the selected `id` in
`NOTION_DATA_SOURCE_ID`.

## Examples

### Query a data source

`query_data_source` follows `next_cursor` automatically and concatenates all pages.

```rust,no_run
use anyhow::Result;
use notion_tools::{Notion, structs::query_filter::*};

#[tokio::main]
async fn main() -> Result<()> {
    let mut filter = QueryFilter::new();
    filter.args(FilterItem::status(
        "Status".to_string(),
        StatusFilterItem::equals("Ready".to_string()),
    ));

    let response = Notion::new().query_data_source(filter).await?;
    println!("{} pages", response.results.len());
    Ok(())
}
```

### Create a page

```rust,no_run
use anyhow::Result;
use fxhash::FxHashMap;
use notion_tools::{Notion, structs::{common::*, page::*}};

#[tokio::main]
async fn main() -> Result<()> {
    let notion = Notion::new();
    let mut properties = FxHashMap::default();
    properties.insert(
        "Name".to_string(),
        PageProperty::title(RichText::from_str("New page".to_string())),
    );

    let mut page = Page::from_properties(properties);
    page.parent = Parent::from(ParentType::DataSource, notion.data_source_id.clone());
    let created = notion.create_a_page(&page).await?;
    println!("{}", created.id);
    Ok(())
}
```

### Append blocks

```rust,no_run
use anyhow::Result;
use notion_tools::{Notion, structs::{block::Block, common::ParentType}};

#[tokio::main]
async fn main() -> Result<()> {
    let notion = Notion::new();
    let page_id = "page-id".to_string();
    let paragraph = Block::paragraph(
        ParentType::Page,
        page_id.clone(),
        vec!["Hello from Rust".to_string()],
    );

    notion.append_block_children(page_id, vec![paragraph]).await?;
    Ok(())
}
```

## Implemented API

| Notion operation | Public method |
|---|---|
| Retrieve a database | `retrieve_a_database` |
| Retrieve a data source | `retrieve_a_data_source` |
| Query a data source | `query_data_source` |
| Create a page | `create_a_page` |
| Retrieve a page | `retrieve_a_page` |
| Update a page | `update_a_page` |
| Trash a page | `trash_a_page` |
| Restore a page | `restore_a_page` |
| Append block children | `append_block_children` |

The 0.2.0 release contains breaking changes from 0.1.x. See [CHANGELOG.md](CHANGELOG.md) for the
migration table.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE_APACHE) or the
[MIT License](LICENSE_MIT), at your option.
