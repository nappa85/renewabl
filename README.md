# renewabl

## Database

Application runs on Postgres, for easyness a `docker-compose` file has been included in the project, but any Postgres server can be used.

### Init

Application is self sufficient and will create database on first start

### Example data

A `data.sql` file has been included in the project, it can be used to init a void test database

## Unit tests

Unit tests can be run with
```bash
cargo test
```

## Run

Application can be launched with
```bash
cargo run
```

or, for better performances
```bash
cargo run --release
```

### Config

Application accepts 2 types of config value, in any combination:

#### Toml file

A fine `renewabl.toml` has been included in the project with testing defaults

#### Env vars

Env vars can be used instead of toml file, or to partially override it, and are:
* RENEWABL_DATABASE_URL
* RENEWABL_BIND_ADDR

### Endpoints

* GET `/time_series` with mandatory parameter `granularity` (can be `hourly`, `daily` or `monthly`), optional parameters `from_date` and `to_date` as datetimes in format RFC 3339
* GET `/time_series/history` returns last 10 requests

### OpenAPI

Swagger UI can be reached via `/swagger-ui`
