<p align="center"><img src="assets/avatar.png" alt="Lumeris" width="160"></p>

# Lumeris

Emil Chronicle Online game server.

## Workspace layout

| Crate | Role |
|---|---|
| `lumeris-db` | game data loaders, actor model, PostgreSQL persistence |
| `lumeris-lib` | packet primitives, crypto, framing, client text encoding |
| `lumeris-login` | login server: accounts, character selection, map server links |
| `lumeris-map` | map server binary |
| `lumeris-map-core` | map server core: world loop, packets, handlers, combat |
| `lumeris-scripts` | NPC and event scripts |
| `lumeris-scripts-acropolis` |  |
| `lumeris-scripts-fields` |  |
| `lumeris-scripts-misc` |  |
| `lumeris-scripts-quests` |  |
| `lumeris-skill` | skill engine, mob AI, partner AI |
| `lumeris-skill-defs-1` | skill definitions (part 1) |
| `lumeris-skill-defs-2` | skill definitions (part 2) |
| `lumeris-skill-defs-3` | skill definitions (part 3) |
| `lumeris-validation` | validation server: client version check and server list |

## Requirements

- Rust 1.88 or newer (edition 2024)
- PostgreSQL 17 or newer

## Build

```sh
cargo build --release
```

The binaries are `lumeris-validation`, `lumeris-login` and `lumeris-map`, in `target/release/`.

## Test

```sh
cargo test --workspace
```

Tests that need external resources skip themselves when the resource is absent:

- `LUMERIS_TEST_PG`: a `postgres://user:password@host:port` URL (no database path) for a role that may
  create and drop databases. Each database test creates and drops its own throwaway database. Without the
  variable the database tests print `skipped` and pass.
- Game data: tests that need game data look for `run/` (with `DB/` and, for the end-to-end tests,
  `Config/*.xml`) in the workspace root or any parent directory, and print `skipped` when it is missing.
  The skill edge and sweep tests use built-in fixture data instead when `run/` is absent.
- `LUMERIS_SOAK_BOTS`, `LUMERIS_SOAK_SECS`: size of the two soak tests, which are ignored by default. The soak
  tests (and the short `soak_smoke` test that always runs) also need `LUMERIS_TEST_PG`:

  ```sh
  cargo test --release -p lumeris-map --test soak_world -- --ignored
  cargo test --release -p lumeris-map-core --test soak -- --ignored
  ```

## Configuration

Each server reads an XML file from `Config/` in its working directory, which also holds the game data
(`DB/` and friends):

| Server | File | Notes |
|---|---|---|
| validation | `Config/LumerisValidation.xml` | version check, server list; `--config` overrides the path |
| login | `Config/LumerisLogin.xml` | accounts, characters; `--config`, `--data-dir`; `create-account <user> [<password>]` |
| map | `Config/LumerisMap.xml` | the game world; `--dir <dir>` holds `Config/` and the game data (default `.`) |

The config files of the Docker deployment are in `docker/config/`; use them as a starting point. Each file's
root element is `<LumerisValidation>`, `<LumerisLogin>` or `<LumerisMap>` (case-sensitive), holding the tags read
by that server's `config.rs`.

All three use the same PostgreSQL database (`dbhost`, `dbport`, `dbuser`, `dbpass`, `dbname`);
migrations run automatically at startup. Start from an empty database: sqlx checksums every migration
file, so a database created from different migration files is refused at startup. The map server registers with the login server: the login
server's `<Password>` and the map server's `<LoginPass>` must match; change the default `lumeris`
before exposing anything. `RUST_LOG` overrides the log level.

## Running with Docker Compose

Prerequisites: Docker with Compose v2, and the game data directory (`DB/`, `autospawn.xml`, `Scripts/`, ...).

```sh
cp .env.example .env      # then set the data dir, public host and fresh passwords
docker compose up -d --build
docker compose logs -f map            # or validation / login / postgres
docker compose stop                   # players on the map server are saved on shutdown
```

Four services: `postgres` (not published on the host; data in the `lumeris-pgdata` volume),
`validation` (12000), `login` (12001) and `map` (12002). Migrations run automatically when a server
starts, so an empty database needs no setup. Create accounts with
`docker compose exec login lumeris-login create-account <user>` (the password is read from stdin).

The data directory (`LUMERIS_DATA_DIR`) is mounted read-only at `/srv/lumeris`, and `docker/config/`
(the `Lumeris*.xml` files, `events.json`, `GMCommand.csv`) over its `Config/`. Database settings, the
map-to-login link password and the public host come from `.env` and override the XML values. After
changing data or config files, run `docker compose restart <service>`; after changing code,
`docker compose up -d --build`.

`LUMERIS_PUBLIC_HOST` is the address handed to the game client (the map server's `<Host>` and the
validation server list), so it must be an address the client can reach, such as the host's LAN or VM
address, never a container address.

## Continuous integration and deployment

`.github/workflows/ci.yml` runs on every push to `main` and every pull request: `cargo clippy` (warnings
are errors) and `cargo test --workspace` against a PostgreSQL 17 service container. Tests that need the
game data directory skip themselves there.

On a push to `main`, once the tests pass, the Docker image is built for `linux/amd64` and pushed to
`ghcr.io/lumeris-eco/lumeris-server` with the tags `latest` and the commit SHA. The `deploy` job (GitHub
environment `production`) then makes one SSH call to the server, where the deploy key is bound to a fixed
command that pulls the new image and restarts the stack. It expects these secrets:

- `DEPLOY_HOST`: the server address.
- `DEPLOY_SSH_KEY`: the private key of the deploy user (`lumeris`).
- `DEPLOY_KNOWN_HOSTS`: the server's `known_hosts` line(s), so the host key is checked.

A server that pulls instead of building needs only `docker-compose.yml`, `.env`, `docker/config/` and the
data directory, with `LUMERIS_IMAGE=ghcr.io/lumeris-eco/lumeris-server:latest` in `.env`; it updates with
`docker compose pull && docker compose up -d`. The `build:` entry in `docker-compose.yml` is only used by
`--build`, so the Dockerfile and source tree are not needed there.

## Not included

The game client and the game data files (`DB/`, maps, scripts data, effect files) are not part of this
repository. Supply them from your own installation.
