# nestrs-serve-static

Rust port of `@nestjs/serve-static` 5.0.5.

The crate keeps the upstream NestJS structure (`ServeStaticModule`, loaders,
providers, constants, interfaces, and utils) while replacing optional Node
static-serving peers with Rust backends.

```rust
use serve_static::{ServeStaticModule, ServeStaticModuleOptions};

let module = ServeStaticModule::forRoot(vec![ServeStaticModuleOptions::default()]);
assert_eq!(module.module, "ServeStaticModule");
```

## Native Nest Core async configuration

For a single public directory mounted at an explicit prefix, use
`NativeServeStaticModule::forRootAsync` with released Core 0.2.3:

```rust,ignore
#[Module(imports = [NativeServeStaticModule::forRootAsync({
    imports: [ConfigModule],
    inject: [AssetConfig],
    useFactory: async move |cfg: Arc<AssetConfig>| NativeServeStaticOptions {
        rootPath: cfg.public_directory.clone(),
        serveRoot: "/uploads/public".into(),
    },
})])]
struct AppModule;
```

After `NestFactory::createHttp(AppModule, …)`, resolve `NativeServeStatic` from
`app.get(&InjectionToken::of::<NativeServeStatic>(), None)` and downcast the
instance, then call `mount.install(&app)?` exactly once, before `init/listen`.
The registration uses the native Core HTTP adapter's static file middleware.
Unlike NestJS's automatic adapter installation during module initialization,
this explicit step is required. The existing registration-plan APIs and
Express/Fastify loader models remain intact.

Use an existing absolute directory that contains **only** public assets. Do
not pass a storage root containing both public and private files. The prefix
must be a non-root literal URL path; it is independent of the Nest application
routing prefix. The native mount disables dotfiles and index fallback, uses
Core's bounded GET/HEAD static handling and does not list directories. It does
not implement SPA fallback, exclusion/glob rules, named render paths,
multiple mount options, or the full Express/Fastify option set. Applications
that require those semantics should not migrate to this slice unchecked.

```sh
cargo test --locked --all-features --all-targets
cargo package --locked
```

The release workflow uses crates.io Trusted Publishing on upstream main.
