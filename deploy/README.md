# Deploying

periods.io runs on one server, alongside Talespin (set up from its own
repository), from a checkout of this repository in `/root/period-countdown`.
Everything there that isn't in git is in `live/`:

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

Debian 13 with 512 MB of memory is enough, given 1 GB of swap:

```sh
fallocate -l 1G /swapfile && chmod 600 /swapfile && mkswap /swapfile && swapon /swapfile
echo '/swapfile none swap sw 0 0' >> /etc/fstab
echo 'vm.swappiness = 10' > /etc/sysctl.d/90-swap.conf && sysctl --system
apt install git nginx certbot python3-certbot-nginx acl
git clone -b main https://github.com/arjunpat/period-countdown.git /root/period-countdown
cd /root/period-countdown
```

MySQL 8.4 comes from Oracle's repository (its signing key expires in October
of 2027). Its defaults need more memory than the server has, so `mysql.cnf`
goes in first:

```sh
curl -fsSL https://repo.mysql.com/RPM-GPG-KEY-mysql-2025 -o /usr/share/keyrings/mysql.asc
printf '%s\n' 'Types: deb' 'URIs: https://repo.mysql.com/apt/debian' 'Suites: trixie' \
  'Components: mysql-8.4-lts' 'Signed-By: /usr/share/keyrings/mysql.asc' \
  > /etc/apt/sources.list.d/mysql.sources
mkdir -p /etc/mysql/mysql.conf.d && cp deploy/mysql.cnf /etc/mysql/mysql.conf.d/periods.cnf
apt update && apt install mysql-server
# Its security updates install themselves, like Debian's.
echo 'Unattended-Upgrade::Origins-Pattern { "origin=MySQL"; };' \
  > /etc/apt/apt.conf.d/52unattended-upgrades-mysql
```

Then the API's database user (or load a copy of the old server's database
first) and the API:

```sh
mysql -e "CREATE USER 'periods'@'127.0.0.1' IDENTIFIED BY '<password>';
  GRANT ALL ON periods_io.* TO 'periods'@'127.0.0.1'"
mkdir live && cp api/.env.example live/.env   # fill in, with TIMING_DATA_DIR=../timing-data/data
cp deploy/periods-api.service /etc/systemd/system/
systemctl daemon-reload && systemctl enable periods-api
deploy/install
```

Last, nginx, which runs as www-data and reads the sites through an ACL.
Without Debian's default site, plain-HTTP requests for other names go to
periods.io:

```sh
rm /etc/nginx/sites-enabled/default
setfacl -m u:www-data:x /root /root/period-countdown /root/period-countdown/live
cp deploy/nginx.conf /etc/nginx/conf.d/periods.io.conf
```

Get certificates for periods.io, account.periods.io and api.periods.io with
certbot, and run `nginx -t && systemctl reload nginx`.

The service, nginx and MySQL files on the server are copies: when a pull
changes one, copy it again and reload (`systemctl daemon-reload`,
`systemctl reload nginx`, or `systemctl restart mysql`). `install` warns when
they differ.
