use crate::loaders::{AdapterKind, ExpressLoader, FastifyLoader, NoopLoader};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoaderProvider {
    Noop(NoopLoader),
    Fastify(FastifyLoader),
    Express(ExpressLoader),
}

pub fn serveStaticProviders(adapter: Option<AdapterKind>) -> LoaderProvider {
    match adapter {
        None | Some(AdapterKind::Unknown) => LoaderProvider::Noop(NoopLoader),
        Some(AdapterKind::Fastify) => LoaderProvider::Fastify(FastifyLoader),
        Some(AdapterKind::Express) => LoaderProvider::Express(ExpressLoader),
    }
}
