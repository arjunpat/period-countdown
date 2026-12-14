# period-countdown

A simple way to keep track of the remaining time in class, at
[periods.io](https://periods.io).

**[Add your school or update its schedule →](timing-data/README.md)**

## Repository layout

| Path                   | What it is                                                   |
| ---------------------- | ------------------------------------------------------------ |
| `api/`                 | The API server (Rust, axum) behind api.periods.io            |
| `timing-data/data/`    | Every school's periods and schedules                         |
| `timing-data/parser/`  | Parser and validator for the school data (Rust library + CLI) |
| `main/`                | The countdown site (Svelte), periods.io                      |
| `account/`             | The settings site (SvelteKit), account.periods.io            |
| `extension/`           | The Chrome extension, which shows periods.io/extn            |

The Rust crates form one Cargo workspace: `cargo test --workspace` runs every
test. See [`api/README.md`](api/README.md) to run the server.
