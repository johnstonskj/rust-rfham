# Table station_locations

| #  | Column                | Type              | Unique  | Null | Constraints                                |
|---:|-----------------------|-------------------|---------|------|--------------------------------------------|
| 1  | `id`                  | ID                | **Yes** | No   | **`PRIMARY KEY`**                          |
| 2  | `station_id`          | ID                | No      | No   | `FOREIGN KEY (_) REFERENCES stations(id)`  |
| 3  | `created`             | AUTO-TIMESTAMP    | No      | No   |                                            |
| 4  | `kind`                | TEXT              | No      | No   |                                            |
| 5  | `locator_grid`        | GRID              | No      | No   |                                            |
| 6  | `elevation`           | INTEGER           | No      | Yes  |                                            |
| 7  | `street`              | TEXT              | No      | Yes  |                                            |
| 8  | `street_line_2`       | TEXT              | No      | Yes  |                                            |
| 9  | `city`                | TEXT              | No      | Yes  |                                            |
| 10 | `county_or_district`  | TEXT              | No      | Yes  |                                            |
| 11 | `state_or_province`   | TEXT              | No      | Yes  |                                            |
| 12 | `postal_code`         | TEXT              | No      | Yes  |                                            |
| 13 | `country`             | TEXT              | No      | Yes  |                                            |
| 14 | `tz_offset`           | INTEGER           | No      | Yes  |                                            |
| 15 | `itu_zone`            | INTEGER           | No      | Yes  | `_ >= 1 AND _ <= 3`                        |
| 16 | `notes`               | TEXT              | No      | Yes  |                                            |

## Indices

| Index Name                        | Unique | 1 | 2 | 3 | 4 | 5   | 6 | 7 | 8 | 9 | 10 | 11  | 12 | 13  | 14 | 15 | 16 |
|-----------------------------------|--------|---|---|---|---|-----|---|---|---|---|----|-----|----|-----|----|----|----|
| `idx_stations_grid`               | No     |   |   |   |   | Yes |   |   |   |   |    |     |    |     |    |    |    |
| `idx_stations_state_or_province`  | No     |   |   |   |   |     |   |   |   |   |    | Yes |    |     |    |    |    |
| `idx_stations_country`            | No     |   |   |   |   |     |   |   |   |   |    |     |    | Yes |    |    |    |
