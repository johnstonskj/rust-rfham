# Table logs

| # | Column                        | Type           | Unique  | Null | Constraints                                        |
|--:|-------------------------------|----------------|---------|------|----------------------------------------------------|
| 1 | `id`                          | ID             | **Yes** | No   | **`PRIMARY KEY`**                                  |
| 2 | `external_id`                 | EXT-ID         | Yes     | No   |                                                    |
| 3 | `created`                     | AUTO-TIMESTAMP | No      | No   |                                                    |
| 4 | `label`                       | LABEL          | No      | No   |                                                    |
| 5 | `default_station_id`          | ID             | No      | No   | `FOREIGN KEY (_) REFERENCES stations(id)`          |
| 6 | `default_station_location_id` | ID             | No      | No   | `FOREIGN KEY (_) REFERENCES station_locations(id)` |
| 7 | `notes`                       | TEXT           | No      | Yes  |                                                    |

## Indices

| Index Name                | Unique | 1 | 2   | 3 | 4 | 5 |
|---------------------------|--------|---|-----|---|---|---|
| `idx_logs_external_key`   | Yes    |   | Yes |   |   |   |
