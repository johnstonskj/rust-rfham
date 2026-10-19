# Table stations

| # | Column                | Type           | Unique  | Null | Constraints         |
|--:|-----------------------|----------------|---------|------|---------------------|
| 1 | `id`                  | ID             | **Yes** | No   | **`PRIMARY KEY`**   |
| 2 | `created`             | AUTO-TIMESTAMP | No      | No   |                     |
| 3 | `callsign`            | CALLSIGN       | No      | No   |                     |
| 4 | `name`                | LABEL          | No      | No   |                     |
| 5 | `notes`               | TEXT           | No      | No   |                     |

## Indices

| Index Name                    | Unique | 1 | 2 | 3   | 4 | 5 |
|-------------------------------|--------|---|---|-----|---|---|
| `idx_stations_callsign`       | No     |   |   | Yes |   |   |
