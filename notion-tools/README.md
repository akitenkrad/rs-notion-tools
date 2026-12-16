[![CI](https://github.com/akitenkrad/rs-notion-tools/actions/workflows/ci.yml/badge.svg)](https://github.com/akitenkrad/rs-notion-tools/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/notion-tools.svg)](https://crates.io/crates/notion-tools)

# notion-tools

`notion-tools` is an async Rust client for Notion databases, data sources, pages, and blocks. It
targets Notion API version `2026-03-11`.

## Configuration

Set `NOTION_API_KEY`, `NOTION_DATABASE_ID`, and `NOTION_DATA_SOURCE_ID` in the process environment.
The API key is required. The IDs can instead be configured with `Notion::database` and
`Notion::data_source`.

To discover a data-source ID, call `retrieve_a_database` and inspect `database.data_sources` for
the desired `id` and `name`.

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

See the [repository README](https://github.com/akitenkrad/rs-notion-tools#readme) for complete
examples. For migration from 0.1.x, see the
[changelog](https://github.com/akitenkrad/rs-notion-tools/blob/main/CHANGELOG.md).

## License

Licensed under either the Apache License, Version 2.0 or the MIT License, at your option.
