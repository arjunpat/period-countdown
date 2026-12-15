# periods.io

The countdown site: how long is left of the period in progress at the user's
school, on a background that fills up as it goes. The Chrome extension shows
the same page at `/extn`, in its 400×400 popup.

It is a [Svelte](https://svelte.dev) app in TypeScript, built with
[Vite](https://vite.dev). Svelte compiles the components to plain DOM updates,
so the page ships a small runtime and does little work as it starts.

## Developing

Node 22.13 or later; CI uses the version in the repository's `.node-version`.
The site is an npm workspace of the repository, so it installs from the root:

```sh
npm install        # at the repository's root, for both sites
npm run dev        # here; http://localhost:8080
```

In development the page talks to the API at `http://localhost:8081` and links
to the account site at `http://localhost:8082`. `npm run dev` at the
repository's root starts all three, once the API is set up as in
[Run locally](../api/README.md#run-locally).

The commands run here, or from the root with `--workspace main`.

| Command          | What it does                                                  |
| ---------------- | ------------------------------------------------------------- |
| `npm run dev`    | Serves the page, updating it as files change                  |
| `npm run build`  | Builds the site into `dist/`                                  |
| `npm run check`  | Type-checks the TypeScript and the components                 |
| `npm run lint`   | Checks formatting (Prettier) and lints (ESLint)               |
| `npm run format` | Formats every file                                            |
| `npm test`       | Runs the unit tests (Vitest), in the America/Los_Angeles zone |

CI runs `check`, `lint`, `test` and `build` on every push.

## How it works

`src/main.ts` mounts `App.svelte` and calls `start()` in `src/lib/app.svelte.ts`,
which runs everything that isn't drawing:

- **School data.** The countdown runs on a school's periods (`GET /school/:id`)
  and calendar (`GET /schedule/:id`). The device keeps the last data it got in
  localStorage, so a repeat visit shows the countdown at once and checks for
  changes in the background. Without saved data, it waits for the API, and
  retries with growing pauses until it answers.
- **The timeline** (`timeline.ts`) builds the school's events a day at a
  time: from the calendar's entry for the day, or else from the repeating
  pattern. It answers which event is in progress and how much of it is left.
- **Free periods** (`schedule.ts`). Users who name their classes in their
  settings see days that start at their first class and end after their last;
  periods they name "Free" (or "none") don't count.
- **The countdown** (`countdown.svelte.ts`) updates just after each second
  turns, on the server's clock: `clock.ts` measures the device clock's
  offset from `GET /time` every half hour. It sets the tab's title, the
  table of today's classes (`upcoming.ts`) and the progress bar, which glides
  a whole percent at a time (`progress.svelte.ts`).
- **Settings** (`prefs.svelte.ts`) come from the signed-in account
  (`GET /v4/account`): theme, school, names and meeting links for periods.
  The device keeps them for its next visit. A new device registers first
  (`POST /v4/init`), which sets the `periods_io` cookie.
- **Notifications** (`warning.ts`). With the user's permission, the page
  notifies them when five minutes are left of an event. A dialog asks once,
  and now and then again.
- **Analytics** (`analytics.ts`). One page view per visit with load timings
  (`POST /v4/thanks`), and a note on leaving (`POST /v4/thanks-again`).
  Errors go to `POST /v4/error`.

The components in `src/components/` draw the page. Their styles are scoped to
each; `src/app.css` holds what is global: the reset, the tooltip and the
loading spinner, which `index.html` shows until the countdown starts.

## Deploying

`npm run build` writes the site to `dist/`, which releases carry to the server
([`deploy/README.md`](../deploy/README.md)), to be served at periods.io:

- `index.html` at `/` and at `/extn` (the extension's popup).
- `assets/` holds the script and styles, named by their contents: cache them
  for a year (`Cache-Control: public, max-age=31536000, immutable`).
- Everything else (`index.html`, `manifest.json`, `robots.txt`, `img/`) keeps
  its name: cache it briefly. A visitor's browser uses its copy of
  `index.html` for as long as it is cached, so that is how long a new version
  takes to reach them.

Fonts load from Google Fonts.
