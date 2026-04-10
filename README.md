# OpenLearn Hub

OpenLearn Hub is a small Rust-based learning resource platform. The current project serves a backend API backed by SQLite and a lightweight frontend that consumes that API to display free learning resources by category.

## Current Scope

- Serve resource data from `resources.db`
- Expose API endpoints for health, categories, and resources
- Validate new resource creation requests
- Serve a browser-based frontend from the same Rust application

## Anticipated End State

The longer-term goal is to grow this into a more production-shaped learning platform with:

- A polished frontend experience
- Better resource metadata and search/filtering
- Clear deployment stages such as local, staging, and production
- CI/CD checks before merge and promotion
- Container-based deployment
- Operational practices such as environment configuration, release notes, and rollback awareness

## Project Structure

- `src/main.rs`: application startup, routing, database initialization, static frontend serving, and tests
- `src/routes/`: API route handlers
- `src/models/`: request and response models
- `frontend/`: static frontend files served by the Rust backend
- `resources.db`: SQLite database containing resource records
- `.github/workflows/`: CI and release workflow definitions

## API Endpoints

The app supports both root-level routes and namespaced frontend-facing routes under `/api`.

- `GET /health`
- `GET /categories`
- `GET /resources`
- `POST /resources`
- `GET /api/health`
- `GET /api/categories`
- `GET /api/resources`
- `POST /api/resources`

`GET /resources` and `GET /api/resources` support an optional `category` query parameter.

Example:

```bash
curl "http://127.0.0.1:3000/api/resources?category=Rust"
```

## Local Development

### Prerequisites

- Rust toolchain installed
- `cargo`
- SQLite available locally if you want to inspect `resources.db` directly

### Run the application

```bash
cargo run
```

The app starts on `127.0.0.1:3000` by default.

### Useful environment variables

- `DATABASE_URL`: defaults to `sqlite:resources.db`
- `BIND_ADDR`: defaults to `127.0.0.1:3000`

Example:

```bash
DATABASE_URL=sqlite:resources.db BIND_ADDR=0.0.0.0:3000 cargo run
```

## Quality Checks

Run the same checks used in CI:

```bash
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Container Usage

Build the image:

```bash
docker build -t openlearn-hub:local .
```

Run the container:

```bash
docker run --rm -p 3000:3000 openlearn-hub:local
```

## CI/CD Practice Path

This project is suitable for learning a realistic DevOps workflow:

1. Work on feature branches and open pull requests into `main`
2. Let CI run formatting, linting, and tests automatically
3. Build a container image on release tags
4. Promote the same version through staging and production
5. Record meaningful changes in `CHANGELOG.md`

The included GitHub Actions are intentionally simple so you can understand and extend them.

## Suggested Next DevOps Steps

- Add a hosting target for staging and production
- Store deployment credentials in GitHub Actions secrets
- Push container images to GHCR or Docker Hub
- Add database migrations instead of startup-created schema only
- Add release tagging and protected environments in GitHub
- Add smoke tests against a deployed staging URL
