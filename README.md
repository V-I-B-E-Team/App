# V.I.B.E. – Tour de App

Our app for the [Tour de App](https://tourdeapp.com/) competition.

| Part       | Tech                          | Folder      |
| ---------- | ----------------------------- | ----------- |
| Frontend   | Next.js (Bun), Tailwind       | `frontend/` |
| Backend    | Rust, Axum, utoipa (OpenAPI)  | `backend/`  |
| Database   | MongoDB 4.4                   | –           |
| Proxy      | Caddy (single public port 80) | `caddy/`    |

Caddy routes `/api/*`, `/swagger-ui` and `/api-docs/*` to the backend and everything else to the frontend, locally and in production.

## Running locally

Requirements: Docker with Compose v2.

```bash
cp .env.example .env        # once, then set MONGO_PASSWORD (openssl rand -hex 24)
docker compose up --build --watch
```

- App: <http://localhost>
- Swagger UI: <http://localhost/swagger-ui/>
- MongoDB: `localhost:6767` (user `root`, password from `.env`)

With `--watch`, frontend changes hot-reload and backend changes rebuild the server container automatically.

To start from an empty database, the way every production deployment does: `docker compose down -v`.

### Without Docker

Start MongoDB yourself, then:

```bash
cd backend  && MONGODB_URI='mongodb://root:<password>@localhost:6767/?authSource=admin' cargo run
cd frontend && bun install && bun run dev
```

The frontend calls the API with relative `/api/...` URLs, which only Caddy routes to the backend. Without Docker, the pages work but the API calls don't, so use the Compose setup for the full stack.

## Database

Tour de Cloud has **no persistent storage**, so every deployment starts with an empty database. The backend prepares the database automatically on every start (`backend/src/db/`):

1. waits until MongoDB is reachable (no start-up ordering in production),
2. `schema.rs`: creates missing collections and applies their `$jsonSchema` validators and indexes (a declarative schema),
3. `seed.rs`: upserts the required seed data.

Every step is idempotent: it is safe on a fresh database and on one that already holds data.
**To change the schema**, edit `collections()` in `backend/src/db/schema.rs`. The change is applied on the next start.

## API authorization

Reading is public. `POST`, `PUT` and `DELETE` need the administrator API key from the assignment, otherwise they return 401:

```
Authorization: Bearer <admin API key>
```

Only the key's SHA-256 hash is in the repo (`backend/src/api/auth.rs`). In Swagger UI, enter the key under **Authorize**.

## API client

The frontend's typed API client (`frontend/src/api/generated.ts`) is generated from the backend's OpenAPI spec. After changing an endpoint:

```bash
./update_api.sh
```

This writes `frontend/openapi.json` (via `backend openapi`, no database needed) and runs orval. Commit both files. CI fails if they're out of date.

## CI/CD

- **CI** (`.github/workflows/ci.yml`, on every push and PR): runs `cargo fmt`/`clippy`/`test`, frontend lint and build, checks that the API client is up to date, builds all Docker images, and validates `tourdeapp.yaml` against the Tour de Cloud schema.
- **Deploy** (`.github/workflows/deploy.yml`): run manually from the Actions tab. It builds the images and uploads them to Tour de Cloud according to `tourdeapp.yaml`.
- **Dependabot** opens weekly update PRs (MongoDB stays on 4.4).

Required GitHub secrets:

| Secret           | Purpose                                                        |
| ---------------- | -------------------------------------------------------------- |
| `TDC_TOKEN`      | Tour de Cloud team API token                                   |
| `MONGO_PASSWORD` | Production MongoDB root password (`[A-Za-z0-9]` only, e.g. `openssl rand -hex 24`) |

### Production notes

- Tour de Cloud always builds the **last** Dockerfile stage (there's no `target` option), so each Dockerfile keeps its production stage at the bottom.
- All containers share `localhost` in production, so upstreams are `http://localhost:<port>`.
- MongoDB is 4.4 because Tour de Cloud's CPUs lack AVX, which MongoDB 5+ requires.

## License

[MIT](LICENSE)
