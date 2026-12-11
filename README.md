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
