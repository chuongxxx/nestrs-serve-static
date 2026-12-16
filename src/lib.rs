//! Rust port of `@nestjs/serve-static`.
//!
//! Source baseline: `serve-static-upstream` package `@nestjs/serve-static` 5.0.5.

#![allow(non_snake_case, non_camel_case_types)]

pub mod interfaces;
pub mod loaders;
pub mod serve_static_constants;
pub mod serve_static_module;
pub mod serve_static_providers;
pub mod utils;

pub use interfaces::{
    RenderPath, ServeStaticModuleAsyncOptions, ServeStaticModuleOptions,
    ServeStaticModuleOptionsFactory, ServeStaticOptions, StaticIndexOption,
};
pub use loaders::{
    AbstractLoader, AdapterKind, ApplicationConfig, ExpressLoader, FastifyLoader, NoopLoader,
    RegisteredRoute, RegisteredStaticAssets, RegistrationPlan, StaticAssetsBackend,
};
pub use serve_static_constants::{
    DEFAULT_EXPRESS_RENDER_PATH, DEFAULT_FASTIFY_RENDER_PATH, DEFAULT_ROOT_PATH,
    SERVE_STATIC_MODULE_OPTIONS,
};
pub use serve_static_module::{DynamicModule, Provider, ProviderKind, ServeStaticModule};
pub use serve_static_providers::{LoaderProvider, serveStaticProviders};
pub use utils::{isRouteExcluded, validateGlobalPrefix, validatePath};

mod native;
pub use native::{NativeServeStatic, NativeServeStaticModule, NativeServeStaticOptions};
