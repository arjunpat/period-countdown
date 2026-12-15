# account.periods.io

The settings site: users sign in with Google and choose what the countdown at
periods.io shows them: names for their classes, meeting links, their school
and a theme. Admins also see reports on how the site is used.

It is a [SvelteKit](https://svelte.dev/docs/kit) app in TypeScript, built as a
single page: every path is served the same `index.html`, and the page routes
in the browser.

## Developing

Node 22.17 or later; CI uses the version in the repository's `.node-version`.
The site is an npm workspace of the repository, so it installs from the root:

```sh
npm install        # at the repository's root, for both sites
npm run dev        # here; http://localhost:8082
```

In development the site talks to the API at `http://localhost:8081` and links
back to the countdown site at `http://localhost:8080`; Google returns
signed-in users to `http://localhost:8082/`. `npm run dev` at the
repository's root starts all three, once the API is set up as in
[Run locally](../api/README.md#run-locally).

The commands run here, or from the root with `--workspace account`.

| Command          | What it does                                    |
| ---------------- | ----------------------------------------------- |
| `npm run dev`    | Serves the site, updating it as files change    |
| `npm run build`  | Builds the site into `build/`                   |
| `npm run check`  | Type-checks the TypeScript and the components   |
| `npm run lint`   | Checks formatting (Prettier) and lints (ESLint) |
| `npm run format` | Formats every file                              |
| `npm test`       | Runs the unit tests (Vitest)                    |

CI runs `check`, `lint`, `test` and `build` on every push.

Modules import each other through `#lib/…` (`package.json`'s `imports`), with
their extensions.

## How it works

- **Signing in** (`src/lib/session.svelte.ts`, which `src/hooks.client.ts`
  starts as the page opens). The page asks for the account
  (`GET /v4/account`). A user who isn't signed in is sent to Google, which
  sends them back to `/` with an access token in the URL's hash; the page
  registers the device if it is new (`POST /v4/init`, which sets the
  `periods_io` cookie) and signs it in with the token (`POST /v4/login`).
  The account shows a moment and a half after it arrives, as the title's
  underline draws in.
- **Settings** (`src/routes/settings/`, `src/lib/settings.svelte.ts`). The
  form starts as the account's settings, and the tabs edit it: class names
  and meeting links for the periods of the user's school
  (`GET /periods/:school`), the school (`GET /schools`) and the theme
  (`GET /themes`). Saving (`POST /v4/update-preferences`) sends the names of
  the periods on the school's list, so it waits for the list. While a
  meeting link isn't a web address, it saves nothing and shows the link.
  Ctrl+S (⌘S on a Mac) saves too.
- **Logging out** (`/logout`) signs the device out (`POST /v4/logout`), then
  goes to Google to sign in again.
- **Admin pages** (`src/routes/admin/`), linked for admins only: a report of
  any stretch of time (`GET /v4/admin/analytics`), and a chart of hits, events
  and new users over it (`GET /v4/admin/bucket/:table`, drawn with
  [Chart.js](https://www.chartjs.org)).
- **Analytics** (`src/lib/analytics.ts`). In production, each page shown is
  counted in Google Analytics (GA4), under the measurement ID set there. The
  countdown site counts its visits itself, through the API.
- **Failures.** If the API can't be reached, or the sign-in fails, the page
  says so (`src/lib/failure.svelte.ts`), in place of the page it was showing.
  An unknown path counts down to the settings page.

`src/routes/+layout.svelte` draws the links at the top and brings each page
in. Component styles are scoped to each; `src/app.css` holds what is global:
the reset, the highlighted title, the loading spinner, and the inputs and
buttons that pages share.

## Deploying

`npm run build` writes the site to `build/`, which releases carry to the
server ([`deploy/README.md`](../deploy/README.md)), to be served at
account.periods.io:

- `index.html` for every path that isn't a file: the page routes itself, and
  shows its own page for a path it doesn't know.
- `_app/immutable/` holds the scripts and styles, named by their contents:
  cache them for a year (`Cache-Control: public, max-age=31536000, immutable`).
- Everything else (`index.html`, `_app/version.json`, `1024.png`) keeps its
  name: cache it briefly.

Fonts load from Google Fonts.
