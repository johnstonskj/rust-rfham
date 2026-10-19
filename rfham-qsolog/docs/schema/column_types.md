# Column Types

## CALLSIGN

| **Base type**   | `TEXT`                                  |
| **Constraint**  | `length() >= 2 AND length() <= 10`      |

## ID

| **Base type**   | `INTEGER`     |

## EXT-ID

| **Base type**   | `TEXT`                                  |
| **Unique**?     | Yes                                     |
| **Null**?       | No                                      |
| **Generated**   | `ALWAYS AS (gen_random_uuid()) STORED`  |
| **Constraint**  | `length(_) = 32`                        |

## GRID

| **Base type**   | `TEXT`                                                 |
| **Constraint**  | `_ REGEXP '..' AND length(_) >= 2 AND length(_) <= 10` |

The following is the regular expression used for validating a Maidenhead locator column.

```re
^[a-rA-R]{2}([0-9]{2}([a-xA-X]{2}([0-9]{2})?)?([a-xA-X]{2}([0-9]{2})?([a-xA-X]{2}([0-9]{2})?)?)?)?$
```

## LABEL

| **Base type**   | `TEXT`            |
| **Constraint**  | `length(_) <= 40` |

## SEMVER

| **Base type**   | `TEXT`          |
| **Constraint**  | `_ REGEXP '..'` |

The following is the regular expression used for validating semantic version
values.

```re
^[0-9]+(\.[0-9]+(\.[0-9]+)?)?(-[a-zA-Z][a-zA-Z0-9_+/]*)?$
```

## TAG

| **Base type**   | `TEXT`        |
| **Constraint**  | `REGEXP '..'` |

```re
^[\p{Lu}\p{Ll}\p{Lt}\p{Pd}\p{So}]{,16}$
```

## TIMESTAMP

| **Base type**   | `TEXT`           |
| **Constraint**  | `length(_) = 19` |

### AUTO-TIMESTAMP

| **Base type**   | `TIMESTAMP`           |
| **Default**     | `CURRENT_TIMESTAMP`   |
| **Constraint**  | `length(_) = 19` |

```sql
CREATE TRIGGER {trigger_name}
AFTER UPDATE ON {table_name}
FOR EACH ROW
BEGIN
    UPDATE {table_name} 
    SET {last_modified} = CURRENT_TIMESTAMP 
    WHERE id = old.id;
END
```
