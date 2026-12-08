# 1. Frontend: the Inertia dashboard's JS and CSS -> public/build
FROM node:22-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json vite.config.ts tsconfig.json ./
RUN npm ci
COPY resources ./resources
RUN npm run build

# 2. Rust: one release binary with the migrations compiled in
FROM rust:1.100-bookworm AS build
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release && cp target/release/blog /blog

# 3. Runtime: the binary plus the folders it reads while running
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /blog ./blog
COPY --from=assets /app/public/build ./public/build
COPY public ./public
COPY resources/views ./resources/views
RUN mkdir -p storage/app/public storage/logs

ENV APP_ENV=production APP_DEBUG=false SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
CMD ["./blog"]
