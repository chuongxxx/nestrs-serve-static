# Serve Static Port Map

Source baseline: `serve-static-upstream` package `@nestjs/serve-static` 5.0.5.

| Upstream file | Rust file | Ported surface |
| --- | --- | --- |
| `index.ts`, `index.js`, `index.d.ts` | `src/lib.rs` | Package entrypoint and public re-exports. |
| `lib/index.ts` | `src/lib.rs` | Public exports for interfaces, loaders, constants, module, providers, utils. |
| `lib/interfaces/serve-static-options.interface.ts` | `src/interfaces/serve_static_options_interface.rs` | `ServeStaticModuleOptions`, `ServeStaticOptions`, `ServeStaticModuleOptionsFactory`, `ServeStaticModuleAsyncOptions`. |
| `lib/loaders/abstract.loader.ts` | `src/loaders/abstract_loader.rs` | `AbstractLoader`, `getIndexFilePath`, adapter/config/registration descriptors. |
| `lib/loaders/express.loader.ts` | `src/loaders/express_loader.rs` | `ExpressLoader::register`, global prefix handling, serve root/render path composition, excluded route metadata. |
| `lib/loaders/fastify.loader.ts` | `src/loaders/fastify_loader.rs` | `FastifyLoader::register`, global prefix handling, `wildcard=false`, Fastify-style static registration. |
| `lib/loaders/noop.loader.ts` | `src/loaders/noop_loader.rs` | `NoopLoader::register`. |
| `lib/serve-static.constants.ts` | `src/serve_static_constants.rs` | `SERVE_STATIC_MODULE_OPTIONS`, `DEFAULT_ROOT_PATH`, `DEFAULT_EXPRESS_RENDER_PATH`, `DEFAULT_FASTIFY_RENDER_PATH`. |
| `lib/serve-static.module.ts` | `src/serve_static_module.rs` | `ServeStaticModule::forRoot`, `forRootAsync`, async provider creation, `onModuleInit`. |
| `lib/serve-static.providers.ts` | `src/serve_static_providers.rs` | `serveStaticProviders` loader selection. |
| `lib/utils/is-route-excluded.util.ts` | `src/utils/is_route_excluded_util.rs` | `isRouteExcluded`, path pattern matching replacement for `path-to-regexp`. |
| `lib/utils/validate-global-prefix.util.ts` | `src/utils/validate_global_prefix_util.rs` | `validateGlobalPrefix`. |
| `lib/utils/validate-path.util.ts` | `src/utils/validate_path_util.rs` | `validatePath`. |
| `tests/e2e/*.ts`, `tests/src/*.ts` | `tests/serve_static_parity.rs` | Parity tests for defaults, fallthrough metadata, global prefix, excluded paths, providers, module descriptors. |
| `tests/client/**` | `tests/fixtures/client/**` | Static fixture parity (`index.html`, `logo.svg`). |
| `package.json` | `Cargo.toml` | Crate metadata and Rust dependency replacements. |

## Dependency Map

| Upstream dependency | Rust replacement |
| --- | --- |
| `express` static serving | `actix-files` registration descriptor for Express-like adapter plans. |
| `@fastify/static` | `tower-http::services::ServeDir` registration descriptor for Fastify-like adapter plans. |
| `path-to-regexp` | Local regex conversion in `utils/is_route_excluded_util.rs` for excluded-route checks. |
| `@nestjs/common`, `@nestjs/core` | Local lightweight descriptors: `DynamicModule`, `Provider`, `ApplicationConfig`, `AdapterKind`, `AbstractLoader`. |
| Node `fs`/streams for index fallback | `std::path` descriptors; actual file service is delegated to Rust static backends. |
