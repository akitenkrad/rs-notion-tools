# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-16

### Added

- Support for the Notion API version `2026-03-11`.
- `Notion::retrieve_a_data_source` and the `DataSource` model.
- `Notion::data_source` and the `NOTION_DATA_SOURCE_ID` environment variable.
- `Notion::trash_a_page` and `Notion::restore_a_page` using `in_trash`.
- `Notion::base_url` for local testing and custom API origins.
- Network-free HTTP contract tests backed by a local mock server.
- GitHub Actions checks for formatting, clippy, and tests.

### Changed

- **Breaking:** `query_database` was renamed to `query_data_source` and now uses
  `/v1/data_sources/{id}/query`. It follows pagination automatically and concatenates the results.
- **Breaking:** pages created under a data source use `ParentType::DataSource` and
  `Parent.data_source_id`.
- **Breaking:** database property schemas moved from `Database.properties` to
  `retrieve_a_data_source().properties`.
- `retrieve_a_database` now returns `Database.data_sources` entries containing data-source IDs and
  names.
- HTTP failures are detected from the HTTP status code, and Notion's error message is preserved.
- Page create and update requests serialize only writable fields.
- The package license expression is now `MIT OR Apache-2.0`.

### Removed

- **Breaking:** `query_database`; use `query_data_source`.
- **Breaking:** `archive_a_page`; use `trash_a_page`.
- **Breaking:** `archived` fields from `Page`, `Block`, `Database`, and `DataSource`; use `in_trash`.
- `Database.properties`; retrieve the data source to access its property schema.
- CircleCI configuration.

### Migration from 0.1.x

| 0.1.x | 0.2.0 |
|---|---|
| `query_database(filter)` | `query_data_source(filter)` |
| `archive_a_page(page_id, parent_id, parent_type)` | `trash_a_page(page_id)` |
| `ParentType::Database` for page creation | `ParentType::DataSource` |
| `NOTION_DATABASE_ID` used for queries and page creation | Set `NOTION_DATA_SOURCE_ID` |
| `Database.properties` | `retrieve_a_data_source().properties` |

To find a data-source ID, call `retrieve_a_database` and inspect `Database.data_sources`.

[Unreleased]: https://github.com/akitenkrad/rs-notion-tools/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/akitenkrad/rs-notion-tools/compare/v0.1.7...v0.2.0
