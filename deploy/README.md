# Deploying

periods.io runs on one server, from a checkout of this repository in
`/root/period-countdown`. Everything there that isn't in git is in `live/`:

```text
live/
├── .env             the API's settings
├── periods-api      the API, run by systemd (periods-api.service)
├── sites/main/      periods.io, served by nginx (nginx.conf)
├── sites/account/   account.periods.io, served by nginx
└── installed        which release each part came from
```

The API reads the school data from the checkout's `timing-data/data`, which
its settings point to with `TIMING_DATA_DIR=../timing-data/data`.

## Releases

After each push to `main`, the [release workflow](../.github/workflows/release.yml)
checks whether the API or either site has changed since the latest release. If
one has, it builds all three and publishes a GitHub release: the API for x86_64
and aarch64, `main.tar.gz`, `account.tar.gz`, `VERSIONS` (the commit each part
last changed in) and `SHA256SUMS`. Docs and tests don't count as changes. To
release anyway, run the workflow from the Actions tab.

## Updating the server

```sh
cd /root/period-countdown
git pull --ff-only    # the school data and these files
deploy/install        # the parts of the latest release not yet installed
```

`install` checks a new API against the server's settings, data and database
before it replaces the running one. It swaps in a site's files one at a time,
pages last, and keeps old files for pages that browsers have cached.

Options: `--dry-run`, `--release <tag>`, `--force` (reinstall), and part names
(`api`, `main`, `account`) to install only those.

The API reads the school data at startup, so after a pull that changes only
the data, restart it:

```sh
cd live && ./periods-api check && systemctl restart periods-api
```

Logs: `journalctl -u periods-api -f`

## Setting up a server

With nginx (running as root, to read the checkout) and certbot installed:

```sh
git clone -b main https://github.com/arjunpat/period-countdown.git /root/period-countdown
cd /root/period-countdown
mkdir live && cp api/.env.example live/.env   # fill in, with TIMING_DATA_DIR=../timing-data/data
cp deploy/periods-api.service /etc/systemd/system/
systemctl daemon-reload && systemctl enable periods-api
deploy/install
```

Then get certificates for periods.io, account.periods.io and api.periods.io
with certbot, copy `nginx.conf` to `/etc/nginx/conf.d/periods.io.conf`, and
run `nginx -t && systemctl reload nginx`.

The service and nginx files on the server are copies: when a pull changes
one, copy it again and reload (`systemctl daemon-reload`, or
`systemctl reload nginx`). `install` warns when they differ.
