# Package rfham-qsolog

This Rust package is a part of the larger rfham repository and provides a library
and binary for QSO, or contact, logging.

## The library

Will provide:

1. A domain model for contacts, logs, and more.
2. A resource-oriented API layer, closely aligned to the domain mode, with
   default JSON serialization for access to model objects.
3. An adapter-based storage layer with:
   1. SQL storage implemented using SQLite for single-user usage.
   2. ADIF import and export.
4. An auth layer with:
   1. pluggable authentication,
   2. Authorization based on ...
5. Event-based notification based on the N1MM messaging.

## The binary `qso`

Will provide:

### qso create

Create a new database as a single user SQLite file.

```bash
> qso create --help

    qso create [options] [DBFILE]

OPTIONS
--callsign, -c          Callsign of user.
--name, -n              Name of user.
--interactive           Ask for any missing options.
--verbose               Increase tracing output.
--quiet                 Decrease tracing output.

DBFILE                  Path to database file, must not exist.
```

### qso dump

Dump contents of database as a single Markdown formatted file to stdout.
Used for debugging.

```bash
> qso dump --help

    qso dump [options] [DBFILE]

OPTIONS
--no-color              Turn off colorization of output.
--verbose               Increase tracing output.
--quiet                 Decrease tracing output.

DBFILE                  Path to database file, must exist.
```

### qso serve

Run as a server, enable the API according to the details in `qsolog.toml` (see
[configuration](#configuration)).

```bash
> qso serve --help

    qso serve [options]

OPTIONS
--config, -c            Path to configuration file, if not default.
--no-color              Turn off colorization of log output.
--verbose               Increase tracing output.
--quiet                 Decrease tracing output.

DBFILE                  Path to database file, must exist.
```

### qso import

Import the contents of a file into the database.

```bash
> qso import --help

    qso create [options] [DBFILE]

OPTIONS
--no-color              Turn off colorization of output.
--verbose               Increase tracing output.
--quiet                 Decrease tracing output.

DBFILE                  Path to database file, must exist.
```

## Configuration

This file is searched for in the following directories in order:

1. `${XDG_CONFIG_HOME}/qsolog/qso-server.toml`
2. `${HOME}/.config/qsolog/qso-server.toml`
3. `${PWD}/.config/qso-server.toml`
4. `${PWD}/qso-server.toml`

```toml
[storage]
provider = "sqlite"
path = "/Users/me/Documents/qsolog/db.sql"

[api]
host = "127.0.0.1"
port = "8080"

[events.broadcast]
type = "unix"
path = "/tmp/qsolog-events"

[events.listen]
tag-as = "N1MM"
connection = {
    type = "ip",
    host = "127.0.0.1",
    port = 9901
}

[telemetry.tracing]
filters = ["warn"]
directory = "qsolog-server"
interval = "daily"
max-file-count = 14
max-file-size = 268_435_456

[telemetry.metrics]

[[rigs]]
connect = "serial:/dev/cu.usbserial-A10KMJZB:38400;stop-bits=2"
usage = "read"
```

Future additions:

1. authentication plugins
2. authorization store
