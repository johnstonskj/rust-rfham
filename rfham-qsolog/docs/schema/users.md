# Table users

| # | Column                        | Type           | Unique  | Null | Constraints        |
|--:|-------------------------------|----------------|---------|------|--------------------|
| 1 | `id`                          | ID             | **Yes** | No   | **`PRIMARY KEY`**  |
| 2 | `external_id`                 | EXT-ID         | Yes     | No   |                    |
| 3 | `created`                     | AUTO-TIMESTAMP | No      | No   |                    |
| 4 | `last_modified`               | AUTO-TIMESTAMP | No      | No   |                    |
| 5 | `userid`                      | CALLSIGN       | Yes     | No   |                    |

## Indices

| Index Name                    | Unique | 1 | 2    | 3 | 4 | 5   |
|-------------------------------|--------|---|------|---|---|-----|
| `idx_users_external_key`      | Yes    |   | Yes  |   |   |     |
| `idx_users_userid`            | Yes    |   |      |   |   | Yes |
