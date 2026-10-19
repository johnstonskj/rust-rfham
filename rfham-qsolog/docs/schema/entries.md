# Table entries

| #  | Column                | Type           | Unique  | Null | Constraints                                        |
|---:|-----------------------|----------------|---------|------|----------------------------------------------------|
| 1  | `id`                  | ID             | **Yes** | No   | **`PRIMARY KEY`**                                  |
| 2  | `in_log`              | ID             | No      | No   | `FOREIGN KEY (_) REFERENCES logs(id)`              |
| 3  | `external_id`         | EXT-ID         | Yes     | No   |                                                    |
| 4  | `created`             | AUTO-TIMESTAMP | No      | No   |                                                    |
| 5  | `started`             | TIMESTAMP      | No      | Yes  |                                                    |
| 6  | `ended`               | TIMESTAMP      | No      | Yes  |                                                    |
| 7  | `station_id`          | ID             | No      | No   | `FOREIGN KEY (_) REFERENCES stations(id)`          |
| 8  | `station_location_id` | ID             | No      | No   | `FOREIGN KEY (_) REFERENCES station_locations(id)` |
| 9  | `club_callsign`       | CALLSIGN       | No      | Yes  |                                                    |
| 10 | `frequency`           | INTEGER        | No      | No   |                                                    |
| 11 | `band`                | INTEGER        | No      | No   |                                                    |
| 12 | `mode`                | TEXT           | No      | No   | `length(_) <= 10`                                  |
| 13 | `recv_signal_report`  | TEXT           | No      | No   | `length(_) <= 8`                                   |
| 14 | `txmt_signal_report`  | TEXT           | No      | No   | `length(_) <= 8`                                   |
| 15 | `notes`               | TEXT           | No      | Yes  |                                                    |

## Indices

| Index Name                    | Unique | 1 | 2   | 3   | 4 | 5 | 6 | 7   | 8   | 9 | 10 | 11  | 12  | 13 | 14 | 15 |
|-------------------------------|--------|---|-----|-----|---|---|---|-----|-----|---|----|-----|-----|----|----|----|
| `idx_entries_in_log`          | Yes    |   | Yes |     |   |   |   |     |     |   |    |     |     |    |    |    |
| `idx_entries_external_key`    | Yes    |   |     | Yes |   |   |   |     |     |   |    |     |     |    |    |    |
| `idx_entries_station`         | No     |   |     |     |   |   |   | Yes |     |   |    |     |     |    |    |    |
| `idx_entries_location`        | No     |   |     |     |   |   |   |     | Yes |   |    |     |     |    |    |    |
| `idx_entries_band`            | No     |   |     |     |   |   |   |     |     |   |    | Yes |     |    |    |    |
| `idx_entries_mode`            | No     |   |     |     |   |   |   |     |     |   |    |     | Yes |    |    |    |
