# Adding or updating a school

periods.io shows the time left in class for the schools listed here. To add
your school or fix its schedule, edit these files and open a pull request.
We'll review it, help fix any problems, and put it live.

You don't need to install anything: every pull request is checked
automatically, and any error message points to the exact line to fix. The
easiest way is on GitHub itself: open a file and use the pencil icon to edit
it, or use **Add file → Create new file** in a folder. GitHub copies the
repository to your account and opens the pull request for you.

## 1. Pick an id and a name

Each school has an **id**, used internally (lowercase letters, digits, and
underscores, such as `mvhs`), and a **name** shown to users, such as
`Mountain View High School, CA`. Make the name specific enough to tell your
school apart from others with the same name.

Add your school to [`data/directory.json`](data/directory.json):

```json
"mvhs": {
  "name": "Mountain View High School, CA"
}
```

If your school uses exactly the same schedule as one already listed, point to
that school's folder instead of copying it: `"folder": "mvhs"`.

## 2. Create the folder

Copy [`data/example`](data/example) to `data/<your id>`. It contains the two
files described below, with comments explaining each part. Use them, or
another school's files, as a starting point.

## 3. `school.txt`: periods and daily schedules

```text
* periods
Period 1
Period 2

* non-periods
Tutorial

* schedule weekend "Weekend"

* schedule regular "Regular Day"
8:30 Period 1
9:20 Passing
9:25 Period 2
10:15 Lunch
10:50 Tutorial
11:30 Free
```

- **`* periods`** lists the periods students can rename (for example, to
  "Math") or attach a class meeting link to. One per line.
- **`* non-periods`** (optional) lists other events students can't rename.
  `Free`, `Brunch`, `Break`, `Lunch`, and `Passing` are always available, so
  don't list them here.
- **`* schedule <id> "<Name>"`** defines one kind of day. The id uses
  lowercase letters, digits, and hyphens (`schedule-a`, `finals-day-1`); the
  name is what users see. Each line below it is a start time in 24-hour time
  (1:40 PM is `13:40`) and an event; the event lasts until the next one
  starts. Every schedule ends with `Free`, which marks the end of the school
  day. A schedule with no lines is a day without school.

## 4. `schedule.txt`: which schedule applies on each day

```text
* repeat 2025/8/10
weekend
regular
regular
regular
regular
regular
weekend

* calendar
2025/9/1 weekend "Labor Day"
2025/11/26-2025/11/30 weekend "Thanksgiving Break"
2025/12/19 minimum
```

- **`* repeat <date>`** sets the normal cycle of days: one schedule id per
  line, starting on that date and repeating forever. The first line is the
  schedule for that date itself, so the date must fall on the day the cycle
  starts with: if the first line is Sunday's `weekend`, pick a Sunday. A week
  has seven lines; schools that alternate weeks can list fourteen.
- **`* calendar`** (optional) overrides the cycle on a date or a range of
  dates, both ends included, with an optional name to show instead of the
  schedule's. If entries overlap, the later one wins, so a single school day
  can be carved out of a longer break by listing it after the break.

Dates are written year first: `2025/9/1`. Keep the calendar up to date each
school year; days not listed follow the repeat pattern, holidays included.

## 5. Check your work (optional)

With [Rust](https://rustup.rs) installed, run this from the repository root:

```sh
cargo run -p timing-data -- check timing-data/data
```

## 6. Open a pull request

Submit your changes. We'll review the schedule and merge it, and it will go
live on periods.io.

## For maintainers

The files are read by the parser in [`parser/`](parser), a Rust library that
the API server uses to load and validate every school at startup. Its
`build` command writes the JSON the API serves, for inspection:

```sh
cargo run -p timing-data -- build timing-data/data -o out
```

A merged change goes live once the server pulls it and restarts; see
[`deploy/README.md`](../deploy/README.md#updating-the-server).

Until December 2026 the data lived as YAML in
[arjunpat/timing-data](https://github.com/arjunpat/timing-data), now archived.
Its commits are part of this repository's history, under their original
paths: `git log d1ce47e^2 -- data/mvhs` shows MVHS's.
