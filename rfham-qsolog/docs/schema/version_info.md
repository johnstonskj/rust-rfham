# Table version_info

| # | Column           | Type           | Unique | Null |
|--:|------------------|----------------|--------|------|
| 1 | `created`        | AUTO-TIMESTAMP | No     | No   |
| 2 | `last_modified`  | AUTO-TIMESTAMP | No     | No   |
| 3 | `schema_version` | SEMVER         | No     | No   |
| 4 | `extensions`     | TEXT           | No     | Yes  |

The current schema version is **0.1.0**.
