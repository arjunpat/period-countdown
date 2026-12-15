# period-countdown

A simple way to keep track of the remaining time in class, at
[periods.io](https://periods.io).

**[Add your school or update its schedule →](timing-data/README.md)**

## Repository layout

| Path                  | What it is                                                    |
| --------------------- | ------------------------------------------------------------- |
| `api/`                | The API server (Rust, axum) behind api.periods.io             |
| `timing-data/data/`   | Every school's periods and schedules                          |
| `timing-data/parser/` | Parser and validator for the school data (Rust library + CLI) |
| `main/`               | The countdown site (Svelte), periods.io                       |
| `account/`            | The settings site (SvelteKit), account.periods.io             |
| `extension/`          | The Chrome extension, which shows periods.io/extn             |
| `deploy/`             | How the server runs it all, and installs releases             |

The Rust crates form one Cargo workspace: `cargo test --workspace` runs every
test. See [`api/README.md`](api/README.md) to run the server.

The two sites are npm workspaces: `npm install` at the root installs both, and
`npm run check`, `lint`, `test` and `build` there run in both. `npm run dev`
starts the server and both sites together, once the server is set up as in
[Run locally](api/README.md#run-locally).
