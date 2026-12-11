pub mod abstract_loader;
pub mod express_loader;
pub mod fastify_loader;
pub mod noop_loader;

pub use abstract_loader::{
    AbstractLoader, AdapterKind, ApplicationConfig, RegisteredRoute, RegisteredStaticAssets,
    RegistrationPlan, StaticAssetsBackend,
};
pub use express_loader::ExpressLoader;
pub use fastify_loader::FastifyLoader;
pub use noop_loader::NoopLoader;
