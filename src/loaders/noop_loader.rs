use crate::interfaces::ServeStaticModuleOptions;
use crate::loaders::abstract_loader::{
    AbstractLoader, AdapterKind, ApplicationConfig, RegistrationPlan,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NoopLoader;

impl AbstractLoader for NoopLoader {
    fn register(
        &self,
        _httpAdapter: AdapterKind,
        _config: &ApplicationConfig,
        _options: &[ServeStaticModuleOptions],
    ) -> RegistrationPlan {
        RegistrationPlan::default()
    }
}
