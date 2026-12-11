# Serve Static Dependencies

Upstream `@nestjs/serve-static` delegates runtime file serving to optional peer
packages: `express`, `fastify`, and `@fastify/static`. The Rust port uses
established Rust equivalents:

- `actix-files` for Express-like static asset registration.
- `tower-http::services::ServeDir` for Fastify/Axum/Tower-style static serving.
- `regex` for the small `path-to-regexp` use in excluded-route checks.

Nest dependency-injection and module concepts are represented with local
descriptor structs so the upstream module/provider shape remains traceable
without requiring a Node runtime.
