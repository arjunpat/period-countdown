# periods-api

The API server behind api.periods.io, in Rust ([axum](https://docs.rs/axum)
and [sqlx](https://docs.rs/sqlx) with MySQL).

## Endpoints

Every response is JSON: `{"success":true,"data":...}` or
`{"success":false,"error":...}` (see `src/response.rs`).

**Public**, cacheable, no cookie needed:

| Endpoint             | Returns                                             |
| -------------------- | --------------------------------------------------- |
| `GET /time`          | The server's clock, in milliseconds since the epoch |
| `GET /schools`       | Every school's id and name                          |
| `GET /school/{id}`   | A school's periods and daily schedules              |
| `GET /schedule/{id}` | Which schedule applies on which day                 |
| `GET /periods/{id}`  | A school's period names                             |
| `GET /themes`        | The color themes, in index order                    |

**`/v4`**, for a browser's device and its signed-in user. Devices are
identified by the `periods_io` cookie; `src/session.rs` explains how.

| Endpoint                         | Does                                                  |
| -------------------------------- | ----------------------------------------------------- |
| `POST /v4/init`                  | Creates a device (and cookie) for a new browser       |
| `GET /v4/account`                | The signed-in user's account and settings             |
| `POST /v4/login`                 | Signs in with a Google OAuth access token             |
| `POST /v4/logout`                | Signs out                                             |
| `POST /v4/update-preferences`    | Saves theme, school, period names and meeting links   |
| `POST /v4/thanks`                | Records a page view and its load timings              |
| `POST /v4/thanks-again`          | Records when the visitor left the page                |
| `POST /v4/error`                 | Stores an error report from a frontend                |
| `POST /v4/notif-on`              | Records that notifications were turned on             |
| `GET /v4/admin/analytics`        | Usage summary for a time range (admins only)          |
| `GET /v4/admin/bucket/{table}`   | Rows created per interval, for charts (admins only)   |

Each handler's doc comment describes its request and responses.

## Run locally

You need MySQL 5.7 or later (for example `brew install mysql@8.4 && brew
services start mysql@8.4`) with an empty database:

```sh
mysql -u root -e "CREATE DATABASE periods_io"
cp api/.env.example .env          # at the repository root; edit as needed
cargo run -p periods-api          # creates the tables on first run
```

The frontends' development builds expect the API on port 8081.

```sh
cargo run -p periods-api check       # check settings, school data and database
cargo run -p periods-api check-data  # check school data only
```

## Settings

Read from the environment, or a `.env` file in the working directory or one
of its parents. `api/.env.example` has every variable.

| Variable              | Meaning                                                                    |
| --------------------- | -------------------------------------------------------------------------- |
| `PORT`                | Port to listen on (required)                                               |
| `HOST`                | Address to listen on; default `localhost` (every loopback address)         |
| `NODE_ENV`            | `production` for production cookies and allowed origins                    |
| `JWT_SECRET`          | Signs the `periods_io` cookie (required). Changing it signs everyone out   |
| `MYSQL_HOST`          | Database host (required)                                                   |
| `MYSQL_PORT`          | Database port; default 3306                                                |
| `MYSQL_USER`          | Database user (required)                                                   |
| `MYSQL_PASS`          | Database password                                                          |
| `MYSQL_DB`            | Database name (required)                                                   |
| `ADMIN_EMAILS`        | Comma-separated accounts that can see the admin reports                   |
| `TIMING_DATA_DIR`     | School data; default `timing-data/data`                                    |
| `GOOGLE_USERINFO_URL` | Where sign-in tokens are checked; for tests only                           |
| `RUST_LOG`            | Log filter; default `info`                                                 |

In production, only `https://periods.io`, `https://www.periods.io` and
`https://account.periods.io` may make requests with cookies. Otherwise,
`http://localhost` and `http://127.0.0.1` on any port may.

## Database

`schema.sql` creates any missing tables at startup; existing tables are never
changed. Its TODOs list known problems with the schema. `periods-api check`
reports tables whose columns don't match it.

Values that don't fit their columns are cut to fit (text) or stored as `NULL`
(numbers), rather than refused. Text the tables' character set can't hold is
refused, though: MySQL 5.7 creates tables in latin1 (see the TODO in
`schema.sql`).

## Tests

```sh
DATABASE_URL=mysql://root@localhost:3306/periods_test cargo test --workspace
```

The `/v4` tests (`tests/v4.rs`) create a fresh database for each test on the
MySQL server in `DATABASE_URL`, whose database (here `periods_test`) must
exist; Google sign-in is replaced by a stand-in server. CI runs them against
MySQL 5.7, as in production, and 8.0.

## Deploying

The server runs the API from a checkout of this repository in
`/root/period-countdown`, which also holds the `periods-api` binary and the
settings in `.env` (both ignored by git), as the systemd service in
[`deploy/periods-api.service`](deploy/periods-api.service). The school data is
the checkout's own `timing-data/data`.

The data and the code are updated separately. The server reads the school data
when it starts, so a data change needs a pull and a restart. `check` verifies
the settings, school data and database first:

```sh
cd /root/period-countdown
git pull --ff-only && ./periods-api check && systemctl restart periods-api
```

Code changes are released: every push to `main` that changes the API runs the
[release workflow](../.github/workflows/release-api.yml), which runs CI, builds
static Linux binaries (x86_64 and aarch64), checks them against the school data
and publishes them as a GitHub release. To install the latest:

```sh
cd /root/period-countdown
curl -fsSL -o periods-api.new \
  https://github.com/arjunpat/period-countdown/releases/latest/download/periods-api-x86_64-linux
chmod +x periods-api.new && ./periods-api.new check \
  && mv periods-api.new periods-api && systemctl restart periods-api
```

`check` names the commit a binary was built from. For a specific release, such
as an earlier one to roll back to, replace `releases/latest/download` with
`releases/download/<tag>`. When a release changes the format of the school
data, pull the data first; `check` refuses data the binary can't read.

To set up a new server, clone the repository, put the settings in its `.env`,
install a release as above, then the service:

```sh
git clone -b main https://github.com/arjunpat/period-countdown.git /root/period-countdown
cp /root/period-countdown/api/deploy/periods-api.service /etc/systemd/system/
systemctl daemon-reload && systemctl enable --now periods-api
```

If a pull changes `deploy/periods-api.service`, copy it again and run
`systemctl daemon-reload`.

```sh
systemctl status periods-api
journalctl -u periods-api -f       # logs
```

nginx proxies `https://api.periods.io` to `http://localhost:$PORT`.
