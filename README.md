# Rust Notes: a blog on Laravel Rust

Companion code for the book [Laravel Rust in Practice](https://leanpub.com/laravel-rust-in-practice) by Vitaly Ax:
a real blog with the official Laravel for Rust, from `laravel new` to your own server. The first three chapters are a free sample.
The book's [launch video and Q&A with the author](https://leanpub.com/launch/leanpub/120-laravel-rust-in-practice) are on Leanpub.
Every chapter has its own tag: `step-01-new` … `step-18-deploy`.

Checked on `laravel-rust 0.1.4` (pinned in `Cargo.toml`).

```sh
docker run -d --name rust-notes-postgres -e POSTGRES_PASSWORD=postgres -p 127.0.0.1:5432:5432 postgres:18
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed          # test@example.com / password
npm install && npm run build  # the Inertia dashboard
cargo run                     # http://127.0.0.1:8000
cargo run -- queue:work       # in a second terminal
cargo test
```

With the Laravel CLI installed, `laravel dev` runs the server, a queue worker and Vite at once.

## Production

`Dockerfile` and `docker-compose.yml` run the app, a queue worker, the scheduler and
[WSBro](https://github.com/axvilab/wsbro) for WebSockets, next to PostgreSQL. Copy `.env.production.example` to `.env.production`, fill in the secrets,
and put a reverse proxy with TLS in front of `127.0.0.1:8000` and `:8080`: `Caddyfile.example`
has the whole Caddy configuration.
Chapter 19 of the book walks through it.

License: MIT
